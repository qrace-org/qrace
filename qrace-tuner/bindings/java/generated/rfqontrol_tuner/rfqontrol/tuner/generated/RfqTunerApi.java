// This code is part of rfqontrol-tuner.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Generated from the abi.json of rfqontrol_tuner by rfqontrol-bindgen. Do not edit.

package rfqontrol.tuner.generated;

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

/** The functions of rfqontrol_tuner_ffi, version 2026.12.0. */
public final class RfqTunerApi {
    /** The version of the library this was generated from. */
    public static final String VERSION = "2026.12.0";

    private RfqTunerApi() {
    }

    /**
     * Analyses a dataset for one element, with no instrument, and gives what it found: fits the caller frees
     * with `rfq_tuner_fits_free`.
     */
    public static RfqTunerFits analyse(String node, RfqTunerDataset dataset, String element) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(dataset)) {
            MemorySegment datasetNative = uses.getPointer(dataset);
            MemorySegment fitsNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_analyse(Memory.text(arena, node), datasetNative, Memory.text(arena, element), fitsNative));
            return new RfqTunerFits(fitsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*attributes` what the dataset was run with, a JSON object. It is the dataset's: do not free it.
     */
    public static String datasetGetAttributes(RfqTunerDataset dataset) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(dataset)) {
            MemorySegment datasetNative = uses.getPointer(dataset);
            MemorySegment attributesNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_dataset_get_attributes(datasetNative, attributesNative));
            return Memory.readText(attributesNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*axis` the axis at `index`, from 0, in the order of their names.
     */
    public static RfqTunerAxis datasetGetAxis(RfqTunerDataset dataset, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(dataset)) {
            MemorySegment datasetNative = uses.getPointer(dataset);
            MemorySegment axisNative = arena.allocate(RfqTunerAxis.SIZE, RfqTunerAxis.ALIGNMENT);
            check(Native.rfq_tuner_dataset_get_axis(datasetNative, index, axisNative));
            return RfqTunerAxis.read(axisNative, 0);
        }
    }

    /**
     * Writes to `*count` how many axes the dataset has.
     */
    public static long datasetGetAxisCount(RfqTunerDataset dataset) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(dataset)) {
            MemorySegment datasetNative = uses.getPointer(dataset);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_dataset_get_axis_count(datasetNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes to `*variable` the variable at `index`, from 0, in the order of their names.
     */
    public static RfqTunerVariable datasetGetVariable(RfqTunerDataset dataset, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(dataset)) {
            MemorySegment datasetNative = uses.getPointer(dataset);
            MemorySegment variableNative = arena.allocate(RfqTunerVariable.SIZE, RfqTunerVariable.ALIGNMENT);
            check(Native.rfq_tuner_dataset_get_variable(datasetNative, index, variableNative));
            return RfqTunerVariable.read(variableNative, 0);
        }
    }

    /**
     * Writes to `*count` how many variables the dataset has.
     */
    public static long datasetGetVariableCount(RfqTunerDataset dataset) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(dataset)) {
            MemorySegment datasetNative = uses.getPointer(dataset);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_dataset_get_variable_count(datasetNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Reads the dataset recorded in the folder at `path`, as a session with an output writes it. It is the
     * caller's, to free with `rfq_tuner_dataset_free`.
     */
    public static RfqTunerDataset datasetRead(String path) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment datasetNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_dataset_read(Memory.text(arena, path), datasetNative));
            return new RfqTunerDataset(datasetNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads a device configuration from TOML or JSON text, and checks it.
     *
     * On success `*config` is a handle to free with `rfq_tuner_device_config_free`; on failure it is null.
     * Text that is not a device configuration, or a format it is not read from, is `RFQ_TUNER_INVALID_INPUT`.
     */
    public static RfqTunerDeviceConfig deviceConfigRead(String text, RfqFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment configNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_device_config_read(Memory.text(arena, text), format.value, configNative));
            return new RfqTunerDeviceConfig(configNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a device configuration to `*json`, each element with its `all` section under it. Free it with
     * `rfq_tuner_free_string`.
     */
    public static String deviceConfigToJson(RfqTunerDeviceConfig config) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_device_config_to_json(configNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads a device state from JSON, as a run's `results.json`, or TOML text, and checks it: its elements'
     * values, and each status `calibrated` or `not_calibrated`. Free it with `rfq_tuner_device_state_free`.
     */
    public static RfqTunerDeviceState deviceStateRead(String text, RfqFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment stateNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_device_state_read(Memory.text(arena, text), format.value, stateNative));
            return new RfqTunerDeviceState(stateNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a device state to `*json`, as a run's `results.json`. Free it with `rfq_tuner_free_string`.
     */
    public static String deviceStateToJson(RfqTunerDeviceState state) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(state)) {
            MemorySegment stateNative = uses.getPointer(state);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_device_state_to_json(stateNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*fit` the value at `index`, from 0, in the order of their names.
     */
    public static RfqTunerFit fitsGet(RfqTunerFits fits, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(fits)) {
            MemorySegment fitsNative = uses.getPointer(fits);
            MemorySegment fitNative = arena.allocate(RfqTunerFit.SIZE, RfqTunerFit.ALIGNMENT);
            check(Native.rfq_tuner_fits_get(fitsNative, index, fitNative));
            return RfqTunerFit.read(fitNative, 0);
        }
    }

    /**
     * Writes to `*count` how many values the fits hold.
     */
    public static long fitsGetCount(RfqTunerFits fits) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(fits)) {
            MemorySegment fitsNative = uses.getPointer(fits);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_fits_get_count(fitsNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * The device file of the device as calibrated: OpenPulse that a program includes as `device.inc` to
     * run the calibrated gates through rfqontrol. The text is the caller's, to free with
     * `rfq_tuner_free_string`.
     */
    public static String getDeviceFile(RfqTunerSession session) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(session)) {
            MemorySegment sessionNative = uses.getPointer(session);
            MemorySegment openpulseNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_get_device_file(sessionNative, openpulseNative));
            return takeText(openpulseNative.get(ADDRESS, 0));
        }
    }

    /**
     * The device state: each element's values, and its status per node, which a later session may start from.
     * It is the caller's, to free with `rfq_tuner_device_state_free`.
     */
    public static RfqTunerDeviceState getDeviceState(RfqTunerSession session) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(session)) {
            MemorySegment sessionNative = uses.getPointer(session);
            MemorySegment stateNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_get_device_state(sessionNative, stateNative));
            return new RfqTunerDeviceState(stateNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads a hardware configuration from JSON or YAML text, and checks it as rfqontrol's
     * `rfq_hardware_config_read` does. Free it with `rfq_tuner_hardware_config_free`.
     */
    public static RfqTunerHardwareConfig hardwareConfigRead(String text, RfqFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment configNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_hardware_config_read(Memory.text(arena, text), format.value, configNative));
            return new RfqTunerHardwareConfig(configNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a hardware configuration to `*json`. Free it with `rfq_tuner_free_string`.
     */
    public static String hardwareConfigToJson(RfqTunerHardwareConfig config) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_hardware_config_to_json(configNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads a node configuration from TOML or JSON text, as `rfq_tuner_device_config_read` reads a device
     * configuration. Free it with `rfq_tuner_node_config_free`.
     */
    public static RfqTunerNodeConfig nodeConfigRead(String text, RfqFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment configNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_node_config_read(Memory.text(arena, text), format.value, configNative));
            return new RfqTunerNodeConfig(configNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a node configuration to `*json`. Free it with `rfq_tuner_free_string`.
     */
    public static String nodeConfigToJson(RfqTunerNodeConfig config) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_node_config_to_json(configNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Opens a session, connecting to each cluster, and to the SPI rack with couplers. The configuration is copied.
     * The session is the caller's, to close with `rfq_tuner_close`.
     */
    public static RfqTunerSession open(RfqTunerSessionConfig config) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment sessionNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_open(configNative, sessionNative));
            return new RfqTunerSession(sessionNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*outcome` the element at `index`, from 0, in the order of their names, and what the node found
     * of it.
     */
    public static RfqTunerOutcome runGet(RfqTunerRun run, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(run)) {
            MemorySegment runNative = uses.getPointer(run);
            MemorySegment outcomeNative = arena.allocate(RfqTunerOutcome.SIZE, RfqTunerOutcome.ALIGNMENT);
            check(Native.rfq_tuner_run_get(runNative, index, outcomeNative));
            return RfqTunerOutcome.read(outcomeNative, 0);
        }
    }

    /**
     * Writes to `*count` how many elements the node ran for.
     */
    public static long runGetCount(RfqTunerRun run) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(run)) {
            MemorySegment runNative = uses.getPointer(run);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_run_get_count(runNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * What the node measured. The dataset is the caller's, to free with `rfq_tuner_dataset_free`, and may outlive the
     * run.
     */
    public static RfqTunerDataset runGetDataset(RfqTunerRun run) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(run)) {
            MemorySegment runNative = uses.getPointer(run);
            MemorySegment datasetNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_run_get_dataset(runNative, datasetNative));
            return new RfqTunerDataset(datasetNative.get(ADDRESS, 0));
        }
    }

    /**
     * What the node found of the element at `index`, from 0. That of an element that is not calibrated is
     * `RFQ_TUNER_INVALID_INPUT`. The fits are the caller's, to free with `rfq_tuner_fits_free`, and may outlive the run.
     */
    public static RfqTunerFits runGetFits(RfqTunerRun run, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(run)) {
            MemorySegment runNative = uses.getPointer(run);
            MemorySegment fitsNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_run_get_fits(runNative, index, fitsNative));
            return new RfqTunerFits(fitsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*node` the name of the node that ran. It is valid until the run is freed.
     */
    public static String runGetNode(RfqTunerRun run) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(run)) {
            MemorySegment runNative = uses.getPointer(run);
            MemorySegment nodeNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_run_get_node(runNative, nodeNative));
            return Memory.readText(nodeNative.get(ADDRESS, 0));
        }
    }

    /**
     * Runs one node for every qubit, or every coupler, calibrated or not, and gives its run: each element's
     * fits or failure, and its dataset. The run is the caller's, to free with `rfq_tuner_run_free`.
     */
    public static RfqTunerRun runNode(RfqTunerSession session, String node) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(session)) {
            MemorySegment sessionNative = uses.getPointer(session);
            MemorySegment runNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_run_node(sessionNative, Memory.text(arena, node), runNative));
            return new RfqTunerRun(runNative.get(ADDRESS, 0));
        }
    }

    /**
     * Says at which address a cluster of the hardware configuration is, `HOST` or `HOST:PORT`.
     */
    public static void sessionConfigAddCluster(RfqTunerSessionConfig config, String name, String address) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            check(Native.rfq_tuner_session_config_add_cluster(configNative, Memory.text(arena, name), Memory.text(arena, address)));
        }
    }

    /**
     * Sets the nodes that `node` runs after, in place of those it runs after in the graph.
     */
    public static void sessionConfigAddDependency(RfqTunerSessionConfig config, String node, String[] nodes) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment nodesNative = Memory.allocate(arena, 8L, 8L, nodes.length);
            for (int i = 0; i < nodes.length; i++) {
                nodesNative.set(ADDRESS, i * 8L, Memory.text(arena, nodes[i]));
            }
            long nodeCountNative = Memory.length("node_count", nodes.length);
            check(Native.rfq_tuner_session_config_add_dependency(configNative, Memory.text(arena, node), nodesNative, nodeCountNative));
        }
    }

    /**
     * Makes the configuration of a session for these qubits, numbered from 0 in this order in the device file.
     * The address of each cluster of the hardware configuration is still to be added. The documents are copied:
     * they may be freed once it returns. Free it with `rfq_tuner_session_config_free`.
     */
    public static RfqTunerSessionConfig sessionConfigNew(String[] qubits, RfqTunerDeviceConfig deviceConfig, RfqTunerHardwareConfig hardwareConfig) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(deviceConfig, hardwareConfig)) {
            MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
            for (int i = 0; i < qubits.length; i++) {
                qubitsNative.set(ADDRESS, i * 8L, Memory.text(arena, qubits[i]));
            }
            long qubitCountNative = Memory.length("qubit_count", qubits.length);
            MemorySegment deviceConfigNative = uses.getPointer(deviceConfig);
            MemorySegment hardwareConfigNative = uses.getPointer(hardwareConfig);
            MemorySegment configNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_session_config_new(qubitsNative, qubitCountNative, deviceConfigNative, hardwareConfigNative, configNative));
            return new RfqTunerSessionConfig(configNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sets the couplers to tune, each of two of the qubits. They need `rfq_tuner_session_config_set_spi`.
     */
    public static void sessionConfigSetCouplers(RfqTunerSessionConfig config, String[] couplers) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment couplersNative = Memory.allocate(arena, 8L, 8L, couplers.length);
            for (int i = 0; i < couplers.length; i++) {
                couplersNative.set(ADDRESS, i * 8L, Memory.text(arena, couplers[i]));
            }
            long couplerCountNative = Memory.length("coupler_count", couplers.length);
            check(Native.rfq_tuner_session_config_set_couplers(configNative, couplersNative, couplerCountNative));
        }
    }

    /**
     * Sets how each node is run, in place of the defaults.
     */
    public static void sessionConfigSetNodeConfig(RfqTunerSessionConfig config, RfqTunerNodeConfig nodeConfig) {
        try (Memory.Uses uses = new Memory.Uses(config, nodeConfig)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment nodeConfigNative = uses.getPointer(nodeConfig);
            check(Native.rfq_tuner_session_config_set_node_config(configNative, nodeConfigNative));
        }
    }

    /**
     * Sets the folder that what the session measures and finds is written to. Nothing is written without one.
     */
    public static void sessionConfigSetOutput(RfqTunerSessionConfig config, String output) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            check(Native.rfq_tuner_session_config_set_output(configNative, Memory.text(arena, output)));
        }
    }

    /**
     * Sets where the couplers' currents come from: which DAC biases each, and the port of the SPI rack, a serial
     * port or `socket://HOST:PORT`.
     */
    public static void sessionConfigSetSpi(RfqTunerSessionConfig config, RfqTunerSpiConfig spiConfig, String spiPort) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config, spiConfig)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment spiConfigNative = uses.getPointer(spiConfig);
            check(Native.rfq_tuner_session_config_set_spi(configNative, spiConfigNative, Memory.text(arena, spiPort)));
        }
    }

    /**
     * Sets what an earlier session found, laid over the device configuration.
     */
    public static void sessionConfigSetStart(RfqTunerSessionConfig config, RfqTunerDeviceState start) {
        try (Memory.Uses uses = new Memory.Uses(config, start)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment startNative = uses.getPointer(start);
            check(Native.rfq_tuner_session_config_set_start(configNative, startNative));
        }
    }

    /**
     * Sets how long a cluster may take to answer, and to run a program beyond how long it plays: 60,000 ms if
     * this is not called.
     */
    public static void sessionConfigSetTimeout(RfqTunerSessionConfig config, long timeoutMs) {
        try (Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            check(Native.rfq_tuner_session_config_set_timeout(configNative, timeoutMs));
        }
    }

    /**
     * Reads an SPI configuration from TOML or JSON text, as `rfq_tuner_device_config_read` reads a device
     * configuration: each DAC's module, number, ramp and limit, in their ranges. Free it with
     * `rfq_tuner_spi_config_free`.
     */
    public static RfqTunerSpiConfig spiConfigRead(String text, RfqFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment configNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_spi_config_read(Memory.text(arena, text), format.value, configNative));
            return new RfqTunerSpiConfig(configNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes an SPI configuration to `*json`, each DAC with its ramp and limit. Free it with
     * `rfq_tuner_free_string`.
     */
    public static String spiConfigToJson(RfqTunerSpiConfig config) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_spi_config_to_json(configNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Starts running these nodes, in the order given, each for every qubit or coupler, calibrated or not, whatever they
     * depend on; one that fails a node is not run for the nodes after it. The tune is as `rfq_tuner_start_tune`'s.
     */
    public static RfqTunerTune startNodes(RfqTunerSession session, String[] nodes) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(session)) {
            MemorySegment sessionNative = uses.getPointer(session);
            MemorySegment nodesNative = Memory.allocate(arena, 8L, 8L, nodes.length);
            for (int i = 0; i < nodes.length; i++) {
                nodesNative.set(ADDRESS, i * 8L, Memory.text(arena, nodes[i]));
            }
            long nodeCountNative = Memory.length("node_count", nodes.length);
            MemorySegment tuneNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_start_nodes(sessionNative, nodesNative, nodeCountNative, tuneNative));
            return new RfqTunerTune(tuneNative.get(ADDRESS, 0));
        }
    }

    /**
     * Starts running `target` and the nodes it depends on, for each element not yet calibrated for them. Go through it
     * with `rfq_tuner_tune_advance`: a node runs only as it is called again after the node's start. Until the tune is at
     * its end or is freed, the session refuses other calls but `rfq_tuner_stop`. The tune is the
     * caller's, to free with `rfq_tuner_tune_free`.
     */
    public static RfqTunerTune startTune(RfqTunerSession session, String target) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(session)) {
            MemorySegment sessionNative = uses.getPointer(session);
            MemorySegment tuneNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_start_tune(sessionNative, Memory.text(arena, target), tuneNative));
            return new RfqTunerTune(tuneNative.get(ADDRESS, 0));
        }
    }

    /**
     * Asks the session's tune to stop before its next node, and a coupler node, of a tune or of
     * `rfq_tuner_run_node`, before its next current: the call that runs it then returns `RFQ_TUNER_STOPPED`, and the
     * couplers' currents are put back. It may be called from any thread. While neither runs, it does nothing. Null is
     * ignored.
     */
    public static void stop(RfqTunerSession session) {
        try (Memory.Uses uses = new Memory.Uses(session)) {
            MemorySegment sessionNative = uses.getPointer(session);
            Native.rfq_tuner_stop(sessionNative);
        }
    }

    /**
     * Goes on to the next event of a tune, and waits for it: until a node starts, or until it has run. `*has_event` is
     * false once every node has run. What ends a tune early, such as `rfq_tuner_stop` or a lost connection, is the
     * status of the call that would have given the event after it.
     */
    public static boolean tuneAdvance(RfqTunerTune tune) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(tune)) {
            MemorySegment tuneNative = uses.getPointer(tune);
            MemorySegment hasEventNative = arena.allocate(1L, 1L);
            check(Native.rfq_tuner_tune_advance(tuneNative, hasEventNative));
            return hasEventNative.get(JAVA_BOOLEAN, 0);
        }
    }

    /**
     * Ends a tune before its last event: stops it, as `rfq_tuner_stop` does, and waits until the node in hand has run.
     * The tune is then at no event, and the session takes other calls. A tune at its end is left as it is.
     */
    public static void tuneEnd(RfqTunerTune tune) {
        try (Memory.Uses uses = new Memory.Uses(tune)) {
            MemorySegment tuneNative = uses.getPointer(tune);
            check(Native.rfq_tuner_tune_end(tuneNative));
        }
    }

    /**
     * Writes to `*event` the event a tune is at. A tune is at none before `rfq_tuner_tune_advance` gives the first and
     * after the last, which is `RFQ_TUNER_INVALID_INPUT`.
     */
    public static RfqTunerEvent tuneGetEvent(RfqTunerTune tune) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(tune)) {
            MemorySegment tuneNative = uses.getPointer(tune);
            MemorySegment eventNative = arena.allocate(RfqTunerEvent.SIZE, RfqTunerEvent.ALIGNMENT);
            check(Native.rfq_tuner_tune_get_event(tuneNative, eventNative));
            return RfqTunerEvent.read(eventNative, 0);
        }
    }

    /**
     * What the node found and measured whose end a tune is at. At the start of one it is `RFQ_TUNER_INVALID_INPUT`. The
     * run is the caller's, to free with `rfq_tuner_run_free`, and may outlive the tune.
     */
    public static RfqTunerRun tuneGetRun(RfqTunerTune tune) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(tune)) {
            MemorySegment tuneNative = uses.getPointer(tune);
            MemorySegment runNative = arena.allocate(8L, 8L);
            check(Native.rfq_tuner_tune_get_run(tuneNative, runNative));
            return new RfqTunerRun(runNative.get(ADDRESS, 0));
        }
    }

    private static void check(int status) {
        if (status == 0) {
            return;
        }
        String message = Memory.readText(Native.rfq_tuner_last_error_message());
        long line = 0;
        long column = 0;
        String detail = null;
        throw new rfqontrol.tuner.RfqontrolTunerException(RfqTunerStatus.of(status), message == null ? "" : message, line, column, detail);
    }

    private static String takeText(MemorySegment text) {
        String read = Memory.readText(text);
        Native.rfq_tuner_free_string(text);
        return read;
    }
}
