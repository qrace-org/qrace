// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

// A minimal quantum backend: calibrates a chip, and runs OpenQASM 3 programs sent to it over HTTP.
//
//     backend CHIP_FOLDER [PORT] [CLUSTER_ADDRESS SPI_PORT]
//
// Without the address of a cluster and the port of the SPI rack that biases the coupler, it starts a twin of the chip.

#include <netinet/in.h>
#include <sys/socket.h>
#include <unistd.h>

#include <complex>
#include <condition_variable>
#include <csignal>
#include <cstdint>
#include <functional>
#include <iomanip>
#include <iostream>
#include <map>
#include <mutex>
#include <optional>
#include <queue>
#include <regex>
#include <sstream>
#include <stdexcept>
#include <string>
#include <thread>
#include <utility>
#include <variant>
#include <vector>

#include <qrace_control.hpp>
#include <qrace_control/twin.hpp>
#include <qrace_tuner.hpp>

namespace tuner = qrace::tuner;

const std::vector<std::string> QUBITS = {"q06", "q07"};
const std::vector<std::string> COUPLERS = {"q06_q07"};
const std::string CLUSTER = "cluster0";
const std::string LAST_NODE = "cz_local_phases";
const int READOUT_SHOTS = 200;
const std::string UNMEASURED = "a program must measure each bit of c";
const std::string EMPTY_DEVICE = R"({"name": "chip", "elements": {}, "edges": {}})";
const std::string HEADER = R"(OPENQASM 3; defcalgrammar "openpulse"; include "device.inc";)";
const std::string READ_ZEROS = HEADER + "bit[2] c; reset $0; reset $1; c[0] = measure $0; c[1] = measure $1;";
const std::string READ_ONES =
    HEADER + "bit[2] c; reset $0; reset $1; x $0; x $1; c[0] = measure $0; c[1] = measure $1;";

/// The answer to a request: its status, and its JSON.
struct Reply {
    int status;
    std::string json;
};

/// Gives a text as JSON has it.
std::string to_text(const std::string& text) {
    std::string quoted = "\"";
    for (const char letter : text) {
        if (letter == '"' || letter == '\\') {
            quoted += '\\';
        }
        const bool is_control = static_cast<unsigned char>(letter) < ' ';
        quoted += is_control ? ' ' : letter;
    }
    return quoted + "\"";
}

/// Gives the answer that refuses a request.
Reply make_error(int status, const std::string& message) {
    return {status, "{\"error\": " + to_text(message) + "}"};
}

/// Whether a text is a whole number, and fits an int.
bool is_number(const std::string& text) {
    return !text.empty() && text.size() < 10 && text.find_first_not_of("0123456789") == std::string::npos;
}

/// Gives the middle of the points of all shots.
std::complex<double> get_mean(const qrace::control::AcquisitionResult& result) {
    const auto& points = std::get<qrace::control::IqResult>(result).values;
    std::complex<double> sum = 0;
    for (const auto& point : points) {
        sum += point;
    }
    return sum / static_cast<double>(points.size());
}

/// Counts the shots of each outcome, as JSON. Bit 0 is the last character, as in Qiskit.
std::string count_bits(const std::vector<qrace::control::AcquisitionResult>& results) {
    std::map<std::string, int> counts;
    const std::size_t shots = std::get<qrace::control::ThresholdedResult>(results.at(0)).values.size();
    for (std::size_t shot = 0; shot < shots; shot++) {
        std::string outcome;
        for (const auto& result : results) {
            outcome += std::get<qrace::control::ThresholdedResult>(result).values.at(shot) == 1 ? '1' : '0';
        }
        counts[std::string(outcome.rbegin(), outcome.rend())]++;
    }
    std::string json;
    for (const auto& [outcome, count] : counts) {
        json += (json.empty() ? "" : ", ") + to_text(outcome) + ": " + std::to_string(count);
    }
    return "{" + json + "}";
}

/// The chip: its calibrations, as OpenPulse, and the cluster that plays them.
class Device {
public:
    /// Reads what is known of the chip before it is calibrated.
    Device(const std::string& folder, std::string address, const std::string& spi_port)
        : address_(std::move(address)),
          device_config_(tuner::DeviceConfig::from_file(folder + "/device_config.toml")),
          tuner_hardware_(tuner::HardwareConfig::from_file(folder + "/hardware.json")),
          hardware_(qrace::control::HardwareConfig::from_file(folder + "/hardware.json")) {
        options_.node_config = tuner::NodeConfig::from_file(folder + "/node_config.toml");
        options_.couplers = COUPLERS;
        options_.spi_config = tuner::SpiConfig::from_file(folder + "/spi_config.toml");
        options_.spi_port = spi_port;
    }

    /// Tunes the qubits and their CZ, then the readout that tells a 0 from a 1. Gives what the tuner found, as JSON.
    std::string calibrate() {
        tuner::Session session(QUBITS, device_config_, tuner_hardware_, {{CLUSTER, address_}}, options_);
        session.tune(LAST_NODE);
        calibrations_ = session.device_file();
        calibrate_readout();
        return session.device_state().to_json();
    }

    /// Runs a program, and gives what it measured into each bit of its register `c`.
    std::vector<qrace::control::AcquisitionResult> run(const std::string& program, int shots) const {
        qrace::control::CompileOptions options;
        options.repetitions = shots;
        options.includes = {{"device.inc", calibrations_}};
        const auto device = qrace::control::DeviceConfig::from_json(EMPTY_DEVICE);
        const auto compiled = qrace::control::compile(program, device, hardware_, options);
        qrace::control::Cluster cluster(address_);
        const auto results = cluster.run(compiled.clusters.at(CLUSTER));
        if (results.empty()) {
            throw std::invalid_argument(UNMEASURED);
        }
        std::vector<qrace::control::AcquisitionResult> bits;
        for (std::size_t index = 0; index < results.size(); index++) {
            const auto bit = results.find("c[" + std::to_string(index) + "]");
            if (bit == results.end()) {
                throw std::invalid_argument(UNMEASURED);
            }
            bits.push_back(bit->second);
        }
        return bits;
    }

private:
    /// Has each `measure` give a bit, by the line halfway between the points of 0 and of 1.
    void calibrate_readout() {
        const auto zeros = run(READ_ZEROS, READOUT_SHOTS);
        const auto ones = run(READ_ONES, READOUT_SHOTS);
        for (std::size_t index = 0; index < QUBITS.size(); index++) {
            const auto zero = get_mean(zeros.at(index));
            const auto one = get_mean(ones.at(index));
            const double rotation = -std::arg(one - zero);
            const double threshold = ((zero + one) / 2.0 * std::polar(1.0, rotation)).real();
            set_threshold(index, rotation, threshold);
        }
    }

    /// Has a qubit's readout turned, and compared with a threshold, by the cluster itself.
    void set_threshold(std::size_t qubit, double rotation, double threshold) {
        const std::regex capture("capture_v1\\((q" + std::to_string(qubit) + "_acquire, \\w+)\\)");
        std::ostringstream thresholded;
        thresholded << std::setprecision(17) << "capture_v2($1, " << rotation << ", " << threshold << ")";
        calibrations_ = std::regex_replace(calibrations_, capture, thresholded.str());
    }

    std::string address_;
    tuner::DeviceConfig device_config_;
    tuner::HardwareConfig tuner_hardware_;
    qrace::control::HardwareConfig hardware_;
    tuner::SessionOptions options_;
    std::string calibrations_;
};

/// The jobs, and the one worker that does them in turn, as the chip does one thing at a time.
class Backend {
public:
    /// Calibrates the device before any job.
    explicit Backend(Device device) : device_(std::move(device)) {
        add_calibration();
        std::thread([this] { work(); }).detach();
    }

    /// Gives the answer to a request.
    Reply answer(const std::string& method, const std::string& target, const std::string& body) {
        const std::string path = target.substr(0, target.find('?'));
        const std::string route = method + " " + path;
        if (route == "POST /jobs") {
            const auto start = target.find("shots=");
            const std::string shots = start == std::string::npos ? "1000" : target.substr(start + 6);
            return is_number(shots) ? Reply{201, add_job(body, std::stoi(shots))}
                                    : make_error(400, "shots is no number: " + shots);
        }
        if (route == "POST /recalibration/init") {
            add_calibration();
            return {202, R"({"status": "pending"})"};
        }
        if (route == "GET /health") {
            return {200, R"({"status": "ok"})"};
        }
        const std::lock_guard lock(mutex_);
        if (route == "GET /dynamic-properties") {
            return {200, properties_};
        }
        const std::string prefix = "GET /jobs/";
        const std::string id = route.rfind(prefix, 0) == 0 ? route.substr(prefix.size()) : "";
        if (is_number(id) && std::stoul(id) < jobs_.size()) {
            return {200, jobs_[std::stoul(id)]};
        }
        return make_error(404, "there is no " + path);
    }

private:
    /// Puts a calibration in the queue.
    void add_calibration() {
        const std::lock_guard lock(mutex_);
        add_task([this] { calibrate(); });
    }

    /// Puts a program in the queue, and gives the job as JSON.
    std::string add_job(const std::string& program, int shots) {
        const std::lock_guard lock(mutex_);
        const std::size_t id = jobs_.size();
        jobs_.push_back(describe_job(id, "pending"));
        add_task([this, id, program, shots] { run_job(id, program, shots); });
        return jobs_[id];
    }

    /// Adds a task for the worker. The caller holds the mutex.
    void add_task(std::function<void()> task) {
        tasks_.push(std::move(task));
        is_task_added_.notify_one();
    }

    /// Does the tasks of the queue, for ever.
    void work() {
        while (true) {
            std::unique_lock lock(mutex_);
            is_task_added_.wait(lock, [this] { return !tasks_.empty(); });
            const auto task = std::move(tasks_.front());
            tasks_.pop();
            lock.unlock();
            task();
        }
    }

    /// Calibrates the device, or says why it could not.
    void calibrate() {
        try {
            const std::string properties = device_.calibrate();
            const std::lock_guard lock(mutex_);
            properties_ = properties;
        } catch (const std::exception& error) {
            std::cerr << "a calibration failed: " << error.what() << "\n";
        }
    }

    /// Runs a job's program, and keeps its counts, or why it has none.
    void run_job(std::size_t id, const std::string& program, int shots) {
        set_job(id, describe_job(id, "executing"));
        try {
            const std::string counts = count_bits(device_.run(program, shots));
            set_job(id, describe_job(id, "successful", ", \"counts\": " + counts));
        } catch (const std::exception& error) {
            set_job(id, describe_job(id, "failed", ", \"error\": " + to_text(error.what())));
        }
    }

    /// Keeps what a job has come to, as JSON.
    void set_job(std::size_t id, const std::string& job) {
        const std::lock_guard lock(mutex_);
        jobs_[id] = job;
    }

    /// Gives a job as JSON, with what else there is to say of it.
    static std::string describe_job(std::size_t id, const std::string& status, const std::string& result = "") {
        return "{\"job_id\": " + std::to_string(id) + ", \"status\": " + to_text(status) + result + "}";
    }

    /// Used by the worker alone.
    Device device_;
    /// Held to use any member below.
    std::mutex mutex_;
    std::condition_variable is_task_added_;
    std::queue<std::function<void()>> tasks_;
    std::vector<std::string> jobs_;
    std::string properties_ = "{}";
};

/// Reads from a client until its request is whole: the line and headers, then a body as long as they say.
std::string read_request(int client) {
    std::string request;
    std::size_t length = std::string::npos;
    char buffer[4096];
    while (request.size() < length) {
        const ssize_t count = read(client, buffer, sizeof buffer);
        if (count <= 0) {
            break;
        }
        request.append(buffer, static_cast<std::size_t>(count));
        const auto end = request.find("\r\n\r\n");
        if (length == std::string::npos && end != std::string::npos) {
            const std::string head = request.substr(0, end);
            std::smatch found;
            const bool has_body =
                std::regex_search(head, found, std::regex("content-length: *(\\d+)", std::regex::icase));
            length = end + 4 + (has_body ? std::stoul(found[1]) : 0);
        }
    }
    return request;
}

/// Reads a request, and sends the answer to it.
void handle(Backend& backend, int client) {
    const std::string request = read_request(client);
    std::istringstream line(request);
    std::string method;
    std::string target;
    line >> method >> target;
    const auto end = request.find("\r\n\r\n");
    const Reply reply = backend.answer(method, target, end == std::string::npos ? "" : request.substr(end + 4));
    std::string answer = "HTTP/1.1 " + std::to_string(reply.status) + " \r\nContent-Type: application/json\r\n" +
        "Content-Length: " + std::to_string(reply.json.size()) + "\r\nConnection: close\r\n\r\n" + reply.json;
    while (!answer.empty()) {
        const ssize_t count = write(client, answer.data(), answer.size());
        if (count <= 0) {
            break;
        }
        answer.erase(0, static_cast<std::size_t>(count));
    }
}

/// Answers requests until the program is stopped.
void serve(Backend& backend, std::uint16_t port) {
    // To write to a client that has gone is an error then, and does not end the program.
    std::signal(SIGPIPE, SIG_IGN);
    const int server = socket(AF_INET, SOCK_STREAM, 0);
    const int is_reused = 1;
    setsockopt(server, SOL_SOCKET, SO_REUSEADDR, &is_reused, sizeof is_reused);
    sockaddr_in address{};
    address.sin_family = AF_INET;
    address.sin_port = htons(port);
    address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (bind(server, reinterpret_cast<sockaddr*>(&address), sizeof address) != 0 || listen(server, 16) != 0) {
        throw std::runtime_error("port " + std::to_string(port) + " is taken");
    }
    std::cout << "listening on http://localhost:" << port << std::endl;
    while (true) {
        const int client = accept(server, nullptr, nullptr);
        if (client < 0) {
            continue;
        }
        try {
            handle(backend, client);
        } catch (const std::exception& error) {
            std::cerr << "a request failed: " << error.what() << "\n";
        }
        close(client);
    }
}

/// Serves the chip that the command line names.
int main(int argument_count, char** arguments) {
    const std::vector<std::string> options(arguments + 1, arguments + argument_count);
    const std::string folder = options.at(0);
    const int port = options.size() > 1 ? std::stoi(options[1]) : 8000;
    std::optional<qrace::control::Twin> twin;
    if (options.size() < 3) {
        qrace::control::TwinOptions twin_options;
        twin_options.cluster = CLUSTER;
        twin.emplace(
            qrace::control::Chip::from_file(folder + "/chip.toml"),
            qrace::control::Wiring::from_file(folder + "/wiring.toml"),
            twin_options);
    }
    const std::string address = twin ? twin->cluster_address() : options.at(2);
    const std::string spi_port = twin ? twin->rack_addresses().at("spi") : options.at(3);
    Backend backend(Device(folder, address, spi_port));
    serve(backend, static_cast<std::uint16_t>(port));
}
