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
//     dotnet run -- CHIP_FOLDER [PORT] [CLUSTER_ADDRESS SPI_PORT]
//
// Without the address of a cluster and the port of the SPI rack that biases the coupler, it starts a twin of the chip.

using System.Collections.Concurrent;
using System.Globalization;
using System.Net;
using System.Numerics;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;
using Qrace.Control;
using Tuner = Qrace.Tuner;

var folder = args[0];
var port = args.Length > 1 ? int.Parse(args[1]) : 8000;
using var twin = args.Length > 2 ? null : StartTwin(folder);
var clusterAddress = twin?.ClusterAddress ?? args[2];
var spiPort = twin?.RackAddresses["spi"] ?? args[3];
Serve(new Backend(new Device(folder, clusterAddress, spiPort)), port);

// Starts a twin of the chip.
static Twin StartTwin(string folder)
{
    using var chip = Chip.FromFile(Path.Combine(folder, "chip.toml"));
    using var wiring = Wiring.FromFile(Path.Combine(folder, "wiring.toml"));
    return Twin.Start(chip, wiring, new TwinOptions { Cluster = Device.ClusterName });
}

// Answers requests until the program is stopped.
static void Serve(Backend backend, int port)
{
    using var listener = new HttpListener();
    listener.Prefixes.Add($"http://localhost:{port}/");
    listener.Start();
    Console.WriteLine($"listening on http://localhost:{port}");
    while (true)
    {
        var context = listener.GetContext();
        try
        {
            Handle(backend, context);
        }
        catch (Exception error)
        {
            Console.Error.WriteLine($"a request failed: {error.Message}");
            context.Response.Abort();
        }
    }
}

// Reads a request, and sends the answer to it, as JSON.
static void Handle(Backend backend, HttpListenerContext context)
{
    using var reader = new StreamReader(context.Request.InputStream, Encoding.UTF8);
    var (status, value) = Answer(backend, context.Request, reader.ReadToEnd());
    context.Response.StatusCode = status;
    context.Response.ContentType = "application/json";
    context.Response.Close(Encoding.UTF8.GetBytes(value as string ?? JsonSerializer.Serialize(value)), false);
}

// Gives the status of the answer to a request, and its value, or that as JSON.
static (int Status, object Value) Answer(Backend backend, HttpListenerRequest request, string body)
{
    var path = request.Url!.AbsolutePath;
    switch (request.HttpMethod, path)
    {
        case ("POST", "/jobs"):
            var text = request.QueryString["shots"] ?? "1000";
            return int.TryParse(text, NumberStyles.None, CultureInfo.InvariantCulture, out var shots)
                ? (201, backend.AddJob(body, shots))
                : (400, new { error = $"shots is no number: {text}" });
        case ("POST", "/recalibration/init"):
            backend.AddCalibration();
            return (202, new { status = "pending" });
        case ("GET", "/health"):
            return (200, new { status = "ok" });
        case ("GET", "/dynamic-properties"):
            return (200, backend.Device.Properties);
        case ("GET", _) when path.StartsWith("/jobs/") && int.TryParse(path[6..], out var id)
            && backend.Jobs.TryGetValue(id, out var job):
            return (200, job);
        default:
            return (404, new { error = $"there is no {path}" });
    }
}

/// <summary>The jobs, and the one worker that does them in turn, as the chip does one thing at a time.</summary>
class Backend
{
    private readonly BlockingCollection<Action> tasks = [];

    /// <summary>Calibrates the device before any job.</summary>
    public Backend(Device device)
    {
        Device = device;
        AddCalibration();
        new Thread(Work) { IsBackground = true }.Start();
    }

    /// <summary>The chip that runs the jobs.</summary>
    public Device Device { get; }

    /// <summary>What each job has come to, by its number.</summary>
    public ConcurrentDictionary<int, Dictionary<string, object>> Jobs { get; } = new();

    /// <summary>Puts a calibration in the queue.</summary>
    public void AddCalibration() => tasks.Add(Device.Calibrate);

    /// <summary>Puts a program in the queue.</summary>
    public Dictionary<string, object> AddJob(string program, int shots)
    {
        var id = Jobs.Count;
        var job = SetJob(id, "pending");
        tasks.Add(() => RunJob(id, program, shots));
        return job;
    }

    // Does the tasks of the queue, for ever.
    private void Work()
    {
        foreach (var task in tasks.GetConsumingEnumerable())
        {
            try
            {
                task();
            }
            catch (Exception error)
            {
                Console.Error.WriteLine($"a calibration failed: {error.Message}");
            }
        }
    }

    // Runs a job's program, and keeps its counts, or why it has none.
    private void RunJob(int id, string program, int shots)
    {
        SetJob(id, "executing");
        try
        {
            SetJob(id, "successful", "counts", CountBits(Device.Run(program, shots)));
        }
        catch (Exception error)
        {
            SetJob(id, "failed", "error", error.Message);
        }
    }

    // Keeps what a job has come to, and gives the job.
    private Dictionary<string, object> SetJob(int id, string status, string? name = null, object? result = null)
    {
        var job = new Dictionary<string, object> { ["job_id"] = id, ["status"] = status };
        if (name is not null && result is not null)
        {
            job[name] = result;
        }
        Jobs[id] = job;
        return job;
    }

    // Counts the shots of each outcome. Bit 0 is the last character, as in Qiskit.
    private static Dictionary<string, int> CountBits(List<AcquisitionResult> results)
    {
        var bits = results.Cast<ThresholdedResult>().Reverse().ToList();
        return Enumerable.Range(0, bits[0].Values.Count)
            .GroupBy(shot => string.Concat(bits.Select(bit => (int)bit.Values[shot])))
            .ToDictionary(shots => shots.Key, shots => shots.Count());
    }
}

/// <summary>The chip: its calibrations, as OpenPulse, and the cluster that plays them.</summary>
class Device(string folder, string address, string spiPort)
{
    /// <summary>What the hardware configuration calls the cluster.</summary>
    public const string ClusterName = "cluster0";

    private const string LastNode = "cz_local_phases";
    private const int ReadoutShots = 200;
    private const string Unmeasured = "a program must measure each bit of c";
    private const string EmptyDevice = """{"name": "chip", "elements": {}, "edges": {}}""";
    private const string Header = """OPENQASM 3; defcalgrammar "openpulse"; include "device.inc";""";
    private const string ReadZeros =
        Header + "bit[2] c; reset $0; reset $1; c[0] = measure $0; c[1] = measure $1;";
    private const string ReadOnes =
        Header + "bit[2] c; reset $0; reset $1; x $0; x $1; c[0] = measure $0; c[1] = measure $1;";
    private static readonly string[] Qubits = ["q06", "q07"];

    private static readonly string[] Couplers = ["q06_q07"];

    private readonly Tuner.DeviceConfig deviceConfig =
        Tuner.DeviceConfig.FromFile(Path.Combine(folder, "device_config.toml"));
    private readonly Tuner.NodeConfig nodeConfig =
        Tuner.NodeConfig.FromFile(Path.Combine(folder, "node_config.toml"));
    private readonly Tuner.SpiConfig spiConfig = Tuner.SpiConfig.FromFile(Path.Combine(folder, "spi_config.toml"));
    private readonly Tuner.HardwareConfig tunerHardware =
        Tuner.HardwareConfig.FromFile(Path.Combine(folder, "hardware.json"));
    private readonly HardwareConfig hardware = HardwareConfig.FromFile(Path.Combine(folder, "hardware.json"));
    private string calibrations = "";

    /// <summary>What the tuner found, as JSON.</summary>
    public string Properties { get; private set; } = "{}";

    /// <summary>Tunes the qubits and their CZ, then the readout that tells a 0 from a 1.</summary>
    public void Calibrate()
    {
        using (var session = Tuner.Session.Open(new Tuner.SessionOptions
        {
            Qubits = Qubits,
            Couplers = Couplers,
            DeviceConfig = deviceConfig,
            NodeConfig = nodeConfig,
            SpiConfig = spiConfig,
            SpiPort = spiPort,
            HardwareConfig = tunerHardware,
            Clusters = new Dictionary<string, string> { [ClusterName] = address },
        }))
        {
            session.Tune(LastNode);
            using var state = session.GetDeviceState();
            Properties = state.ToJson();
            calibrations = session.GetDeviceFile();
        }
        CalibrateReadout();
    }

    /// <summary>Runs a program, and gives what it measured into each bit of its register `c`.</summary>
    public List<AcquisitionResult> Run(string program, int shots)
    {
        using var device = DeviceConfig.FromJson(EmptyDevice);
        using var compiled = Compiler.Compile(program, device, hardware, new CompileOptions
        {
            Repetitions = shots,
            Includes = new Dictionary<string, string> { ["device.inc"] = calibrations },
        });
        using var cluster = Cluster.Connect(address);
        var results = cluster.Run(compiled.Clusters[ClusterName]);
        var labels = Enumerable.Range(0, results.Count).Select(index => $"c[{index}]").ToList();
        if (labels.Count == 0 || !labels.All(results.ContainsKey))
        {
            throw new ArgumentException(Unmeasured);
        }
        return labels.Select(label => results[label]).ToList();
    }

    // Has each `measure` give a bit, by the line halfway between the points of 0 and of 1.
    private void CalibrateReadout()
    {
        var zeros = Run(ReadZeros, ReadoutShots);
        var ones = Run(ReadOnes, ReadoutShots);
        for (var index = 0; index < Qubits.Length; index++)
        {
            var zero = GetMean(zeros[index]);
            var one = GetMean(ones[index]);
            var rotation = -(one - zero).Phase;
            var threshold = ((zero + one) / 2 * Complex.FromPolarCoordinates(1, rotation)).Real;
            SetThreshold(index, rotation, threshold);
        }
    }

    // Has a qubit's readout turned, and compared with a threshold, by the cluster itself.
    private void SetThreshold(int qubit, double rotation, double threshold)
    {
        var capture = string.Create(CultureInfo.InvariantCulture, $"capture_v2($1, {rotation}, {threshold})");
        calibrations = Regex.Replace(calibrations, $@"capture_v1\((q{qubit}_acquire, \w+)\)", capture);
    }

    // Gives the middle of the points of all shots.
    private static Complex GetMean(AcquisitionResult result)
    {
        var points = ((IqResult)result).Values;
        return points.Aggregate(Complex.Zero, (sum, point) => sum + point) / points.Count;
    }
}
