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
//
// Generated from the abi.json of qrace_tuner by qrace-control-bindgen. Do not edit.

package qrace.tuner.generated;

import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_BOOLEAN;
import static java.lang.foreign.ValueLayout.JAVA_BYTE;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;
import static java.lang.foreign.ValueLayout.JAVA_SHORT;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;

/** The functions of qrace_tuner_ffi, version 2027.1.8. */
public final class QraceTunerApi {
    /** The version of the library this was generated from. */
    public static final String VERSION = "2027.1.8";

    private QraceTunerApi() {
    }

    /**
     * Analyses a dataset for one element, with no instrument, and gives what it found: fits the caller frees
     * with `qrace_tuner_fits_free`.
     */
    public static QraceTunerFits analyse(String node, QraceTunerDataset dataset, String element) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(dataset)) {
            MemorySegment datasetNative = uses.getPointer(dataset);
            MemorySegment fitsNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_analyse(Memory.text(arena, node), datasetNative, Memory.text(arena, element), fitsNative));
            return new QraceTunerFits(fitsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*attributes` what the dataset was run with, a JSON object. It is the dataset's: do not free it.
     */
    public static String datasetGetAttributes(QraceTunerDataset dataset) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(dataset)) {
            MemorySegment datasetNative = uses.getPointer(dataset);
            MemorySegment attributesNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_dataset_get_attributes(datasetNative, attributesNative));
            return Memory.readText(attributesNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*axis` the axis at `index`, from 0, in the order of their names.
     */
    public static QraceTunerAxis datasetGetAxis(QraceTunerDataset dataset, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(dataset)) {
            MemorySegment datasetNative = uses.getPointer(dataset);
            MemorySegment axisNative = arena.allocate(QraceTunerAxis.SIZE, QraceTunerAxis.ALIGNMENT);
            check(Native.qrace_tuner_dataset_get_axis(datasetNative, index, axisNative));
            return QraceTunerAxis.read(axisNative, 0);
        }
    }

    /**
     * Writes to `*count` how many axes the dataset has.
     */
    public static long datasetGetAxisCount(QraceTunerDataset dataset) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(dataset)) {
            MemorySegment datasetNative = uses.getPointer(dataset);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_dataset_get_axis_count(datasetNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes to `*variable` the variable at `index`, from 0, in the order of their names.
     */
    public static QraceTunerVariable datasetGetVariable(QraceTunerDataset dataset, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(dataset)) {
            MemorySegment datasetNative = uses.getPointer(dataset);
            MemorySegment variableNative = arena.allocate(QraceTunerVariable.SIZE, QraceTunerVariable.ALIGNMENT);
            check(Native.qrace_tuner_dataset_get_variable(datasetNative, index, variableNative));
            return QraceTunerVariable.read(variableNative, 0);
        }
    }

    /**
     * Writes to `*count` how many variables the dataset has.
     */
    public static long datasetGetVariableCount(QraceTunerDataset dataset) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(dataset)) {
            MemorySegment datasetNative = uses.getPointer(dataset);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_dataset_get_variable_count(datasetNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Reads the dataset recorded in the folder at `path`, as a session with an output writes it. It is the
     * caller's, to free with `qrace_tuner_dataset_free`.
     */
    public static QraceTunerDataset datasetRead(String path) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment datasetNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_dataset_read(Memory.text(arena, path), datasetNative));
            return new QraceTunerDataset(datasetNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads a device configuration from TOML or JSON text, and checks it.
     *
     * On success `*config` is a handle to free with `qrace_tuner_device_config_free`; on failure it is null.
     * Text that is not a device configuration, or a format it is not read from, is `QRACE_TUNER_INVALID_INPUT`.
     */
    public static QraceTunerDeviceConfig deviceConfigRead(String text, QraceControlFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment configNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_device_config_read(Memory.text(arena, text), format.value, configNative));
            return new QraceTunerDeviceConfig(configNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a device configuration to `*json`, each element with its `all` section under it. Free it with
     * `qrace_tuner_free_string`.
     */
    public static String deviceConfigToJson(QraceTunerDeviceConfig config) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_device_config_to_json(configNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads a device state from JSON, as a run's `results.json`, or TOML text, and checks it: its elements'
     * values, and each status `calibrated` or `not_calibrated`. Free it with `qrace_tuner_device_state_free`.
     */
    public static QraceTunerDeviceState deviceStateRead(String text, QraceControlFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_device_state_read(Memory.text(arena, text), format.value, stateNative));
            return new QraceTunerDeviceState(stateNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a device state to `*toml` as a calibration seed file, `calibration.seed.toml`, which qrace-runner starts from.
     * The couplers are numbered from 0, in the order of their names. Free it with `qrace_tuner_free_string`.
     */
    public static String deviceStateToCalibrationSeed(QraceTunerDeviceState state) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(state)) {
            MemorySegment stateNative = uses.getPointer(state);
            MemorySegment tomlNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_device_state_to_calibration_seed(stateNative, tomlNative));
            return takeText(tomlNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a device state to `*json`, as a run's `results.json`. Free it with `qrace_tuner_free_string`.
     */
    public static String deviceStateToJson(QraceTunerDeviceState state) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(state)) {
            MemorySegment stateNative = uses.getPointer(state);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_device_state_to_json(stateNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*fit` the value at `index`, from 0, in the order of their names.
     */
    public static QraceTunerFit fitsGet(QraceTunerFits fits, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(fits)) {
            MemorySegment fitsNative = uses.getPointer(fits);
            MemorySegment fitNative = arena.allocate(QraceTunerFit.SIZE, QraceTunerFit.ALIGNMENT);
            check(Native.qrace_tuner_fits_get(fitsNative, index, fitNative));
            return QraceTunerFit.read(fitNative, 0);
        }
    }

    /**
     * Writes to `*count` how many values the fits hold.
     */
    public static long fitsGetCount(QraceTunerFits fits) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(fits)) {
            MemorySegment fitsNative = uses.getPointer(fits);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_fits_get_count(fitsNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * The device file of the device as calibrated: OpenPulse that a program includes as `device.inc` to
     * run the calibrated gates through qrace-control. The text is the caller's, to free with
     * `qrace_tuner_free_string`.
     */
    public static String getDeviceFile(QraceTunerSession session) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(session)) {
            MemorySegment sessionNative = uses.getPointer(session);
            MemorySegment openpulseNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_get_device_file(sessionNative, openpulseNative));
            return takeText(openpulseNative.get(ADDRESS, 0));
        }
    }

    /**
     * The device state: each element's values, and its status per node, which a later session may start from.
     * It is the caller's, to free with `qrace_tuner_device_state_free`.
     */
    public static QraceTunerDeviceState getDeviceState(QraceTunerSession session) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(session)) {
            MemorySegment sessionNative = uses.getPointer(session);
            MemorySegment stateNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_get_device_state(sessionNative, stateNative));
            return new QraceTunerDeviceState(stateNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads a hardware configuration from JSON or YAML text, and checks it as qrace-control's
     * `qrace_control_hardware_config_read` does. Free it with `qrace_tuner_hardware_config_free`.
     */
    public static QraceTunerHardwareConfig hardwareConfigRead(String text, QraceControlFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment configNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_hardware_config_read(Memory.text(arena, text), format.value, configNative));
            return new QraceTunerHardwareConfig(configNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a hardware configuration to `*json`. Free it with `qrace_tuner_free_string`.
     */
    public static String hardwareConfigToJson(QraceTunerHardwareConfig config) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_hardware_config_to_json(configNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads limits from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
     * configuration. Free them with `qrace_tuner_limits_free`.
     */
    public static QraceTunerLimits limitsRead(String text, QraceControlFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment limitsNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_limits_read(Memory.text(arena, text), format.value, limitsNative));
            return new QraceTunerLimits(limitsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes limits to `*json`. Free it with `qrace_tuner_free_string`.
     */
    public static String limitsToJson(QraceTunerLimits limits) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(limits)) {
            MemorySegment limitsNative = uses.getPointer(limits);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_limits_to_json(limitsNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads a node configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
     * configuration. Free it with `qrace_tuner_node_config_free`.
     */
    public static QraceTunerNodeConfig nodeConfigRead(String text, QraceControlFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment configNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_node_config_read(Memory.text(arena, text), format.value, configNative));
            return new QraceTunerNodeConfig(configNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a node configuration to `*json`. Free it with `qrace_tuner_free_string`.
     */
    public static String nodeConfigToJson(QraceTunerNodeConfig config) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_node_config_to_json(configNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Opens a session, connecting to each cluster, and to the SPI rack with couplers. The configuration is copied.
     * The session is the caller's, to close with `qrace_tuner_close`.
     */
    public static QraceTunerSession open(QraceTunerSessionConfig config) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment sessionNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_open(configNative, sessionNative));
            return new QraceTunerSession(sessionNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*outcome` the element at `index`, from 0, in the order of their names, and what the node found
     * of it.
     */
    public static QraceTunerOutcome runGet(QraceTunerRun run, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(run)) {
            MemorySegment runNative = uses.getPointer(run);
            MemorySegment outcomeNative = arena.allocate(QraceTunerOutcome.SIZE, QraceTunerOutcome.ALIGNMENT);
            check(Native.qrace_tuner_run_get(runNative, index, outcomeNative));
            return QraceTunerOutcome.read(outcomeNative, 0);
        }
    }

    /**
     * Writes to `*count` how many elements the node ran for.
     */
    public static long runGetCount(QraceTunerRun run) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(run)) {
            MemorySegment runNative = uses.getPointer(run);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_run_get_count(runNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * What the node measured. The dataset is the caller's, to free with `qrace_tuner_dataset_free`, and may outlive the
     * run.
     */
    public static QraceTunerDataset runGetDataset(QraceTunerRun run) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(run)) {
            MemorySegment runNative = uses.getPointer(run);
            MemorySegment datasetNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_run_get_dataset(runNative, datasetNative));
            return new QraceTunerDataset(datasetNative.get(ADDRESS, 0));
        }
    }

    /**
     * What the node found of the element at `index`, from 0. That of an element that is not calibrated is
     * `QRACE_TUNER_INVALID_INPUT`. The fits are the caller's, to free with `qrace_tuner_fits_free`, and may outlive the run.
     */
    public static QraceTunerFits runGetFits(QraceTunerRun run, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(run)) {
            MemorySegment runNative = uses.getPointer(run);
            MemorySegment fitsNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_run_get_fits(runNative, index, fitsNative));
            return new QraceTunerFits(fitsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*node` the name of the node that ran. It is valid until the run is freed.
     */
    public static String runGetNode(QraceTunerRun run) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(run)) {
            MemorySegment runNative = uses.getPointer(run);
            MemorySegment nodeNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_run_get_node(runNative, nodeNative));
            return Memory.readText(nodeNative.get(ADDRESS, 0));
        }
    }

    /**
     * Runs one node for every qubit, or every coupler, calibrated or not, and gives its run: each element's
     * fits or failure, and its dataset. The run is the caller's, to free with `qrace_tuner_run_free`.
     */
    public static QraceTunerRun runNode(QraceTunerSession session, String node) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(session)) {
            MemorySegment sessionNative = uses.getPointer(session);
            MemorySegment runNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_run_node(sessionNative, Memory.text(arena, node), runNative));
            return new QraceTunerRun(runNative.get(ADDRESS, 0));
        }
    }

    /**
     * Says at which address a cluster of the hardware configuration is, `HOST` or `HOST:PORT`.
     */
    public static void sessionConfigAddCluster(QraceTunerSessionConfig config, String name, String address) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            check(Native.qrace_tuner_session_config_add_cluster(configNative, Memory.text(arena, name), Memory.text(arena, address)));
        }
    }

    /**
     * Sets the nodes that `node` runs after, in place of those it runs after in the graph.
     */
    public static void sessionConfigAddDependency(QraceTunerSessionConfig config, String node, String[] nodes) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment nodesNative = Memory.allocate(arena, 8L, 8L, nodes.length);
            for (int i = 0; i < nodes.length; i++) {
                nodesNative.set(ADDRESS, i * 8L, Memory.text(arena, nodes[i]));
            }
            long nodeCountNative = Memory.length("node_count", nodes.length);
            check(Native.qrace_tuner_session_config_add_dependency(configNative, Memory.text(arena, node), nodesNative, nodeCountNative));
        }
    }

    /**
     * Makes the configuration of a session for these qubits, numbered from 0 in this order in the device file.
     * The address of each cluster of the hardware configuration is still to be added. The documents are copied:
     * they may be freed once it returns. Free it with `qrace_tuner_session_config_free`.
     */
    public static QraceTunerSessionConfig sessionConfigNew(String[] qubits, QraceTunerDeviceConfig deviceConfig, QraceTunerHardwareConfig hardwareConfig) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(deviceConfig, hardwareConfig)) {
            MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
            for (int i = 0; i < qubits.length; i++) {
                qubitsNative.set(ADDRESS, i * 8L, Memory.text(arena, qubits[i]));
            }
            long qubitCountNative = Memory.length("qubit_count", qubits.length);
            MemorySegment deviceConfigNative = uses.getPointer(deviceConfig);
            MemorySegment hardwareConfigNative = uses.getPointer(hardwareConfig);
            MemorySegment configNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_session_config_new(qubitsNative, qubitCountNative, deviceConfigNative, hardwareConfigNative, configNative));
            return new QraceTunerSessionConfig(configNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sets the couplers to tune, each of two of the qubits. They need `qrace_tuner_session_config_set_spi`.
     */
    public static void sessionConfigSetCouplers(QraceTunerSessionConfig config, String[] couplers) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment couplersNative = Memory.allocate(arena, 8L, 8L, couplers.length);
            for (int i = 0; i < couplers.length; i++) {
                couplersNative.set(ADDRESS, i * 8L, Memory.text(arena, couplers[i]));
            }
            long couplerCountNative = Memory.length("coupler_count", couplers.length);
            check(Native.qrace_tuner_session_config_set_couplers(configNative, couplersNative, couplerCountNative));
        }
    }

    /**
     * Sets how far the session may go: what is beyond a limit fails its node before it is played or set.
     */
    public static void sessionConfigSetLimits(QraceTunerSessionConfig config, QraceTunerLimits limits) {
        try (Memory.Uses uses = new Memory.Uses(config, limits)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment limitsNative = uses.getPointer(limits);
            check(Native.qrace_tuner_session_config_set_limits(configNative, limitsNative));
        }
    }

    /**
     * Sets how each node is run, in place of the defaults.
     */
    public static void sessionConfigSetNodeConfig(QraceTunerSessionConfig config, QraceTunerNodeConfig nodeConfig) {
        try (Memory.Uses uses = new Memory.Uses(config, nodeConfig)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment nodeConfigNative = uses.getPointer(nodeConfig);
            check(Native.qrace_tuner_session_config_set_node_config(configNative, nodeConfigNative));
        }
    }

    /**
     * Sets the folder that what the session measures and finds is written to. Nothing is written without one.
     */
    public static void sessionConfigSetOutput(QraceTunerSessionConfig config, String output) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            check(Native.qrace_tuner_session_config_set_output(configNative, Memory.text(arena, output)));
        }
    }

    /**
     * Sets where the couplers' currents come from: which DAC biases each, and the port of the SPI rack, a serial
     * port or `socket://HOST:PORT`.
     */
    public static void sessionConfigSetSpi(QraceTunerSessionConfig config, QraceTunerSpiConfig spiConfig, String spiPort) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config, spiConfig)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment spiConfigNative = uses.getPointer(spiConfig);
            check(Native.qrace_tuner_session_config_set_spi(configNative, spiConfigNative, Memory.text(arena, spiPort)));
        }
    }

    /**
     * Sets what an earlier session found, laid over the device configuration.
     */
    public static void sessionConfigSetStart(QraceTunerSessionConfig config, QraceTunerDeviceState start) {
        try (Memory.Uses uses = new Memory.Uses(config, start)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment startNative = uses.getPointer(start);
            check(Native.qrace_tuner_session_config_set_start(configNative, startNative));
        }
    }

    /**
     * Sets how long a cluster may take to answer, and to run a program beyond how long it plays: 60,000 ms if
     * this is not called.
     */
    public static void sessionConfigSetTimeout(QraceTunerSessionConfig config, long timeoutMs) {
        try (Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            check(Native.qrace_tuner_session_config_set_timeout(configNative, timeoutMs));
        }
    }

    /**
     * Reads an SPI configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
     * configuration: each DAC's module, number, ramp and limit, in their ranges. Free it with
     * `qrace_tuner_spi_config_free`.
     */
    public static QraceTunerSpiConfig spiConfigRead(String text, QraceControlFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment configNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_spi_config_read(Memory.text(arena, text), format.value, configNative));
            return new QraceTunerSpiConfig(configNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes an SPI configuration to `*json`, each DAC with its ramp and limit. Free it with
     * `qrace_tuner_free_string`.
     */
    public static String spiConfigToJson(QraceTunerSpiConfig config) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_spi_config_to_json(configNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Starts running these nodes, in the order given, each for every qubit or coupler, calibrated or not, whatever they
     * depend on; one that fails a node is not run for the nodes after it. The tune is as `qrace_tuner_start_tune`'s.
     */
    public static QraceTunerTune startNodes(QraceTunerSession session, String[] nodes) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(session)) {
            MemorySegment sessionNative = uses.getPointer(session);
            MemorySegment nodesNative = Memory.allocate(arena, 8L, 8L, nodes.length);
            for (int i = 0; i < nodes.length; i++) {
                nodesNative.set(ADDRESS, i * 8L, Memory.text(arena, nodes[i]));
            }
            long nodeCountNative = Memory.length("node_count", nodes.length);
            MemorySegment tuneNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_start_nodes(sessionNative, nodesNative, nodeCountNative, tuneNative));
            return new QraceTunerTune(tuneNative.get(ADDRESS, 0));
        }
    }

    /**
     * Starts running `target` and the nodes it depends on, for each element not yet calibrated for them. Go through it
     * with `qrace_tuner_tune_advance`: a node runs only as it is called again after the node's start. Until the tune is at
     * its end or is freed, the session refuses other calls but `qrace_tuner_stop`. The tune is the
     * caller's, to free with `qrace_tuner_tune_free`.
     */
    public static QraceTunerTune startTune(QraceTunerSession session, String target) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(session)) {
            MemorySegment sessionNative = uses.getPointer(session);
            MemorySegment tuneNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_start_tune(sessionNative, Memory.text(arena, target), tuneNative));
            return new QraceTunerTune(tuneNative.get(ADDRESS, 0));
        }
    }

    /**
     * Asks the session's tune to stop before its next node, and a coupler node, of a tune or of
     * `qrace_tuner_run_node`, before its next current: the call that runs it then returns `QRACE_TUNER_STOPPED`, and the
     * couplers' currents are put back. It may be called from any thread. While neither runs, it does nothing. Null is
     * ignored.
     */
    public static void stop(QraceTunerSession session) {
        try (Memory.Uses uses = new Memory.Uses(session)) {
            MemorySegment sessionNative = uses.getPointer(session);
            Native.qrace_tuner_stop(sessionNative);
        }
    }

    /**
     * Goes on to the next event of a tune, and waits for it: until a node starts, or until it has run. `*has_event` is
     * false once every node has run. What ends a tune early, such as `qrace_tuner_stop` or a lost connection, is the
     * status of the call that would have given the event after it.
     */
    public static boolean tuneAdvance(QraceTunerTune tune) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(tune)) {
            MemorySegment tuneNative = uses.getPointer(tune);
            MemorySegment hasEventNative = arena.allocate(1L, 1L);
            check(Native.qrace_tuner_tune_advance(tuneNative, hasEventNative));
            return hasEventNative.get(JAVA_BOOLEAN, 0);
        }
    }

    /**
     * Ends a tune before its last event: stops it, as `qrace_tuner_stop` does, and waits until the node in hand has run.
     * The tune is then at no event, and the session takes other calls. A tune at its end is left as it is.
     */
    public static void tuneEnd(QraceTunerTune tune) {
        try (Memory.Uses uses = new Memory.Uses(tune)) {
            MemorySegment tuneNative = uses.getPointer(tune);
            check(Native.qrace_tuner_tune_end(tuneNative));
        }
    }

    /**
     * Writes to `*event` the event a tune is at. A tune is at none before `qrace_tuner_tune_advance` gives the first and
     * after the last, which is `QRACE_TUNER_INVALID_INPUT`.
     */
    public static QraceTunerEvent tuneGetEvent(QraceTunerTune tune) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(tune)) {
            MemorySegment tuneNative = uses.getPointer(tune);
            MemorySegment eventNative = arena.allocate(QraceTunerEvent.SIZE, QraceTunerEvent.ALIGNMENT);
            check(Native.qrace_tuner_tune_get_event(tuneNative, eventNative));
            return QraceTunerEvent.read(eventNative, 0);
        }
    }

    /**
     * What the node found and measured whose end a tune is at. At the start of one it is `QRACE_TUNER_INVALID_INPUT`. The
     * run is the caller's, to free with `qrace_tuner_run_free`, and may outlive the tune.
     */
    public static QraceTunerRun tuneGetRun(QraceTunerTune tune) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(tune)) {
            MemorySegment tuneNative = uses.getPointer(tune);
            MemorySegment runNative = arena.allocate(8L, 8L);
            check(Native.qrace_tuner_tune_get_run(tuneNative, runNative));
            return new QraceTunerRun(runNative.get(ADDRESS, 0));
        }
    }

    private static void check(int status) {
        if (status == 0) {
            return;
        }
        String message = Memory.readText(Native.qrace_tuner_last_error_message());
        long line = 0;
        long column = 0;
        String detail = null;
        throw new qrace.tuner.TunerException(QraceTunerStatus.of(status), message == null ? "" : message, line, column, detail);
    }

    private static String takeText(MemorySegment text) {
        String read = Memory.readText(text);
        Native.qrace_tuner_free_string(text);
        return read;
    }
}
