// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The supervision: the API and each worker as child processes, a stopped or stuck worker
//! restarted alone after its back-off

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use bcc_scheduler::WorkerDeadline;
use rustix::process::{Pid, Signal, kill_process};

use crate::systemd;

/// The exit code of a worker that gave up on a stage past its time limit, which the job
/// failed for: restarted at once, as it did not fail by itself
pub const STUCK_EXIT_CODE: u8 = 75;
/// How often the supervisor looks whether a child stopped
const POLL: Duration = Duration::from_millis(100);

/// How the supervisor times what it does
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    /// how often it checks that no worker is past its deadline, and that the API answers
    pub check: Duration,
    /// how long the API has to answer each /health
    pub health_timeout: Duration,
    /// the first delay before restarting a worker that stopped, doubled for each stop in a
    /// row up to the most; a worker that ran for the most has not stopped in a row
    pub restart_min: Duration,
    pub restart_max: Duration,
}

/// How many health checks in a row the API may miss
pub const HEALTH_CHECK_MAX_MISSES: u32 = 3;

impl Default for Timing {
    fn default() -> Self {
        Self {
            check: Duration::from_secs(5),
            health_timeout: Duration::from_secs(5),
            restart_min: Duration::from_secs(10),
            restart_max: Duration::from_secs(300),
        }
    }
}

/// The delays before restarting a worker that keeps stopping
#[derive(Debug)]
pub struct RestartBackOff {
    min: Duration,
    max: Duration,
    next: Duration,
}

impl RestartBackOff {
    pub fn new(min: Duration, max: Duration) -> Self {
        Self {
            min,
            max,
            next: min,
        }
    }

    /// The delay before restarting a worker that ran so long before it stopped, which
    /// doubles the next: the least again after a run of the most or longer
    pub fn delay(&mut self, run: Duration) -> Duration {
        if run >= self.max {
            self.next = self.min;
        }
        let delay = self.next;
        self.next = (delay * 2).min(self.max);
        delay
    }
}

/// A child process that the supervisor restarts alone when it stops
pub struct SupervisedWorker {
    pub name: String,
    // makes the command anew at each start; `Box<dyn Fn>` as the caller's closure has a type
    // of its own, of which the worker need not know
    command: Box<dyn Fn() -> Command + Send>,
    /// the seconds it may take to start, until it sets its deadline itself; 0 is no limit
    start_seconds: f64,
    pub deadline: WorkerDeadline,
    child: Option<Child>,
    back_off: RestartBackOff,
    started_at: Instant,
    restart_at: Option<Instant>,
}

impl SupervisedWorker {
    pub fn new(
        name: impl Into<String>,
        command: impl Fn() -> Command + Send + 'static,
        start_seconds: f64,
        timing: Timing,
    ) -> Self {
        Self {
            name: name.into(),
            command: Box::new(command),
            start_seconds,
            deadline: WorkerDeadline::new(),
            child: None,
            back_off: RestartBackOff::new(timing.restart_min, timing.restart_max),
            started_at: Instant::now(),
            restart_at: None,
        }
    }

    /// Starts a new process of the worker, with the deadline of its start-up; its standard
    /// input is a socket it reports its deadlines over
    pub fn start(&mut self) -> std::io::Result<()> {
        let start_seconds = if self.start_seconds > 0.0 {
            self.start_seconds
        } else {
            f64::INFINITY
        };
        self.deadline.set_in(start_seconds);
        let (ours, theirs) = UnixStream::pair()?;
        let mut command = (self.command)();
        command.stdin(Stdio::from(OwnedFd::from(theirs)));
        self.child = Some(command.spawn()?);
        let deadline = self.deadline.clone();
        // ends once the worker and its children have closed the socket
        thread::spawn(move || {
            for line in BufReader::new(ours).lines() {
                let Ok(line) = line else {
                    break;
                };
                if let Ok(seconds) = line.trim().parse() {
                    deadline.set_in(seconds);
                }
            }
        });
        self.started_at = Instant::now();
        self.restart_at = None;
        Ok(())
    }

    /// Whether it is started and not waiting to restart
    pub fn is_running(&self) -> bool {
        self.child.is_some() && self.restart_at.is_none()
    }

    pub fn pid(&self) -> Option<u32> {
        self.child.as_ref().map(Child::id)
    }

    fn has_exited(&mut self) -> bool {
        if !self.is_running() {
            return false;
        }
        match self.child.as_mut() {
            Some(child) => !matches!(child.try_wait(), Ok(None)),
            None => false,
        }
    }

    /// Kills the worker if it is past its deadline, and, if it has stopped, sets when it is
    /// to restart
    pub fn check(&mut self) {
        if !self.is_running() {
            return;
        }
        if let Some(status) = self.stopped_or_killed() {
            self.plan_restart(status);
        }
    }

    /// The status of the worker if it has stopped, or was past its deadline and is now killed
    fn stopped_or_killed(&mut self) -> Option<ExitStatus> {
        let child = self.child.as_mut()?;
        if let Ok(Some(status)) = child.try_wait() {
            return Some(status);
        }
        let past = -self.deadline.seconds_left();
        if past <= 0.0 {
            return None;
        }
        say(&format!(
            "bcc: the {} process is {past:.0}s past its deadline, so stuck; killing it",
            self.name
        ));
        let _ = child.kill();
        child.wait().ok()
    }

    /// Sets when the worker that stopped with the status is to start again
    fn plan_restart(&mut self, status: ExitStatus) {
        let code = exit_code(status);
        let delay = if code == i32::from(STUCK_EXIT_CODE) {
            Duration::ZERO
        } else {
            self.back_off.delay(self.started_at.elapsed())
        };
        self.restart_at = Some(Instant::now() + delay);
        say(&format!(
            "bcc: the {} process stopped with exit code {code}; restarting it in {}s",
            self.name,
            seconds_text(delay)
        ));
    }

    /// Starts the worker again if it stopped and its back-off has passed
    pub fn restart_if_due(&mut self) {
        if self.restart_at.is_some_and(|at| Instant::now() >= at)
            && let Err(error) = self.start()
        {
            say(&format!(
                "bcc: cannot start the {} process: {error}",
                self.name
            ));
            let delay = self.back_off.delay(Duration::ZERO);
            self.restart_at = Some(Instant::now() + delay);
        }
    }
}

/// Seconds as Python's `:g` writes them
fn seconds_text(duration: Duration) -> String {
    format!("{}", duration.as_secs_f64())
}

/// A process's exit code, as Python's multiprocessing gives it: a signal's number negated
pub fn exit_code(status: ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }
    match status.signal() {
        Some(signal) => -signal,
        None => -1,
    }
}

fn say(line: &str) {
    println!("{line}");
    let _ = std::io::stdout().flush();
}

/// Whether the API still answers its /health, which is asked from outside it, as a hung
/// runtime leaves its process alive
#[derive(Debug)]
pub struct ApiHealth {
    address: String,
    timeout: Duration,
    misses: u32,
    // misses count only once it has answered, as starting a device takes a while
    has_answered: bool,
}

impl ApiHealth {
    /// Asks the API on the host and port
    pub fn new(host: &str, port: i64, timeout: Duration) -> Self {
        Self {
            address: format!("{}:{port}", loopback_host(host)),
            timeout,
            misses: 0,
            has_answered: false,
        }
    }

    /// Asks /health once; true once the API has answered and then missed
    /// [`HEALTH_CHECK_MAX_MISSES`] in a row
    pub fn is_unresponsive(&mut self) -> bool {
        if self.ask() {
            self.has_answered = true;
            self.misses = 0;
        } else if self.has_answered {
            self.misses += 1;
        }
        self.misses >= HEALTH_CHECK_MAX_MISSES
    }

    fn ask(&self) -> bool {
        self.get_health().unwrap_or(false)
    }

    /// Asks `GET /health` over a connection of its own; whether it answered 200
    fn get_health(&self) -> std::io::Result<bool> {
        let address = self
            .address
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| std::io::Error::other("no address"))?;
        let mut stream = TcpStream::connect_timeout(&address, self.timeout)?;
        stream.set_read_timeout(Some(self.timeout))?;
        stream.set_write_timeout(Some(self.timeout))?;
        let request = format!(
            "GET /health HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            self.address
        );
        stream.write_all(request.as_bytes())?;
        // as far as the status code of `HTTP/1.1 200`
        let mut head = [0; 12];
        stream.read_exact(&mut head)?;
        Ok(head.ends_with(b" 200"))
    }
}

/// The host to ask the API on, which listens on the loopback too when on any address
pub fn loopback_host(host: &str) -> String {
    match host {
        "" | "0.0.0.0" => "127.0.0.1".to_owned(),
        "::" => "[::1]".to_owned(),
        host if host.contains(':') => format!("[{host}]"),
        host => host.to_owned(),
    }
}

/// The API's process, with its health check
pub struct ApiProcess {
    pub child: Child,
    pub health: ApiHealth,
}

/// A process that stopped, for which `bcc start` stops
#[derive(Debug, PartialEq, Eq)]
pub struct Stopped {
    pub name: &'static str,
    pub code: i32,
}

/// Watches the started workers and the API until the API stops, or until told to stop, then
/// stops the workers.
///
/// A worker that stops, or passes its deadline, which it is killed for, is restarted alone
/// after its back-off. The API is killed once it stops answering its health check. systemd's
/// watchdog is fed on every check that finds the API alive, backing-off workers or not.
pub fn supervise(
    workers: &mut [SupervisedWorker],
    mut api: Option<ApiProcess>,
    timing: Timing,
    should_stop: &AtomicBool,
    notify: impl Fn(&str),
) -> Option<Stopped> {
    let stopped = watch(workers, api.as_mut(), timing, should_stop, notify);
    stop_all(workers, api);
    stopped
}

/// Looks after the children until the API stops, which is given, or until told to stop
fn watch(
    workers: &mut [SupervisedWorker],
    mut api: Option<&mut ApiProcess>,
    timing: Timing,
    should_stop: &AtomicBool,
    notify: impl Fn(&str),
) -> Option<Stopped> {
    loop {
        for worker in workers.iter_mut() {
            worker.restart_if_due();
        }
        wait_for_check(workers, api.as_deref_mut(), timing, should_stop);
        if should_stop.load(Ordering::SeqCst) {
            return None;
        }
        if let Some(stopped) = api.as_deref_mut().and_then(stopped_api) {
            return Some(stopped);
        }
        for worker in workers.iter_mut() {
            worker.check();
        }
        if let Some(stopped) = api.as_deref_mut().and_then(kill_if_unresponsive) {
            return Some(stopped);
        }
        // for a unit with WatchdogSec, which restarts a bcc start that hangs itself
        notify("WATCHDOG=1");
    }
}

/// Sleeps until the next check is due, or sooner once there is something to look at
fn wait_for_check(
    workers: &mut [SupervisedWorker],
    mut api: Option<&mut ApiProcess>,
    timing: Timing,
    should_stop: &AtomicBool,
) {
    let next_check = Instant::now() + timing.check;
    while Instant::now() < next_check {
        if should_stop.load(Ordering::SeqCst) {
            return;
        }
        if api.as_deref_mut().and_then(stopped_api).is_some() {
            return;
        }
        // a worker that stopped is looked at without waiting for the check
        if workers.iter_mut().any(SupervisedWorker::has_exited) {
            return;
        }
        thread::sleep(POLL.min(timing.check));
    }
}

/// The API's process, if it has stopped
fn stopped_api(api: &mut ApiProcess) -> Option<Stopped> {
    let status = api.child.try_wait().ok().flatten()?;
    Some(Stopped {
        name: "api",
        code: exit_code(status),
    })
}

/// Kills the API's process if it has stopped answering its health check
fn kill_if_unresponsive(api: &mut ApiProcess) -> Option<Stopped> {
    if !api.health.is_unresponsive() {
        return None;
    }
    say(&format!(
        "bcc: the api process missed {HEALTH_CHECK_MAX_MISSES} health checks in a \
         row, so stuck; killing it"
    ));
    let _ = api.child.kill();
    let code = match api.child.wait() {
        Ok(status) => exit_code(status),
        Err(_) => -1,
    };
    Some(Stopped { name: "api", code })
}

/// Terminates the children, and waits for them: a worker ends after the stage under way
fn stop_all(workers: &mut [SupervisedWorker], api: Option<ApiProcess>) {
    let mut children: Vec<&mut Child> = Vec::new();
    for worker in workers {
        if worker.is_running()
            && let Some(child) = worker.child.as_mut()
        {
            children.push(child);
        }
    }
    let mut api = api;
    if let Some(api) = api.as_mut() {
        children.push(&mut api.child);
    }
    for child in &mut children {
        terminate(child);
    }
    for child in children {
        let _ = child.wait();
    }
}

/// Sends the child SIGTERM, unless it has been waited for
pub fn terminate(child: &mut Child) {
    if !matches!(child.try_wait(), Ok(None)) {
        return;
    }
    let Ok(number) = i32::try_from(child.id()) else {
        return;
    };
    if let Some(pid) = Pid::from_raw(number) {
        let _ = kill_process(pid, Signal::TERM);
    }
}

/// Feeds systemd's watchdog for a lone worker, run as a unit's main process, for as long as
/// it is on time, which its start-up's deadline bounds until its first pass sets one
pub fn start_own_watchdog(watchdog_seconds: f64, start_seconds: f64) -> WorkerDeadline {
    let deadline = WorkerDeadline::new();
    deadline.set_in(if start_seconds > 0.0 {
        start_seconds
    } else {
        f64::INFINITY
    });
    // the thread gets its own handle to the same deadline
    let watched = deadline.clone();
    let interval = Duration::try_from_secs_f64(watchdog_seconds / 2.0).unwrap_or_default();
    thread::Builder::new()
        .name("watchdog".to_owned())
        .spawn(move || {
            systemd::keep_watchdog_fed_while_on_time(
                move || watched.seconds_left() > 0.0,
                interval,
                systemd::notify,
            );
        })
        .ok();
    deadline
}
