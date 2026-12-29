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

import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpServer;
import java.io.IOException;
import java.net.InetSocketAddress;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.stream.Collectors;
import java.util.stream.IntStream;
import qrace.control.AcquisitionResult;
import qrace.control.Chip;
import qrace.control.Cluster;
import qrace.control.CompileOptions;
import qrace.control.Compiler;
import qrace.control.Complex;
import qrace.control.Twin;
import qrace.control.TwinOptions;
import qrace.control.Wiring;
import qrace.tuner.DeviceConfig;
import qrace.tuner.HardwareConfig;
import qrace.tuner.NodeConfig;
import qrace.tuner.Session;
import qrace.tuner.SessionOptions;
import qrace.tuner.SpiConfig;

/**
 * A minimal quantum backend: calibrates a chip, and runs OpenQASM 3 programs sent to it over HTTP.
 *
 * <pre>java --enable-native-access=ALL-UNNAMED Backend.java CHIP_FOLDER [PORT] [CLUSTER_ADDRESS SPI_PORT]</pre>
 *
 * Without the address of a cluster and the port of the SPI rack that biases the coupler, it starts a twin of the chip.
 */
public class Backend {
    private static final List<String> QUBITS = List.of("q06", "q07");
    private static final List<String> COUPLERS = List.of("q06_q07");
    private static final String CLUSTER = "cluster0";
    private static final String LAST_NODE = "cz_local_phases";
    private static final int READOUT_SHOTS = 200;
    private static final String UNMEASURED = "a program must measure each bit of c";
    private static final String EMPTY_DEVICE = "{\"name\": \"chip\", \"elements\": {}, \"edges\": {}}";
    private static final String HEADER = "OPENQASM 3; defcalgrammar \"openpulse\"; include \"device.inc\";";
    private static final String READ_ZEROS =
        HEADER + "bit[2] c; reset $0; reset $1; c[0] = measure $0; c[1] = measure $1;";
    private static final String READ_ONES =
        HEADER + "bit[2] c; reset $0; reset $1; x $0; x $1; c[0] = measure $0; c[1] = measure $1;";

    private final Device device;
    private final List<Job> jobs = new CopyOnWriteArrayList<>();
    /** Does one thing at a time, as the chip does. */
    private final ExecutorService worker = Executors.newSingleThreadExecutor();

    /** Calibrates the device before any job. */
    Backend(Device device) {
        this.device = device;
        worker.execute(this::calibrate);
    }

    /** Serves the chip that the command line names. */
    public static void main(String[] args) throws IOException {
        var folder = Path.of(args[0]);
        int port = args.length > 1 ? Integer.parseInt(args[1]) : 8000;
        if (args.length > 2) {
            new Backend(new Device(folder, args[2], args[3])).serve(port);
            return;
        }
        try (var chip = Chip.fromFile(folder.resolve("chip.toml"));
                var wiring = Wiring.fromFile(folder.resolve("wiring.toml"))) {
            var twin = Twin.start(chip, wiring, new TwinOptions().withCluster(CLUSTER));
            Runtime.getRuntime().addShutdownHook(new Thread(twin::close));
            new Backend(new Device(folder, twin.clusterAddress(), twin.rackAddresses().get("spi"))).serve(port);
        }
    }

    /** Answers requests until the program is stopped. */
    private void serve(int port) throws IOException {
        var server = HttpServer.create(new InetSocketAddress("localhost", port), 0);
        server.createContext("/", this::handle);
        server.start();
        System.out.println("listening on http://localhost:" + port);
    }

    /** Sends the answer to a request, as JSON. */
    private void handle(HttpExchange exchange) throws IOException {
        try (exchange) {
            var body = new String(exchange.getRequestBody().readAllBytes(), StandardCharsets.UTF_8);
            var uri = exchange.getRequestURI();
            var reply = answer(exchange.getRequestMethod() + " " + uri.getPath(), uri.getQuery(), body);
            var json = reply.json().getBytes(StandardCharsets.UTF_8);
            exchange.getResponseHeaders().set("Content-Type", "application/json");
            exchange.sendResponseHeaders(reply.status(), json.length);
            exchange.getResponseBody().write(json);
        }
    }

    /** Gives the answer to a request, whose route is its method and its path. */
    private Reply answer(String route, String query, String body) {
        if (route.matches("GET /jobs/\\d{1,9}")) {
            int id = Integer.parseInt(route.substring("GET /jobs/".length()));
            return id < jobs.size() ? new Reply(200, jobs.get(id).toJson()) : Reply.ofError(404, "there is no job " + id);
        }
        return switch (route) {
            case "POST /jobs" -> {
                var shots = query == null ? "1000" : query.replaceFirst("^shots=", "");
                yield shots.matches("\\d{1,9}")
                    ? new Reply(201, addJob(body, Integer.parseInt(shots)).toJson())
                    : Reply.ofError(400, "shots is no number: " + shots);
            }
            case "POST /recalibration/init" -> {
                worker.execute(this::calibrate);
                yield new Reply(202, "{\"status\": \"pending\"}");
            }
            case "GET /health" -> new Reply(200, "{\"status\": \"ok\"}");
            case "GET /dynamic-properties" -> new Reply(200, device.properties);
            default -> Reply.ofError(404, "there is no " + route);
        };
    }

    /** Calibrates the device, or says why it could not. */
    private void calibrate() {
        try {
            device.calibrate();
        } catch (RuntimeException error) {
            System.err.println("a calibration failed: " + error.getMessage());
        }
    }

    /** Puts a program in the queue. */
    private synchronized Job addJob(String program, int shots) {
        var job = new Job(jobs.size(), "pending", "");
        jobs.add(job);
        worker.execute(() -> runJob(job.id(), program, shots));
        return job;
    }

    /** Runs a job's program, and keeps its counts, or why it has none. */
    private void runJob(int id, String program, int shots) {
        jobs.set(id, new Job(id, "executing", ""));
        try {
            var counts = countBits(device.run(program, shots)).entrySet().stream()
                .map(count -> "\"" + count.getKey() + "\": " + count.getValue())
                .collect(Collectors.joining(", "));
            jobs.set(id, new Job(id, "successful", ", \"counts\": {" + counts + "}"));
        } catch (RuntimeException error) {
            jobs.set(id, new Job(id, "failed", ", \"error\": " + toText(error.getMessage())));
        }
    }

    /** Counts the shots of each outcome. Bit 0 is the last character, as in Qiskit. */
    private static Map<String, Integer> countBits(List<AcquisitionResult> results) {
        var bits = results.stream().map(result -> ((AcquisitionResult.Thresholded) result).values()).toList();
        var counts = new TreeMap<String, Integer>();
        for (int shot = 0; shot < bits.get(0).size(); shot++) {
            var outcome = new StringBuilder();
            for (var values : bits) {
                outcome.append(values.get(shot).intValue());
            }
            counts.merge(outcome.reverse().toString(), 1, Integer::sum);
        }
        return counts;
    }

    /** Gives a text as JSON has it. */
    private static String toText(String text) {
        var escaped = String.valueOf(text).replace("\\", "\\\\").replace("\"", "\\\"").replaceAll("\\p{Cntrl}", " ");
        return "\"" + escaped + "\"";
    }

    /** A program that was sent: its status, and what else its JSON says. */
    private record Job(int id, String status, String result) {
        String toJson() {
            return "{\"job_id\": " + id + ", \"status\": \"" + status + "\"" + result + "}";
        }
    }

    /** The answer to a request: its status, and its JSON. */
    private record Reply(int status, String json) {
        static Reply ofError(int status, String message) {
            return new Reply(status, "{\"error\": " + toText(message) + "}");
        }
    }

    /** The chip: its calibrations, as OpenPulse, and the cluster that plays them. */
    private static class Device {
        private final String address;
        private final String spiPort;
        private final DeviceConfig deviceConfig;
        private final NodeConfig nodeConfig;
        private final SpiConfig spiConfig;
        private final HardwareConfig tunerHardware;
        private final qrace.control.HardwareConfig hardware;
        private String calibrations = "";
        /** Read by the server while the worker calibrates. */
        private volatile String properties = "{}";

        /** Reads what is known of the chip before it is calibrated. */
        Device(Path folder, String address, String spiPort) throws IOException {
            this.address = address;
            this.spiPort = spiPort;
            deviceConfig = DeviceConfig.fromFile(folder.resolve("device_config.toml"));
            nodeConfig = NodeConfig.fromFile(folder.resolve("node_config.toml"));
            spiConfig = SpiConfig.fromFile(folder.resolve("spi_config.toml"));
            tunerHardware = HardwareConfig.fromFile(folder.resolve("hardware.json"));
            hardware = qrace.control.HardwareConfig.fromFile(folder.resolve("hardware.json"));
        }

        /** Tunes the qubits and their CZ, then the readout that tells a 0 from a 1. */
        void calibrate() {
            var options = new SessionOptions(QUBITS, deviceConfig, tunerHardware, Map.of(CLUSTER, address))
                .withNodeConfig(nodeConfig)
                .withCouplers(COUPLERS, spiConfig, spiPort);
            try (var session = Session.open(options)) {
                session.tune(LAST_NODE);
                calibrations = session.getDeviceFile();
                try (var state = session.getDeviceState()) {
                    properties = state.toJson();
                }
            }
            calibrateReadout();
        }

        /** Has each `measure` give a bit, by the line halfway between the points of 0 and of 1. */
        private void calibrateReadout() {
            var zeros = run(READ_ZEROS, READOUT_SHOTS);
            var ones = run(READ_ONES, READOUT_SHOTS);
            for (int index = 0; index < QUBITS.size(); index++) {
                var zero = getMean(zeros.get(index));
                var one = getMean(ones.get(index));
                double rotation = -Math.atan2(one.imaginary() - zero.imaginary(), one.real() - zero.real());
                double threshold = (zero.real() + one.real()) / 2 * Math.cos(rotation)
                    - (zero.imaginary() + one.imaginary()) / 2 * Math.sin(rotation);
                setThreshold(index, rotation, threshold);
            }
        }

        /** Has a qubit's readout turned, and compared with a threshold, by the cluster itself. */
        private void setThreshold(int qubit, double rotation, double threshold) {
            calibrations = calibrations.replaceFirst(
                "capture_v1\\((q" + qubit + "_acquire, \\w+)\\)",
                "capture_v2($1, " + rotation + ", " + threshold + ")");
        }

        /** Runs a program, and gives what it measured into each bit of its register `c`. */
        List<AcquisitionResult> run(String program, int shots) {
            var options = new CompileOptions().withRepetitions(shots).withInclude("device.inc", calibrations);
            try (var chip = qrace.control.DeviceConfig.fromJson(EMPTY_DEVICE);
                    var compiled = Compiler.compile(program, chip, hardware, options);
                    var cluster = Cluster.connect(address)) {
                var results = cluster.run(compiled.clusters().get(CLUSTER));
                var labels = IntStream.range(0, results.size()).mapToObj(index -> "c[" + index + "]").toList();
                if (labels.isEmpty() || !results.keySet().containsAll(labels)) {
                    throw new IllegalArgumentException(UNMEASURED);
                }
                return labels.stream().map(results::get).toList();
            }
        }

        /** Gives the middle of the points of all shots. */
        private static Complex getMean(AcquisitionResult result) {
            var points = ((AcquisitionResult.Iq) result).values();
            return new Complex(
                points.stream().mapToDouble(Complex::real).average().orElseThrow(),
                points.stream().mapToDouble(Complex::imaginary).average().orElseThrow());
        }
    }
}
