// This code is part of rfqontrol.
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
// Generated from the abi.json of rfqontrol by rfqontrol-bindgen. Do not edit.

package rfqontrol.generated;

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

/** The functions of rfqontrol_ffi, version 2026.12.0. */
public final class RfqApi {
    /** The version of the library this was generated from. */
    public static final String VERSION = "2026.12.0";

    /**
     * The most modules an SPI rack holds: they are at the addresses 1 to 15.
     */
    public static final int SPI_MAX_MODULES = 15;

    private RfqApi() {
    }

    /**
     * Writes to `*acquisition` the acquisition at `index`, from 0, in the order of the names as
     * strings. Its pointers are valid until the acquisitions are freed.
     */
    public static RfqAcquisition acquisitionsGet(RfqAcquisitions acquisitions, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(acquisitions)) {
            MemorySegment acquisitionsNative = uses.getPointer(acquisitions);
            MemorySegment acquisitionNative = arena.allocate(RfqAcquisition.SIZE, RfqAcquisition.ALIGNMENT);
            check(Native.rfq_acquisitions_get(acquisitionsNative, index, acquisitionNative));
            return RfqAcquisition.read(acquisitionNative, 0);
        }
    }

    /**
     * Writes to `*count` how many acquisitions there are.
     */
    public static long acquisitionsGetCount(RfqAcquisitions acquisitions) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(acquisitions)) {
            MemorySegment acquisitionsNative = uses.getPointer(acquisitions);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.rfq_acquisitions_get_count(acquisitionsNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes to `*map` the channel map a handle holds. Its pointers are valid until the handle is
     * freed.
     */
    public static RfqChannelMap channelsGet(RfqChannels channels) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(channels)) {
            MemorySegment channelsNative = uses.getPointer(channels);
            MemorySegment mapNative = arena.allocate(RfqChannelMap.SIZE, RfqChannelMap.ALIGNMENT);
            check(Native.rfq_channels_get(channelsNative, mapNative));
            return RfqChannelMap.read(mapNative, 0);
        }
    }

    /**
     * Reads one cluster's instructions from JSON, as `rfq_cluster_instructions_to_json` writes them.
     * An attribute they do not have, or one of the wrong type, is `RFQ_INVALID_INPUT`. Free them with
     * `rfq_cluster_instructions_free`.
     */
    public static RfqClusterInstructions clusterInstructionsRead(String text, RfqFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment instructionsNative = arena.allocate(8L, 8L);
            check(Native.rfq_cluster_instructions_read(Memory.text(arena, text), format.value, instructionsNative));
            return new RfqClusterInstructions(instructionsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes one cluster's instructions to `*json`. Free it with `rfq_free_string`.
     */
    public static String clusterInstructionsToJson(RfqClusterInstructions instructions) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(instructions)) {
            MemorySegment instructionsNative = uses.getPointer(instructions);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_cluster_instructions_to_json(instructionsNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.
     *
     * `options` is null, or as for `rfq_convert_to_schedule`. On success `*compiled` is a handle to
     * free with `rfq_compiled_instructions_free`; on failure it is null.
     */
    public static RfqCompiledInstructions compile(String qasm, RfqDeviceConfig device, RfqHardwareConfig hardware, long repetitions, RfqConversionOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(device, hardware, options)) {
            MemorySegment deviceNative = uses.getPointer(device);
            MemorySegment hardwareNative = uses.getPointer(hardware);
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment compiledNative = arena.allocate(8L, 8L);
            check(Native.rfq_compile(Memory.text(arena, qasm), deviceNative, hardwareNative, Memory.toU32(repetitions), optionsNative, compiledNative));
            return new RfqCompiledInstructions(compiledNative.get(ADDRESS, 0));
        }
    }

    /**
     * Compiles a schedule of gates and pulse-level operations to a timed schedule, which
     * `rfq_qblox_compile` takes.
     *
     * On success `*timed` is a handle to free with `rfq_timed_schedule_free`; on failure it is null.
     */
    public static RfqTimedSchedule compileToDevice(RfqSchedule schedule, RfqDeviceConfig device) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(schedule, device)) {
            MemorySegment scheduleNative = uses.getPointer(schedule);
            MemorySegment deviceNative = uses.getPointer(device);
            MemorySegment timedNative = arena.allocate(8L, 8L);
            check(Native.rfq_compile_to_device(scheduleNative, deviceNative, timedNative));
            return new RfqTimedSchedule(timedNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*instructions` a handle of the instructions of the cluster `name`, which
     * `rfq_qblox_prepare` takes. Free it with `rfq_cluster_instructions_free`. Fails with
     * `RFQ_INVALID_INPUT`, and writes null, if no such cluster was compiled for.
     */
    public static RfqClusterInstructions compiledInstructionsGetCluster(RfqCompiledInstructions compiled, String name) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(compiled)) {
            MemorySegment compiledNative = uses.getPointer(compiled);
            MemorySegment instructionsNative = arena.allocate(8L, 8L);
            check(Native.rfq_compiled_instructions_get_cluster(compiledNative, Memory.text(arena, name), instructionsNative));
            return new RfqClusterInstructions(instructionsNative.get(ADDRESS, 0));
        }
    }

    /** What {@link #compiledInstructionsGetGeneric} returns. */
    public record CompiledInstructionsGetGenericResult(String name, double value) {
    }

    /**
     * Writes the setting at `index`, from 0, of the local oscillators outside the clusters: to
     * `*name` what is set, `lo0.frequency`, in hertz, or `lo0.power`, and to `*value` what to set it
     * to. The string is valid until the instructions are freed.
     */
    public static CompiledInstructionsGetGenericResult compiledInstructionsGetGeneric(RfqCompiledInstructions compiled, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(compiled)) {
            MemorySegment compiledNative = uses.getPointer(compiled);
            MemorySegment nameNative = arena.allocate(8L, 8L);
            MemorySegment valueNative = arena.allocate(8L, 8L);
            check(Native.rfq_compiled_instructions_get_generic(compiledNative, index, nameNative, valueNative));
            return new CompiledInstructionsGetGenericResult(Memory.readText(nameNative.get(ADDRESS, 0)), valueNative.get(JAVA_DOUBLE, 0));
        }
    }

    /**
     * Writes to `*count` how many settings there are of the local oscillators outside the clusters.
     */
    public static long compiledInstructionsGetGenericCount(RfqCompiledInstructions compiled) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(compiled)) {
            MemorySegment compiledNative = uses.getPointer(compiled);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.rfq_compiled_instructions_get_generic_count(compiledNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes to `*name` the name of the cluster at `index`, from 0, which
     * `rfq_compiled_instructions_get_cluster` takes. The string is valid until the instructions are
     * freed.
     */
    public static String compiledInstructionsGetName(RfqCompiledInstructions compiled, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(compiled)) {
            MemorySegment compiledNative = uses.getPointer(compiled);
            MemorySegment nameNative = arena.allocate(8L, 8L);
            check(Native.rfq_compiled_instructions_get_name(compiledNative, index, nameNative));
            return Memory.readText(nameNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*count` how many clusters were compiled for.
     */
    public static long compiledInstructionsGetNameCount(RfqCompiledInstructions compiled) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(compiled)) {
            MemorySegment compiledNative = uses.getPointer(compiled);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.rfq_compiled_instructions_get_name_count(compiledNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes compiled instructions to `*json`: an object from cluster name to that cluster's
     * instructions, and beside them, under `generic`, what to set the local oscillators outside the
     * clusters to, if any. Free it with `rfq_free_string`.
     */
    public static String compiledInstructionsToJson(RfqCompiledInstructions compiled) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(compiled)) {
            MemorySegment compiledNative = uses.getPointer(compiled);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_compiled_instructions_to_json(compiledNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Works out the `output` variables of an OpenQASM 3 program from what a run of it measured.
     *
     * `results` are `count` acquisition labels and what they measured, as `rfq_results_get` writes
     * them, of all the clusters that ran the program; `repetitions` is what it was compiled for,
     * and `options` is null or those it was compiled with. On success `*outputs` is a handle to
     * free with `rfq_outputs_free`; on failure it is null.
     */
    public static RfqOutputs computeOutputs(String qasm, RfqConversionOptions options, RfqAcquisitionResult[] results, long repetitions) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment resultsNative = Memory.allocate(arena, RfqAcquisitionResult.SIZE, RfqAcquisitionResult.ALIGNMENT, results.length);
            for (int i = 0; i < results.length; i++) {
                results[i].write(resultsNative, i * RfqAcquisitionResult.SIZE, arena);
            }
            long countNative = Memory.length("count", results.length);
            MemorySegment outputsNative = arena.allocate(8L, 8L);
            check(Native.rfq_compute_outputs(Memory.text(arena, qasm), optionsNative, resultsNative, countNative, Memory.toU32(repetitions), outputsNative));
            return new RfqOutputs(outputsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Gives an `input` of the program that is a `bool`, or an array of them.
     *
     * With no dimensions, `dimension_count` 0, the input is the one value of `values`. Else it is an
     * array of those dimensions, each at least 1, whose values are given one after the other, the
     * last dimension varying fastest, and `count` of them is the product of the dimensions. A name
     * that was given before is `RFQ_INVALID_INPUT`.
     */
    public static void conversionOptionsAddBools(RfqConversionOptions options, String name, boolean[] values, long[] dimensions) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment valuesNative = Memory.allocate(arena, 1L, 1L, values.length);
            for (int i = 0; i < values.length; i++) {
                valuesNative.set(JAVA_BOOLEAN, i * 1L, values[i]);
            }
            long countNative = Memory.length("count", values.length);
            MemorySegment dimensionsNative = Memory.allocate(arena, 8L, 8L, dimensions.length);
            for (int i = 0; i < dimensions.length; i++) {
                dimensionsNative.set(JAVA_LONG, i * 8L, dimensions[i]);
            }
            long dimensionCountNative = Memory.length("dimension_count", dimensions.length);
            check(Native.rfq_conversion_options_add_bools(optionsNative, Memory.text(arena, name), valuesNative, countNative, dimensionsNative, dimensionCountNative));
        }
    }

    /**
     * Gives an `input` of the program that is a number, a duration in seconds among them, or an
     * array of them, as `rfq_conversion_options_add_bools` does a `bool`. A value that is not finite
     * is `RFQ_INVALID_INPUT`.
     */
    public static void conversionOptionsAddFloats(RfqConversionOptions options, String name, double[] values, long[] dimensions) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment valuesNative = Memory.allocate(arena, 8L, 8L, values.length);
            for (int i = 0; i < values.length; i++) {
                valuesNative.set(JAVA_DOUBLE, i * 8L, values[i]);
            }
            long countNative = Memory.length("count", values.length);
            MemorySegment dimensionsNative = Memory.allocate(arena, 8L, 8L, dimensions.length);
            for (int i = 0; i < dimensions.length; i++) {
                dimensionsNative.set(JAVA_LONG, i * 8L, dimensions[i]);
            }
            long dimensionCountNative = Memory.length("dimension_count", dimensions.length);
            check(Native.rfq_conversion_options_add_floats(optionsNative, Memory.text(arena, name), valuesNative, countNative, dimensionsNative, dimensionCountNative));
        }
    }

    /**
     * Gives the text of a file the program includes, by the name it is included as. A name that was
     * given before is `RFQ_INVALID_INPUT`.
     */
    public static void conversionOptionsAddInclude(RfqConversionOptions options, String name, String text) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.rfq_conversion_options_add_include(optionsNative, Memory.text(arena, name), Memory.text(arena, text)));
        }
    }

    /**
     * Gives an `input` of the program that is a whole number, or an array of them, as
     * `rfq_conversion_options_add_bools` does a `bool`.
     */
    public static void conversionOptionsAddIntegers(RfqConversionOptions options, String name, long[] values, long[] dimensions) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment valuesNative = Memory.allocate(arena, 8L, 8L, values.length);
            for (int i = 0; i < values.length; i++) {
                valuesNative.set(JAVA_LONG, i * 8L, values[i]);
            }
            long countNative = Memory.length("count", values.length);
            MemorySegment dimensionsNative = Memory.allocate(arena, 8L, 8L, dimensions.length);
            for (int i = 0; i < dimensions.length; i++) {
                dimensionsNative.set(JAVA_LONG, i * 8L, dimensions[i]);
            }
            long dimensionCountNative = Memory.length("dimension_count", dimensions.length);
            check(Native.rfq_conversion_options_add_integers(optionsNative, Memory.text(arena, name), valuesNative, countNative, dimensionsNative, dimensionCountNative));
        }
    }

    /**
     * Makes conversion options with nothing in them, to be given what a program takes with the
     * functions below. On success `*options` is a handle to free with `rfq_conversion_options_free`;
     * on failure it is null.
     */
    public static RfqConversionOptions conversionOptionsNew() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment optionsNative = arena.allocate(8L, 8L);
            check(Native.rfq_conversion_options_new(optionsNative));
            return new RfqConversionOptions(optionsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Gives the device the program is for, which says how long its gates take: a `durationof` or a
     * `stretch` of them needs it, to be converted or to have its outputs worked out. `rfq_compile`
     * uses the device it compiles for, whatever is given here. The options keep a copy.
     */
    public static void conversionOptionsSetDevice(RfqConversionOptions options, RfqDeviceConfig device) {
        try (Memory.Uses uses = new Memory.Uses(options, device)) {
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment deviceNative = uses.getPointer(device);
            check(Native.rfq_conversion_options_set_device(optionsNative, deviceNative));
        }
    }

    /**
     * Says how a `for` over a range is converted whose passes differ only in what a loop of the
     * instrument can step: `strategy` is an `RfqLoopStrategy`. It is such a loop unless the
     * strategy is `RFQ_LOOP_STRATEGY_UNROLLED`, which writes every loop out, pass after pass.
     */
    public static void conversionOptionsSetLoopStrategy(RfqConversionOptions options, long strategy) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.rfq_conversion_options_set_loop_strategy(optionsNative, Memory.toU32(strategy)));
        }
    }

    /**
     * Sets the most operations the schedule may have; a program that needs more is
     * `RFQ_STATUS_UNSUPPORTED`.
     */
    public static void conversionOptionsSetMaxOperations(RfqConversionOptions options, long maxOperations) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.rfq_conversion_options_set_max_operations(optionsNative, maxOperations));
        }
    }

    /**
     * Says how long `1dt` is, in seconds. What is not above 0 is refused by what converts with the
     * options.
     */
    public static void conversionOptionsSetTimeStep(RfqConversionOptions options, double timeStep) {
        try (Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            check(Native.rfq_conversion_options_set_time_step(optionsNative, timeStep));
        }
    }

    /**
     * Converts an OpenQASM 3 program to a schedule of gates that is run once, which
     * `rfq_compile_to_device` takes.
     *
     * `options` is null, or the values of the program's inputs and the files it includes. On success
     * `*schedule` is a handle to free with `rfq_schedule_free`; on failure it is null.
     */
    public static RfqSchedule convertToSchedule(String qasm, RfqConversionOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment scheduleNative = arena.allocate(8L, 8L);
            check(Native.rfq_convert_to_schedule(Memory.text(arena, qasm), optionsNative, scheduleNative));
            return new RfqSchedule(scheduleNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads a device configuration from JSON or YAML text, as `rfq_hardware_config_read` reads a
     * hardware configuration. Free it with `rfq_device_config_free`.
     */
    public static RfqDeviceConfig deviceConfigRead(String text, RfqFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment configNative = arena.allocate(8L, 8L);
            check(Native.rfq_device_config_read(Memory.text(arena, text), format.value, configNative));
            return new RfqDeviceConfig(configNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a device configuration to `*json`. Free it with `rfq_free_string`.
     */
    public static String deviceConfigToJson(RfqDeviceConfig config) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_device_config_to_json(configNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads a hardware configuration from JSON or YAML text.
     *
     * On success `*config` is a handle to free with `rfq_hardware_config_free`; on failure it is
     * null. A configuration with an attribute it should not have, one of the wrong type or one out of
     * its range is `RFQ_INVALID_INPUT`.
     */
    public static RfqHardwareConfig hardwareConfigRead(String text, RfqFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment configNative = arena.allocate(8L, 8L);
            check(Native.rfq_hardware_config_read(Memory.text(arena, text), format.value, configNative));
            return new RfqHardwareConfig(configNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a hardware configuration to `*json`. Free it with `rfq_free_string`.
     */
    public static String hardwareConfigToJson(RfqHardwareConfig config) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
            MemorySegment configNative = uses.getPointer(config);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_hardware_config_to_json(configNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*values` the numbers, and to `*length` how many there are. The array is valid until
     * the numbers are freed, and null if there are none.
     */
    public static long[] numbersGet(RfqNumbers numbers) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(numbers)) {
            MemorySegment numbersNative = uses.getPointer(numbers);
            MemorySegment valuesNative = arena.allocate(8L, 8L);
            MemorySegment lengthNative = arena.allocate(8L, 8L);
            check(Native.rfq_numbers_get(numbersNative, valuesNative, lengthNative));
            long[] valuesNativeRead = new long[Memory.count(valuesNative.get(ADDRESS, 0), lengthNative.get(JAVA_LONG, 0))];
            MemorySegment valuesNativeReadView = Memory.view(valuesNative.get(ADDRESS, 0), valuesNativeRead.length * 8L);
            for (int i = 0; i < valuesNativeRead.length; i++) {
                valuesNativeRead[i] = valuesNativeReadView.get(JAVA_LONG, i * 8L);
            }
            return valuesNativeRead;
        }
    }

    /**
     * Makes an operation that does `body` only if the measurements with the `labels`, one at least,
     * came to 1 as `operator`, an `RfqTriggerOperator`, says: with one label, if its last
     * measurement came to 1. The body is copied.
     */
    public static RfqOperation operationConditional(RfqOperation body, String[] labels, long operator) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(body)) {
            MemorySegment bodyNative = uses.getPointer(body);
            MemorySegment labelsNative = Memory.allocate(arena, 8L, 8L, labels.length);
            for (int i = 0; i < labels.length; i++) {
                labelsNative.set(ADDRESS, i * 8L, Memory.text(arena, labels[i]));
            }
            long labelCountNative = Memory.length("label_count", labels.length);
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_conditional(bodyNative, labelsNative, labelCountNative, Memory.toU32(operator), operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a measurement of a qubit that, if it is found in 1, turns it to 0 with an `X`.
     * `acq_label` and `average_segment_repetitions` are as for `rfq_operation_measure`.
     */
    public static RfqOperation operationConditionalReset(String qubit, String acqLabel, Boolean averageSegmentRepetitions) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
            if (averageSegmentRepetitions != null) {
                averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
            }
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_conditional_reset(Memory.text(arena, qubit), Memory.text(arena, acqLabel), averageSegmentRepetitionsNative, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a Gaussian with its derivative on the other quadrature. `sigma` is an eighth of the
     * duration if it is null. The clock is not optional.
     */
    public static RfqOperation operationDragPulse(double amplitude, double beta, double duration, String port, String clock, Double sigma, double phase) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sigmaNative = MemorySegment.NULL;
            if (sigma != null) {
                sigmaNative = arena.allocate(8L, 8L);
                sigmaNative.set(JAVA_DOUBLE, 0, sigma);
            }
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_drag_pulse(amplitude, beta, duration, Memory.text(arena, port), Memory.text(arena, clock), sigmaNative, phase, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a gate that is no more than its qubits: `gate` is an `RfqGate`, and `qubits` are one for
     * a gate on one qubit, the control and the target for `RFQ_GATE_CZ` and `RFQ_GATE_CNOT`, and
     * one or more for `RFQ_GATE_H` and `RFQ_GATE_RESET`. `overrides` replace values of the device
     * configuration for this gate.
     *
     * On success `*operation` is a handle to free with `rfq_operation_free`; on failure it is null.
     * Each function that makes an operation does so, and fails with `RFQ_INVALID_INPUT` for a value
     * the operation cannot have.
     */
    public static RfqOperation operationGate(long gate, String[] qubits, RfqDeviceOverride[] overrides) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
            for (int i = 0; i < qubits.length; i++) {
                qubitsNative.set(ADDRESS, i * 8L, Memory.text(arena, qubits[i]));
            }
            long qubitCountNative = Memory.length("qubit_count", qubits.length);
            MemorySegment overridesNative = Memory.allocate(arena, RfqDeviceOverride.SIZE, RfqDeviceOverride.ALIGNMENT, overrides.length);
            for (int i = 0; i < overrides.length; i++) {
                overrides[i].write(overridesNative, i * RfqDeviceOverride.SIZE, arena);
            }
            long overrideCountNative = Memory.length("override_count", overrides.length);
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_gate(Memory.toU32(gate), qubitsNative, qubitCountNative, overridesNative, overrideCountNative, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a Gaussian. `sigma` is an eighth of the duration if it is null.
     */
    public static RfqOperation operationGaussPulse(double amplitude, double duration, String port, String clock, Double sigma, double phase) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment sigmaNative = MemorySegment.NULL;
            if (sigma != null) {
                sigmaNative = arena.allocate(8L, 8L);
                sigmaNative.set(JAVA_DOUBLE, 0, sigma);
            }
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_gauss_pulse(amplitude, duration, Memory.text(arena, port), Memory.text(arena, clock), sigmaNative, phase, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes nothing, for `duration` seconds.
     */
    public static RfqOperation operationIdlePulse(double duration) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_idle_pulse(duration, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes an integration of the input against weights: real ones for each path, spread evenly
     * over `duration`, or a square window if they are null. A null `duration` is a nanosecond per
     * weight. Its repetitions are averaged unless `average_segment_repetitions` points to false.
     */
    public static RfqOperation operationIqIntegration(String port, String clock, Double duration, String acqLabel, double[] weightsA, double[] weightsB, Boolean averageSegmentRepetitions) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment durationNative = MemorySegment.NULL;
            if (duration != null) {
                durationNative = arena.allocate(8L, 8L);
                durationNative.set(JAVA_DOUBLE, 0, duration);
            }
            MemorySegment weightsANative = Memory.allocate(arena, 8L, 8L, weightsA.length);
            for (int i = 0; i < weightsA.length; i++) {
                weightsANative.set(JAVA_DOUBLE, i * 8L, weightsA[i]);
            }
            MemorySegment weightsBNative = Memory.allocate(arena, 8L, 8L, weightsB.length);
            for (int i = 0; i < weightsB.length; i++) {
                weightsBNative.set(JAVA_DOUBLE, i * 8L, weightsB[i]);
            }
            long weightsCountNative = Memory.length("weights_count", weightsA.length, weightsB.length);
            MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
            if (averageSegmentRepetitions != null) {
                averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
            }
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_iq_integration(Memory.text(arena, port), Memory.text(arena, clock), durationNative, Memory.text(arena, acqLabel), weightsANative, weightsBNative, weightsCountNative, averageSegmentRepetitionsNative, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes an operation that does `body` `repetitions` times, one after the other, as `strategy`,
     * an `RfqLoopStrategy`, says. The body is copied.
     */
    public static RfqOperation operationLoop(RfqOperation body, long repetitions, long strategy) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(body)) {
            MemorySegment bodyNative = uses.getPointer(body);
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_loop(bodyNative, Memory.toU32(repetitions), Memory.toU32(strategy), operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a digital output high for a while.
     */
    public static RfqOperation operationMarkerPulse(double duration, String port, String clock, double fineStartDelay, double fineEndDelay) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_marker_pulse(duration, Memory.text(arena, port), Memory.text(arena, clock), fineStartDelay, fineEndDelay, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a measurement of qubits. The result is returned under `acq_label`, the device's if it is
     * null, by the protocol `acq_protocol`, such as `ThresholdedAcquisition`, `SSBIntegrationComplex`
     * if it is null. Its repetitions are averaged unless `average_segment_repetitions` points to
     * false. `feedback_trigger_label` is the name its result is sent under to a conditional
     * operation, or null.
     */
    public static RfqOperation operationMeasure(String[] qubits, String acqLabel, String acqProtocol, Boolean averageSegmentRepetitions, String feedbackTriggerLabel, RfqDeviceOverride[] overrides) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
            for (int i = 0; i < qubits.length; i++) {
                qubitsNative.set(ADDRESS, i * 8L, Memory.text(arena, qubits[i]));
            }
            long qubitCountNative = Memory.length("qubit_count", qubits.length);
            MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
            if (averageSegmentRepetitions != null) {
                averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
            }
            MemorySegment overridesNative = Memory.allocate(arena, RfqDeviceOverride.SIZE, RfqDeviceOverride.ALIGNMENT, overrides.length);
            for (int i = 0; i < overrides.length; i++) {
                overrides[i].write(overridesNative, i * RfqDeviceOverride.SIZE, arena);
            }
            long overrideCountNative = Memory.length("override_count", overrides.length);
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_measure(qubitsNative, qubitCountNative, Memory.text(arena, acqLabel), Memory.text(arena, acqProtocol), averageSegmentRepetitionsNative, Memory.text(arena, feedbackTriggerLabel), overridesNative, overrideCountNative, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a pulse of `count` samples, each at its time in `t_samples` from the start of the
     * pulse, interpolated onto the instrument's time grid as `interpolation`, an
     * `RfqInterpolation`, says. `amplitude` scales them; null is 1.
     */
    public static RfqOperation operationNumericalPulse(RfqComplex[] samples, double[] tSamples, String port, String clock, RfqComplex amplitude, long interpolation, double phase) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment samplesNative = Memory.allocate(arena, RfqComplex.SIZE, RfqComplex.ALIGNMENT, samples.length);
            for (int i = 0; i < samples.length; i++) {
                samples[i].write(samplesNative, i * RfqComplex.SIZE, arena);
            }
            MemorySegment tSamplesNative = Memory.allocate(arena, 8L, 8L, tSamples.length);
            for (int i = 0; i < tSamples.length; i++) {
                tSamplesNative.set(JAVA_DOUBLE, i * 8L, tSamples[i]);
            }
            long countNative = Memory.length("count", samples.length, tSamples.length);
            MemorySegment amplitudeNative = MemorySegment.NULL;
            if (amplitude != null) {
                amplitudeNative = arena.allocate(RfqComplex.SIZE, RfqComplex.ALIGNMENT);
                amplitude.write(amplitudeNative, 0, arena);
            }
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_numerical_pulse(samplesNative, tSamplesNative, countNative, Memory.text(arena, port), Memory.text(arena, clock), amplitudeNative, Memory.toU32(interpolation), phase, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a line from zero to the amplitude.
     */
    public static RfqOperation operationRampPulse(double amplitude, double duration, String port, String clock, double phase) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_ramp_pulse(amplitude, duration, Memory.text(arena, port), Memory.text(arena, clock), phase, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a reading of the phase a clock has by then, under a name.
     */
    public static RfqOperation operationReadClockPhase(String clock, String reading) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_read_clock_phase(Memory.text(arena, clock), Memory.text(arena, reading), operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a reset of the phase of a clock to 0.
     */
    public static RfqOperation operationResetClockPhase(String clock) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_reset_clock_phase(Memory.text(arena, clock), operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a rotation by `theta` about the axis in the equator at the angle `phi` from x.
     */
    public static RfqOperation operationRxy(double theta, double phi, String qubit, RfqDeviceOverride[] overrides) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment overridesNative = Memory.allocate(arena, RfqDeviceOverride.SIZE, RfqDeviceOverride.ALIGNMENT, overrides.length);
            for (int i = 0; i < overrides.length; i++) {
                overrides[i].write(overridesNative, i * RfqDeviceOverride.SIZE, arena);
            }
            long overrideCountNative = Memory.length("override_count", overrides.length);
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_rxy(theta, phi, Memory.text(arena, qubit), overridesNative, overrideCountNative, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a rotation by `theta` about z.
     */
    public static RfqOperation operationRz(double theta, String qubit, RfqDeviceOverride[] overrides) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment overridesNative = Memory.allocate(arena, RfqDeviceOverride.SIZE, RfqDeviceOverride.ALIGNMENT, overrides.length);
            for (int i = 0; i < overrides.length; i++) {
                overrides[i].write(overridesNative, i * RfqDeviceOverride.SIZE, arena);
            }
            long overrideCountNative = Memory.length("override_count", overrides.length);
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_rz(theta, Memory.text(arena, qubit), overridesNative, overrideCountNative, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a schedule an operation of another, done as one. It is copied.
     */
    public static RfqOperation operationSchedule(RfqSchedule schedule) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(schedule)) {
            MemorySegment scheduleNative = uses.getPointer(schedule);
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_schedule(scheduleNative, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a setting of the frequency of a clock; a null `frequency` returns it to its own.
     */
    public static RfqOperation operationSetClockFrequency(String clock, Double frequency) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment frequencyNative = MemorySegment.NULL;
            if (frequency != null) {
                frequencyNative = arena.allocate(8L, 8L);
                frequencyNative.set(JAVA_DOUBLE, 0, frequency);
            }
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_set_clock_frequency(Memory.text(arena, clock), frequencyNative, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a setting of the phase of a clock, whatever it was shifted by before.
     */
    public static RfqOperation operationSetClockPhase(double phase, String clock) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_set_clock_phase(phase, Memory.text(arena, clock), operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a setting of the phase of a clock to `phase` degrees and each of the `count`
     * readings times its factor.
     */
    public static RfqOperation operationSetClockPhaseByReadings(double phase, String clock, String[] names, double[] factors) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment namesNative = Memory.allocate(arena, 8L, 8L, names.length);
            for (int i = 0; i < names.length; i++) {
                namesNative.set(ADDRESS, i * 8L, Memory.text(arena, names[i]));
            }
            MemorySegment factorsNative = Memory.allocate(arena, 8L, 8L, factors.length);
            for (int i = 0; i < factors.length; i++) {
                factorsNative.set(JAVA_DOUBLE, i * 8L, factors[i]);
            }
            long countNative = Memory.length("count", names.length, factors.length);
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_set_clock_phase_by_readings(phase, Memory.text(arena, clock), namesNative, factorsNative, countNative, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a shift of the phase of a clock.
     */
    public static RfqOperation operationShiftClockPhase(double phaseShift, String clock) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_shift_clock_phase(phaseShift, Memory.text(arena, clock), operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a shift of the phase of a clock by `phase_shift` degrees and by each of the `count`
     * readings times its factor.
     */
    public static RfqOperation operationShiftClockPhaseByReadings(double phaseShift, String clock, String[] names, double[] factors) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment namesNative = Memory.allocate(arena, 8L, 8L, names.length);
            for (int i = 0; i < names.length; i++) {
                namesNative.set(ADDRESS, i * 8L, Memory.text(arena, names[i]));
            }
            MemorySegment factorsNative = Memory.allocate(arena, 8L, 8L, factors.length);
            for (int i = 0; i < factors.length; i++) {
                factorsNative.set(JAVA_DOUBLE, i * 8L, factors[i]);
            }
            long countNative = Memory.length("count", names.length, factors.length);
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_shift_clock_phase_by_readings(phaseShift, Memory.text(arena, clock), namesNative, factorsNative, countNative, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a square with Hann-shaped edges.
     */
    public static RfqOperation operationSoftSquarePulse(double amplitude, double duration, String port, String clock, double phase) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_soft_square_pulse(amplitude, duration, Memory.text(arena, port), Memory.text(arena, clock), phase, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a pulse of a constant amplitude. A null `clock` is `cl0.baseband`, as for each pulse
     * that has a default clock.
     */
    public static RfqOperation operationSquarePulse(RfqComplex amplitude, double duration, String port, String clock, double phase) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment amplitudeNative = arena.allocate(RfqComplex.SIZE, RfqComplex.ALIGNMENT);
            amplitude.write(amplitudeNative, 0, arena);
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_square_pulse(amplitudeNative, duration, Memory.text(arena, port), Memory.text(arena, clock), phase, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a pulse of which a parameter steps each pass of the loop it is in: what `operation`
     * is given in the first pass, and `step` more in each pass after it. The parameter is the
     * amplitude of a pulse, the frequency of a `SetClockFrequency` in Hz, the shift of a
     * `ShiftClockPhase` in degrees, or the duration of an `IdlePulse` in seconds. `operation` is
     * copied.
     */
    public static RfqOperation operationStepped(RfqOperation operation, double step) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(operation)) {
            MemorySegment operationNative = uses.getPointer(operation);
            MemorySegment steppedNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_stepped(operationNative, step, steppedNative));
            return new RfqOperation(steppedNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a wait of `duration` seconds and of each of the `count` stretches times its factor,
     * which compiling for a device solves.
     */
    public static RfqOperation operationStretchDelay(double duration, String[] names, double[] factors) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment namesNative = Memory.allocate(arena, 8L, 8L, names.length);
            for (int i = 0; i < names.length; i++) {
                namesNative.set(ADDRESS, i * 8L, Memory.text(arena, names[i]));
            }
            MemorySegment factorsNative = Memory.allocate(arena, 8L, 8L, factors.length);
            for (int i = 0; i < factors.length; i++) {
                factorsNative.set(JAVA_DOUBLE, i * 8L, factors[i]);
            }
            long countNative = Memory.length("count", names.length, factors.length);
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_stretch_delay(duration, namesNative, factorsNative, countNative, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a point where lines meet, which the lines with a stretch end at.
     */
    public static RfqOperation operationSynchronize() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_synchronize(operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes an integration of the input whose result, rotated by `acq_rotation` degrees, is
     * compared with `acq_threshold`. `feedback_trigger_label` is the name the result is sent under
     * to a conditional operation, or null.
     */
    public static RfqOperation operationThresholdedIqIntegration(String port, String clock, double duration, String acqLabel, double acqRotation, double acqThreshold, Boolean averageSegmentRepetitions, String feedbackTriggerLabel) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
            if (averageSegmentRepetitions != null) {
                averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
            }
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_thresholded_iq_integration(Memory.text(arena, port), Memory.text(arena, clock), duration, Memory.text(arena, acqLabel), acqRotation, acqThreshold, averageSegmentRepetitionsNative, Memory.text(arena, feedbackTriggerLabel), operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a count of the triggers on an input compared with `threshold`: 1 for the counts
     * `feedback_trigger_condition`, an `RfqTriggerCondition`, names.
     */
    public static RfqOperation operationThresholdedTriggerCount(String port, String clock, double duration, long threshold, long feedbackTriggerCondition, String acqLabel, Boolean averageSegmentRepetitions, String feedbackTriggerLabel) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
            if (averageSegmentRepetitions != null) {
                averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
            }
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_thresholded_trigger_count(Memory.text(arena, port), Memory.text(arena, clock), duration, Memory.toU32(threshold), Memory.toU32(feedbackTriggerCondition), Memory.text(arena, acqLabel), averageSegmentRepetitionsNative, Memory.text(arena, feedbackTriggerLabel), operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes the mark of the instant that time tags with `RFQ_TIME_REF_TIMESTAMP` are counted from.
     */
    public static RfqOperation operationTimestamp(String port, String clock) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_timestamp(Memory.text(arena, port), Memory.text(arena, clock), operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a record of the time of one trigger on an input: the one `time_source`, an
     * `RfqTimeSource`, names, counted from what `time_ref`, an `RfqTimeRef`, names. A null clock is
     * `digital`, as for each operation on a digital port. `time_ref_port` is the port whose first
     * trigger the time is counted from with `RFQ_TIME_REF_PORT`, and null otherwise.
     */
    public static RfqOperation operationTimetag(double duration, String port, String clock, String acqLabel, Boolean averageSegmentRepetitions, long timeSource, long timeRef, String timeRefPort, double fineStartDelay, double fineEndDelay) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
            if (averageSegmentRepetitions != null) {
                averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
            }
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_timetag(duration, Memory.text(arena, port), Memory.text(arena, clock), Memory.text(arena, acqLabel), averageSegmentRepetitionsNative, Memory.toU32(timeSource), Memory.toU32(timeRef), Memory.text(arena, timeRefPort), fineStartDelay, fineEndDelay, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a record of the times of all the triggers on an input, as `rfq_operation_timetag`
     * counts them.
     */
    public static RfqOperation operationTimetagTrace(double duration, String port, String clock, String acqLabel, long timeRef, String timeRefPort, double fineStartDelay, double fineEndDelay) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_timetag_trace(duration, Memory.text(arena, port), Memory.text(arena, clock), Memory.text(arena, acqLabel), Memory.toU32(timeRef), Memory.text(arena, timeRefPort), fineStartDelay, fineEndDelay, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a recording of the raw input.
     */
    public static RfqOperation operationTrace(double duration, String port, String clock, String acqLabel) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_trace(duration, Memory.text(arena, port), Memory.text(arena, clock), Memory.text(arena, acqLabel), operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a count of the triggers on an input. The window opens `fine_start_delay` seconds after
     * the operation starts and closes `fine_end_delay` seconds after it ends, finer than a
     * nanosecond.
     */
    public static RfqOperation operationTriggerCount(String port, String clock, double duration, String acqLabel, Boolean averageSegmentRepetitions, double fineStartDelay, double fineEndDelay) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
            if (averageSegmentRepetitions != null) {
                averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
            }
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_trigger_count(Memory.text(arena, port), Memory.text(arena, clock), duration, Memory.text(arena, acqLabel), averageSegmentRepetitionsNative, fineStartDelay, fineEndDelay, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a count of the triggers on an input that keeps how many repetitions had each count.
     */
    public static RfqOperation operationTriggerCountDistribution(String port, String clock, double duration, String acqLabel, double fineStartDelay, double fineEndDelay) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_trigger_count_distribution(Memory.text(arena, port), Memory.text(arena, clock), duration, Memory.text(arena, acqLabel), fineStartDelay, fineEndDelay, operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a constant output level, which holds until it is set again.
     */
    public static RfqOperation operationVoltageOffset(double offsetPathI, double offsetPathQ, String port, String clock) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment operationNative = arena.allocate(8L, 8L);
            check(Native.rfq_operation_voltage_offset(offsetPathI, offsetPathQ, Memory.text(arena, port), Memory.text(arena, clock), operationNative));
            return new RfqOperation(operationNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*output` the output at `index`, from 0; they are in the order of their names as
     * strings. Its pointers are valid until the outputs are freed.
     */
    public static RfqOutput outputsGet(RfqOutputs outputs, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(outputs)) {
            MemorySegment outputsNative = uses.getPointer(outputs);
            MemorySegment outputNative = arena.allocate(RfqOutput.SIZE, RfqOutput.ALIGNMENT);
            check(Native.rfq_outputs_get(outputsNative, index, outputNative));
            return RfqOutput.read(outputNative, 0);
        }
    }

    /**
     * Writes to `*count` how many outputs there are.
     */
    public static long outputsGetCount(RfqOutputs outputs) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(outputs)) {
            MemorySegment outputsNative = uses.getPointer(outputs);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.rfq_outputs_get_count(outputsNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Reads what a program, and the files it includes, declare, without converting it.
     *
     * `options` is null, or gives the files the program includes. `*json` becomes an object of
     * `qubit_registers` and `bit_registers` (each `name`, `size`, `is_global`),
     * `highest_hardware_qubit` (a number or null), `calibrations` (`name`, `qubits`,
     * `argument_count`, `has_result`), `externs` (`name`, `argument_count`) and `frames` (names).
     * Free it with
     * `rfq_free_string`.
     */
    public static String qasmInspect(String qasm, RfqConversionOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
            MemorySegment optionsNative = uses.getPointer(options);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_qasm_inspect(Memory.text(arena, qasm), optionsNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Parses an OpenQASM 3 program.
     *
     * `*json` becomes the syntax tree, in the shape of the Python package `openqasm3`: each node
     * an object with its type under `node`. Free it with `rfq_free_string`.
     */
    public static String qasmParse(String qasm) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_qasm_parse(Memory.text(arena, qasm), jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Arms the sequencers of prepared instructions, to be started by
     * `rfq_qblox_start_all_sequencers`. Anything still running on the cluster is stopped first,
     * and what the sequencers acquired before is cleared. Clusters joined by SYNQ play together
     * when each is armed before any is started.
     */
    public static void qbloxArm(RfqQbloxCluster cluster, RfqClusterInstructions instructions) {
        try (Memory.Uses uses = new Memory.Uses(cluster, instructions)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment instructionsNative = uses.getPointer(instructions);
            check(Native.rfq_qblox_arm(clusterNative, instructionsNative));
        }
    }

    /**
     * Readies a sequencer to start. What it acquired before is kept until `delete_acquisition_data`.
     */
    public static void qbloxArmSequencer(RfqQbloxCluster cluster, long slot, long sequencer) {
        try (Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_arm_sequencer(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer)));
        }
    }

    /**
     * Empties the cluster's error queue. Fails with `RFQ_INSTRUMENT_ERROR` if it held anything.
     */
    public static void qbloxCheckErrorQueue(RfqQbloxCluster cluster) {
        try (Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_check_error_queue(clusterNative));
        }
    }

    /**
     * Compiles a timed schedule for the Qblox clusters of a hardware configuration.
     *
     * On success `*compiled` is a handle to free with `rfq_compiled_instructions_free`; on failure it
     * is null. `rfq_compiled_instructions_get_cluster` gives the instructions of each cluster.
     */
    public static RfqCompiledInstructions qbloxCompile(RfqTimedSchedule schedule, RfqHardwareConfig hardware) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(schedule, hardware)) {
            MemorySegment scheduleNative = uses.getPointer(schedule);
            MemorySegment hardwareNative = uses.getPointer(hardware);
            MemorySegment compiledNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_compile(scheduleNative, hardwareNative, compiledNative));
            return new RfqCompiledInstructions(compiledNative.get(ADDRESS, 0));
        }
    }

    /**
     * Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to 5025).
     *
     * `timeout_ms` bounds the connection attempt and every later exchange with the cluster.
     * On success `*cluster` is a handle to close with `rfq_qblox_close`; on failure it is null.
     */
    public static RfqQbloxCluster qbloxConnect(String address, long timeoutMs) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment clusterNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_connect(Memory.text(arena, address), Memory.toU32(timeoutMs), clusterNative));
            return new RfqQbloxCluster(clusterNative.get(ADDRESS, 0));
        }
    }

    /**
     * Clears what a sequencer acquired, keeping its acquisitions.
     */
    public static void qbloxDeleteAcquisitionData(RfqQbloxCluster cluster, long slot, long sequencer) {
        try (Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_delete_acquisition_data(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer)));
        }
    }

    /**
     * Writes to `*channels` the inputs a sequencer's acquisition paths are connected to, as
     * `rfq_qblox_get_channel_map` does for outputs. Readout modules only.
     */
    public static RfqChannels qbloxGetAcquisitionChannelMap(RfqQbloxCluster cluster, long slot, long sequencer) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment channelsNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_get_acquisition_channel_map(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), channelsNative));
            return new RfqChannels(channelsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*acquisitions` a handle of everything a sequencer acquired, by acquisition name,
     * which `rfq_acquisitions_get_count` and `rfq_acquisitions_get` read as arrays. Free it with
     * `rfq_acquisitions_free`; on failure it is null.
     */
    public static RfqAcquisitions qbloxGetAcquisitions(RfqQbloxCluster cluster, long slot, long sequencer) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment acquisitionsNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_get_acquisitions(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), acquisitionsNative));
            return new RfqAcquisitions(acquisitionsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*channels` a handle of the outputs a sequencer's paths are connected to, which
     * `rfq_channels_get` reads. Free it with `rfq_channels_free`; on failure it is null.
     */
    public static RfqChannels qbloxGetChannelMap(RfqQbloxCluster cluster, long slot, long sequencer) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment channelsNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_get_channel_map(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), channelsNative));
            return new RfqChannels(channelsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*identity` what the cluster said it is when it was connected to. Its strings are
     * valid until the cluster is closed.
     */
    public static RfqIdentity qbloxGetIdentity(RfqQbloxCluster cluster) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment identityNative = arena.allocate(RfqIdentity.SIZE, RfqIdentity.ALIGNMENT);
            check(Native.rfq_qblox_get_identity(clusterNative, identityNative));
            return RfqIdentity.read(identityNative, 0);
        }
    }

    /**
     * Writes to `*json` the configuration of a channel of a QTM. Free it with `rfq_free_string`.
     * Fails with `RFQ_INVALID_INPUT` on a module that is not a QTM.
     */
    public static String qbloxGetIoChannelConfig(RfqQbloxCluster cluster, long slot, long channel) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_get_io_channel_config(clusterNative, Memory.toU32(slot), Memory.toU32(channel), jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*json` what the scope of a channel of a QTM recorded since it was last read: a
     * JSON list of its level each nanosecond, or of `[kind, time]` for each event, as the
     * channel's `scope_mode` says. Free it with `rfq_free_string`.
     */
    public static String qbloxGetIoChannelScopeData(RfqQbloxCluster cluster, long slot, long channel) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_get_io_channel_scope_data(clusterNative, Memory.toU32(slot), Memory.toU32(channel), jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*module` the module at `index`, from 0, in the order of the slots. Its strings are
     * valid until the cluster is closed.
     */
    public static RfqModule qbloxGetModule(RfqQbloxCluster cluster, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment moduleNative = arena.allocate(RfqModule.SIZE, RfqModule.ALIGNMENT);
            check(Native.rfq_qblox_get_module(clusterNative, index, moduleNative));
            return RfqModule.read(moduleNative, 0);
        }
    }

    /**
     * Writes to `*count` how many modules were in the cluster when it was connected to.
     */
    public static long qbloxGetModuleCount(RfqQbloxCluster cluster) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_get_module_count(clusterNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Writes a setting of a module to `*value`. The parameters are those of
     * `rfq_qblox_set_module_parameter`.
     */
    public static double qbloxGetModuleParameter(RfqQbloxCluster cluster, long slot, long parameter, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment valueNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_get_module_parameter(clusterNative, Memory.toU32(slot), Memory.toU32(parameter), Memory.toU32(index), valueNative));
            return valueNative.get(JAVA_DOUBLE, 0);
        }
    }

    /**
     * Writes to `*results` a handle of what a run of the instructions measured, by acquisition
     * label, which `rfq_results_get_count` and `rfq_results_get` read as arrays. Call it after
     * `rfq_qblox_wait_done`. Free it with `rfq_results_free`; on failure it is null.
     */
    public static RfqResults qbloxGetResults(RfqQbloxCluster cluster, RfqClusterInstructions instructions) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster, instructions)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment instructionsNative = uses.getPointer(instructions);
            MemorySegment resultsNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_get_results(clusterNative, instructionsNative, resultsNative));
            return new RfqResults(resultsNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*json` the configuration of a readout module's scope, which records raw input.
     * Free it with `rfq_free_string`. Fails with `RFQ_INVALID_INPUT` on a module that does not
     * acquire.
     */
    public static String qbloxGetScopeConfig(RfqQbloxCluster cluster, long slot) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_get_scope_config(clusterNative, Memory.toU32(slot), jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes the whole configuration of a sequencer to `*json`, as the cluster keeps it. Free it
     * with `rfq_free_string`.
     */
    public static String qbloxGetSequencerConfig(RfqQbloxCluster cluster, long slot, long sequencer) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_get_sequencer_config(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*report` a handle of a sequencer's status, state and flags, which
     * `rfq_sequencer_report_get` reads. Free it with `rfq_sequencer_report_free`; on failure it is
     * null.
     */
    public static RfqSequencerReport qbloxGetSequencerStatus(RfqQbloxCluster cluster, long slot, long sequencer) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment reportNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_get_sequencer_status(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), reportNative));
            return new RfqSequencerReport(reportNative.get(ADDRESS, 0));
        }
    }

    /**
     * Joins the bits of a register into one number for each repetition: bit `k` of the number is
     * what `register[k]` was measured as.
     *
     * `results` are `count` acquisition labels and what they measured, as `rfq_results_get` writes
     * them; arrays a kind of values does not use may be null. `register` is the name of a register of
     * bits, or of one bit. On success `*numbers` is a handle, which `rfq_numbers_get` reads, to free
     * with `rfq_numbers_free`; on failure it is null. A result whose enums are none of theirs, whose
     * kind of values its protocol and bin mode do not have, or whose label is given twice is
     * `RFQ_INVALID_INPUT`, as is what is not a bit of the register.
     */
    public static RfqNumbers qbloxJoinBits(RfqAcquisitionResult[] results, String register) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment resultsNative = Memory.allocate(arena, RfqAcquisitionResult.SIZE, RfqAcquisitionResult.ALIGNMENT, results.length);
            for (int i = 0; i < results.length; i++) {
                results[i].write(resultsNative, i * RfqAcquisitionResult.SIZE, arena);
            }
            long countNative = Memory.length("count", results.length);
            MemorySegment numbersNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_join_bits(resultsNative, countNative, Memory.text(arena, register), numbersNative));
            return new RfqNumbers(numbersNative.get(ADDRESS, 0));
        }
    }

    /**
     * Sets the cluster up to run one cluster's instructions: its settings, and each sequencer's
     * program, waveforms, weights and acquisitions.
     */
    public static void qbloxPrepare(RfqQbloxCluster cluster, RfqClusterInstructions instructions) {
        try (Memory.Uses uses = new Memory.Uses(cluster, instructions)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment instructionsNative = uses.getPointer(instructions);
            check(Native.rfq_qblox_prepare(clusterNative, instructionsNative));
        }
    }

    /**
     * Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
     */
    public static void qbloxSetAcquisitionChannelMap(RfqQbloxCluster cluster, long slot, long sequencer, RfqChannelMap map) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment mapNative = MemorySegment.NULL;
            if (map != null) {
                mapNative = arena.allocate(RfqChannelMap.SIZE, RfqChannelMap.ALIGNMENT);
                map.write(mapNative, 0, arena);
            }
            check(Native.rfq_qblox_set_acquisition_channel_map(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), mapNative));
        }
    }

    /**
     * Connects a sequencer's paths to the module's outputs; a map of two empty lists disconnects it.
     */
    public static void qbloxSetChannelMap(RfqQbloxCluster cluster, long slot, long sequencer, RfqChannelMap map) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment mapNative = MemorySegment.NULL;
            if (map != null) {
                mapNative = arena.allocate(RfqChannelMap.SIZE, RfqChannelMap.ALIGNMENT);
                map.write(mapNative, 0, arena);
            }
            check(Native.rfq_qblox_set_channel_map(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), mapNative));
        }
    }

    /**
     * Sets a setting of a module that is one number. `parameter` is an `RfqModuleParameter`, and
     * `index` says which output, input or oscillator of the module.
     */
    public static void qbloxSetModuleParameter(RfqQbloxCluster cluster, long slot, long parameter, long index, double value) {
        try (Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_set_module_parameter(clusterNative, Memory.toU32(slot), Memory.toU32(parameter), Memory.toU32(index), value));
        }
    }

    /**
     * Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
     */
    public static void qbloxSetReferenceSource(RfqQbloxCluster cluster, boolean isInternal) {
        try (Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_set_reference_source(clusterNative, isInternal));
        }
    }

    /**
     * Starts the sequencers of prepared instructions together: `rfq_qblox_arm`, then
     * `rfq_qblox_start_all_sequencers`.
     */
    public static void qbloxStart(RfqQbloxCluster cluster, RfqClusterInstructions instructions) {
        try (Memory.Uses uses = new Memory.Uses(cluster, instructions)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment instructionsNative = uses.getPointer(instructions);
            check(Native.rfq_qblox_start(clusterNative, instructionsNative));
        }
    }

    /**
     * Starts every armed sequencer of every module together.
     */
    public static void qbloxStartAllSequencers(RfqQbloxCluster cluster) {
        try (Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_start_all_sequencers(clusterNative));
        }
    }

    /**
     * Starts an armed sequencer.
     */
    public static void qbloxStartSequencer(RfqQbloxCluster cluster, long slot, long sequencer) {
        try (Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_start_sequencer(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer)));
        }
    }

    /**
     * Stops every sequencer of every module, armed ones included.
     */
    public static void qbloxStopAllSequencers(RfqQbloxCluster cluster) {
        try (Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_stop_all_sequencers(clusterNative));
        }
    }

    /**
     * Stops a sequencer.
     */
    public static void qbloxStopSequencer(RfqQbloxCluster cluster, long slot, long sequencer) {
        try (Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_stop_sequencer(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer)));
        }
    }

    /**
     * Moves the trace the module's scope recorded into the acquisition `name` of a sequencer, where
     * `rfq_qblox_get_acquisitions` finds it.
     */
    public static void qbloxStoreScopeAcquisition(RfqQbloxCluster cluster, long slot, long sequencer, String name) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_store_scope_acquisition(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), Memory.text(arena, name)));
        }
    }

    /**
     * Sets some values of the configuration of a channel of a QTM and leaves the rest as it is.
     * `changes_json` is a JSON object from the name of a value, such as `out_mode`, to what to
     * set it to. Fails with `RFQ_INVALID_INPUT` if the configuration has no such value.
     */
    public static void qbloxUpdateIoChannelConfig(RfqQbloxCluster cluster, long slot, long channel, String changesJson) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_update_io_channel_config(clusterNative, Memory.toU32(slot), Memory.toU32(channel), Memory.text(arena, changesJson)));
        }
    }

    /**
     * Sets some values of a scope's configuration, as `rfq_qblox_update_sequencer_config` does
     * for a sequencer.
     */
    public static void qbloxUpdateScopeConfig(RfqQbloxCluster cluster, long slot, String changesJson) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_update_scope_config(clusterNative, Memory.toU32(slot), Memory.text(arena, changesJson)));
        }
    }

    /**
     * Sets some values of a sequencer's configuration and leaves the rest as it is.
     *
     * `changes_json` is an object: each key is a JSON pointer into the configuration, such as
     * `/awg/0/nco/freq_hz`, and its value is what to put there. Fails with `RFQ_INVALID_INPUT` if
     * the configuration has no such value.
     */
    public static void qbloxUpdateSequencerConfig(RfqQbloxCluster cluster, long slot, long sequencer, String changesJson) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            check(Native.rfq_qblox_update_sequencer_config(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), Memory.text(arena, changesJson)));
        }
    }

    /**
     * Replaces the sequence of a sequencer.
     */
    public static void qbloxUploadSequence(RfqQbloxCluster cluster, long slot, long sequencer, RfqSequence sequence) {
        try (Memory.Uses uses = new Memory.Uses(cluster, sequence)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment sequenceNative = uses.getPointer(sequence);
            check(Native.rfq_qblox_upload_sequence(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), sequenceNative));
        }
    }

    /**
     * Waits until every sequencer of the instructions has stopped. Fails with `RFQ_TIMEOUT`
     * if one is still running after `timeout_ms`, and with `RFQ_INSTRUMENT_ERROR` if one stopped
     * on an error.
     */
    public static void qbloxWaitDone(RfqQbloxCluster cluster, RfqClusterInstructions instructions, long timeoutMs) {
        try (Memory.Uses uses = new Memory.Uses(cluster, instructions)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment instructionsNative = uses.getPointer(instructions);
            check(Native.rfq_qblox_wait_done(clusterNative, instructionsNative, Memory.toU32(timeoutMs)));
        }
    }

    /**
     * Waits until a sequencer is no longer running, then writes its status to `*report` as
     * `rfq_qblox_get_sequencer_status` does. Fails with `RFQ_TIMEOUT` if it is still running after
     * `timeout_ms`.
     */
    public static RfqSequencerReport qbloxWaitForSequencer(RfqQbloxCluster cluster, long slot, long sequencer, long timeoutMs) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
            MemorySegment clusterNative = uses.getPointer(cluster);
            MemorySegment reportNative = arena.allocate(8L, 8L);
            check(Native.rfq_qblox_wait_for_sequencer(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), Memory.toU32(timeoutMs), reportNative));
            return new RfqSequencerReport(reportNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*is_ramping` whether a call that ramps is under way on the rack: a set of a DAC
     * that has a ramp, or `rfq_spi_rack_set_dacs_zero`.
     */
    public static boolean rampControlIsRamping(RfqRampControl control) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(control)) {
            MemorySegment controlNative = uses.getPointer(control);
            MemorySegment isRampingNative = arena.allocate(1L, 1L);
            check(Native.rfq_ramp_control_is_ramping(controlNative, isRampingNative));
            return isRampingNative.get(JAVA_BOOLEAN, 0);
        }
    }

    /**
     * Stops the ramp that is under way on the rack, if one is: its DAC stays at the step it is
     * on, and the call that ramps returns `RFQ_STOPPED`. `rfq_spi_rack_set_dacs_zero` is stopped
     * as a whole. Does nothing if no ramp is under way.
     */
    public static void rampControlStop(RfqRampControl control) {
        try (Memory.Uses uses = new Memory.Uses(control)) {
            MemorySegment controlNative = uses.getPointer(control);
            check(Native.rfq_ramp_control_stop(controlNative));
        }
    }

    /**
     * Writes to `*result` what the acquisition label at `index`, from 0, measured; the labels are
     * in their order as strings. Its pointers are valid until the results are freed.
     */
    public static RfqAcquisitionResult resultsGet(RfqResults results, long index) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(results)) {
            MemorySegment resultsNative = uses.getPointer(results);
            MemorySegment resultNative = arena.allocate(RfqAcquisitionResult.SIZE, RfqAcquisitionResult.ALIGNMENT);
            check(Native.rfq_results_get(resultsNative, index, resultNative));
            return RfqAcquisitionResult.read(resultNative, 0);
        }
    }

    /**
     * Writes to `*count` how many acquisition labels the results hold.
     */
    public static long resultsGetCount(RfqResults results) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(results)) {
            MemorySegment resultsNative = uses.getPointer(results);
            MemorySegment countNative = arena.allocate(8L, 8L);
            check(Native.rfq_results_get_count(resultsNative, countNative));
            return countNative.get(JAVA_LONG, 0);
        }
    }

    /**
     * Adds an operation where `placement` says, or, if it is null, where the one before it ends.
     * `constraints` are more places it may go. The operation is copied. The placement is checked
     * here: a label another operation has is `RFQ_INVALID_INPUT`. That each label it is placed
     * against is one an operation has is checked when the schedule is built.
     */
    public static void scheduleBuilderAdd(RfqScheduleBuilder builder, RfqOperation operation, RfqPlacement placement, RfqTimingConstraint[] constraints) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(builder, operation)) {
            MemorySegment builderNative = uses.getPointer(builder);
            MemorySegment operationNative = uses.getPointer(operation);
            MemorySegment placementNative = MemorySegment.NULL;
            if (placement != null) {
                placementNative = arena.allocate(RfqPlacement.SIZE, RfqPlacement.ALIGNMENT);
                placement.write(placementNative, 0, arena);
            }
            MemorySegment constraintsNative = Memory.allocate(arena, RfqTimingConstraint.SIZE, RfqTimingConstraint.ALIGNMENT, constraints.length);
            for (int i = 0; i < constraints.length; i++) {
                constraints[i].write(constraintsNative, i * RfqTimingConstraint.SIZE, arena);
            }
            long constraintCountNative = Memory.length("constraint_count", constraints.length);
            check(Native.rfq_schedule_builder_add(builderNative, operationNative, placementNative, constraintsNative, constraintCountNative));
        }
    }

    /**
     * Writes to `*schedule` the schedule of the operations added so far, checked. The builder is
     * left as it is, to add to and build again.
     *
     * On success `*schedule` is a handle to free with `rfq_schedule_free`; on failure it is null.
     */
    public static RfqSchedule scheduleBuilderBuild(RfqScheduleBuilder builder) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(builder)) {
            MemorySegment builderNative = uses.getPointer(builder);
            MemorySegment scheduleNative = arena.allocate(8L, 8L);
            check(Native.rfq_schedule_builder_build(builderNative, scheduleNative));
            return new RfqSchedule(scheduleNative.get(ADDRESS, 0));
        }
    }

    /**
     * Starts a schedule called `name`, which may be null for none, run `repetitions` times.
     *
     * On success `*builder` is a handle to free with `rfq_schedule_builder_free`; on failure it is
     * null.
     */
    public static RfqScheduleBuilder scheduleBuilderNew(String name, long repetitions) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment builderNative = arena.allocate(8L, 8L);
            check(Native.rfq_schedule_builder_new(Memory.text(arena, name), Memory.toU32(repetitions), builderNative));
            return new RfqScheduleBuilder(builderNative.get(ADDRESS, 0));
        }
    }

    /**
     * Gives a clock the frequency the schedule runs it at, in hertz, in place of the device
     * configuration's.
     */
    public static void scheduleBuilderSetClock(RfqScheduleBuilder builder, String clock, double frequency) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(builder)) {
            MemorySegment builderNative = uses.getPointer(builder);
            check(Native.rfq_schedule_builder_set_clock(builderNative, Memory.text(arena, clock), frequency));
        }
    }

    /**
     * Gives the schedule a length, in seconds: its operations end within it, and what follows it
     * waits for all of it.
     */
    public static void scheduleBuilderSetDuration(RfqScheduleBuilder builder, double duration) {
        try (Memory.Uses uses = new Memory.Uses(builder)) {
            MemorySegment builderNative = uses.getPointer(builder);
            check(Native.rfq_schedule_builder_set_duration(builderNative, duration));
        }
    }

    /**
     * Reads a schedule of gates and pulse-level operations from JSON: `name`, `repetitions`,
     * `clocks` and `operations`. Free it with `rfq_schedule_free`.
     */
    public static RfqSchedule scheduleRead(String text, RfqFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment scheduleNative = arena.allocate(8L, 8L);
            check(Native.rfq_schedule_read(Memory.text(arena, text), format.value, scheduleNative));
            return new RfqSchedule(scheduleNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a schedule to `*json`. Free it with `rfq_free_string`.
     */
    public static String scheduleToJson(RfqSchedule schedule) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(schedule)) {
            MemorySegment scheduleNative = uses.getPointer(schedule);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_schedule_to_json(scheduleNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Makes a sequence of a Q1ASM program, its waveforms, its weights and its acquisitions, which
     * `rfq_qblox_upload_sequence` takes. All of them are copied. An array with a count of 0 may be
     * null.
     *
     * On success `*sequence` is a handle to free with `rfq_sequence_free`; on failure it is null. A
     * program that is not ASCII or too long, a name a cluster cannot hold or that is given twice, and
     * a sample outside -1 to 1 are `RFQ_INVALID_INPUT`.
     */
    public static RfqSequence sequenceNew(String program, RfqWaveform[] waveforms, RfqWaveform[] weights, RfqAcquisitionSpec[] acquisitions) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment waveformsNative = Memory.allocate(arena, RfqWaveform.SIZE, RfqWaveform.ALIGNMENT, waveforms.length);
            for (int i = 0; i < waveforms.length; i++) {
                waveforms[i].write(waveformsNative, i * RfqWaveform.SIZE, arena);
            }
            long waveformCountNative = Memory.length("waveform_count", waveforms.length);
            MemorySegment weightsNative = Memory.allocate(arena, RfqWaveform.SIZE, RfqWaveform.ALIGNMENT, weights.length);
            for (int i = 0; i < weights.length; i++) {
                weights[i].write(weightsNative, i * RfqWaveform.SIZE, arena);
            }
            long weightCountNative = Memory.length("weight_count", weights.length);
            MemorySegment acquisitionsNative = Memory.allocate(arena, RfqAcquisitionSpec.SIZE, RfqAcquisitionSpec.ALIGNMENT, acquisitions.length);
            for (int i = 0; i < acquisitions.length; i++) {
                acquisitions[i].write(acquisitionsNative, i * RfqAcquisitionSpec.SIZE, arena);
            }
            long acquisitionCountNative = Memory.length("acquisition_count", acquisitions.length);
            MemorySegment sequenceNative = arena.allocate(8L, 8L);
            check(Native.rfq_sequence_new(Memory.text(arena, program), waveformsNative, waveformCountNative, weightsNative, weightCountNative, acquisitionsNative, acquisitionCountNative, sequenceNative));
            return new RfqSequence(sequenceNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes to `*status` the status a report holds. Its pointers are valid until the report is
     * freed.
     */
    public static RfqSequencerStatus sequencerReportGet(RfqSequencerReport report) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(report)) {
            MemorySegment reportNative = uses.getPointer(report);
            MemorySegment statusNative = arena.allocate(RfqSequencerStatus.SIZE, RfqSequencerStatus.ALIGNMENT);
            check(Native.rfq_sequencer_report_get(reportNative, statusNative));
            return RfqSequencerStatus.read(statusNative, 0);
        }
    }

    /**
     * Says that the module at `address`, 1 to 15, is of `module_type`, and reads its DACs.
     * Nothing they output changes. A module is added before its DACs are used.
     */
    public static void spiRackAddSpiModule(RfqSpiRack rack, int address, RfqSpiModuleType moduleType) {
        try (Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            check(Native.rfq_spi_rack_add_spi_module(rackNative, Memory.toU8(address), moduleType.value));
        }
    }

    /**
     * Makes a DAC go to each new value at once, which is how a DAC starts.
     */
    public static void spiRackClearRamp(RfqSpiRack rack, int module, int dac) {
        try (Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            check(Native.rfq_spi_rack_clear_ramp(rackNative, Memory.toU8(module), Memory.toU8(dac)));
        }
    }

    /**
     * Opens the serial port of an SPI rack's controller, such as `/dev/ttyACM0` or `COM4`, and
     * unlocks the rack. A port that starts with `socket://`, as `socket://127.0.0.1:5026` does, is
     * the TCP socket of an emulated rack.
     *
     * `timeout_ms` is how long the rack has to answer anything asked of it. On success `*rack` is a
     * handle to close with `rfq_spi_rack_close`; on failure it is null.
     */
    public static RfqSpiRack spiRackConnect(String port, long timeoutMs) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment rackNative = arena.allocate(8L, 8L);
            check(Native.rfq_spi_rack_connect(Memory.text(arena, port), Memory.toU32(timeoutMs), rackNative));
            return new RfqSpiRack(rackNative.get(ADDRESS, 0));
        }
    }

    /** What {@link #spiRackGetBatteryVoltages} returns. */
    public record SpiRackGetBatteryVoltagesResult(double positive, double negative) {
    }

    /**
     * Writes the positive and the negative battery voltage, in volts, to `*positive` and
     * `*negative`.
     */
    public static SpiRackGetBatteryVoltagesResult spiRackGetBatteryVoltages(RfqSpiRack rack) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            MemorySegment positiveNative = arena.allocate(8L, 8L);
            MemorySegment negativeNative = arena.allocate(8L, 8L);
            check(Native.rfq_spi_rack_get_battery_voltages(rackNative, positiveNative, negativeNative));
            return new SpiRackGetBatteryVoltagesResult(positiveNative.get(JAVA_DOUBLE, 0), negativeNative.get(JAVA_DOUBLE, 0));
        }
    }

    /**
     * Writes the current, in amperes, that a DAC of an S4g outputs to `*current`.
     */
    public static double spiRackGetCurrent(RfqSpiRack rack, int module, int dac) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            MemorySegment currentNative = arena.allocate(8L, 8L);
            check(Native.rfq_spi_rack_get_current(rackNative, Memory.toU8(module), Memory.toU8(dac), currentNative));
            return currentNative.get(JAVA_DOUBLE, 0);
        }
    }

    /**
     * Writes the firmware version of the controller to `*text`, as plain text. Free it with
     * `rfq_free_string`.
     */
    public static String spiRackGetFirmwareVersion(RfqSpiRack rack) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            MemorySegment textNative = arena.allocate(8L, 8L);
            check(Native.rfq_spi_rack_get_firmware_version(rackNative, textNative));
            return takeText(textNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes the modules that were added to `*modules`.
     */
    public static RfqSpiModules spiRackGetModules(RfqSpiRack rack) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            MemorySegment modulesNative = arena.allocate(RfqSpiModules.SIZE, RfqSpiModules.ALIGNMENT);
            check(Native.rfq_spi_rack_get_modules(rackNative, modulesNative));
            return RfqSpiModules.read(modulesNative, 0);
        }
    }

    /** What {@link #spiRackGetRamp} returns. */
    public record SpiRackGetRampResult(double rate, double maxStep) {
    }

    /**
     * Writes the ramp of a DAC to `*rate` and `*max_step`; both are 0 for a DAC with no ramp.
     */
    public static SpiRackGetRampResult spiRackGetRamp(RfqSpiRack rack, int module, int dac) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            MemorySegment rateNative = arena.allocate(8L, 8L);
            MemorySegment maxStepNative = arena.allocate(8L, 8L);
            check(Native.rfq_spi_rack_get_ramp(rackNative, Memory.toU8(module), Memory.toU8(dac), rateNative, maxStepNative));
            return new SpiRackGetRampResult(rateNative.get(JAVA_DOUBLE, 0), maxStepNative.get(JAVA_DOUBLE, 0));
        }
    }

    /**
     * Writes a handle to what stops the ramps of a rack to `*control`. Free it with
     * `rfq_ramp_control_free`; on failure it is null.
     *
     * Ask for it before a ramp starts: the rack is used by one thread at a time, and a ramp
     * holds it until it is done. The control is then used from another thread.
     */
    public static RfqRampControl spiRackGetRampControl(RfqSpiRack rack) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            MemorySegment controlNative = arena.allocate(8L, 8L);
            check(Native.rfq_spi_rack_get_ramp_control(rackNative, controlNative));
            return new RfqRampControl(controlNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes the span of a DAC to `*span`.
     */
    public static RfqSpan spiRackGetSpan(RfqSpiRack rack, int module, int dac) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            MemorySegment spanNative = arena.allocate(4L, 4L);
            check(Native.rfq_spi_rack_get_span(rackNative, Memory.toU8(module), Memory.toU8(dac), spanNative));
            return RfqSpan.of(spanNative.get(JAVA_INT, 0));
        }
    }

    /**
     * Writes the smallest change a DAC makes in its span, in amperes or volts, to `*stepsize`.
     */
    public static double spiRackGetStepsize(RfqSpiRack rack, int module, int dac) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            MemorySegment stepsizeNative = arena.allocate(8L, 8L);
            check(Native.rfq_spi_rack_get_stepsize(rackNative, Memory.toU8(module), Memory.toU8(dac), stepsizeNative));
            return stepsizeNative.get(JAVA_DOUBLE, 0);
        }
    }

    /**
     * Writes the temperature of the controller, in degrees Celsius, to `*temperature`.
     */
    public static double spiRackGetTemperature(RfqSpiRack rack) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            MemorySegment temperatureNative = arena.allocate(8L, 8L);
            check(Native.rfq_spi_rack_get_temperature(rackNative, temperatureNative));
            return temperatureNative.get(JAVA_DOUBLE, 0);
        }
    }

    /**
     * Writes the voltage, in volts, that a DAC of a D5a outputs to `*voltage`.
     */
    public static double spiRackGetVoltage(RfqSpiRack rack, int module, int dac) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            MemorySegment voltageNative = arena.allocate(8L, 8L);
            check(Native.rfq_spi_rack_get_voltage(rackNative, Memory.toU8(module), Memory.toU8(dac), voltageNative));
            return voltageNative.get(JAVA_DOUBLE, 0);
        }
    }

    /**
     * Sets the current, in amperes, that DAC `dac` of the S4g at address `module` outputs. It
     * must be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is
     * done.
     */
    public static void spiRackSetCurrent(RfqSpiRack rack, int module, int dac, double current) {
        try (Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            check(Native.rfq_spi_rack_set_current(rackNative, Memory.toU8(module), Memory.toU8(dac), current));
        }
    }

    /**
     * Sets every DAC of every module that was added to 0, each by its ramp if it has one.
     */
    public static void spiRackSetDacsZero(RfqSpiRack rack) {
        try (Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            check(Native.rfq_spi_rack_set_dacs_zero(rackNative));
        }
    }

    /**
     * Makes a DAC go to each new value in steps of at most `max_step`, in amperes or volts, at
     * `rate`, in amperes or volts a second. Both are above 0. A rate that takes more than a day
     * to cross the widest span of the module is taken for a mistake, and refused.
     */
    public static void spiRackSetRamp(RfqSpiRack rack, int module, int dac, double rate, double maxStep) {
        try (Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            check(Native.rfq_spi_rack_set_ramp(rackNative, Memory.toU8(module), Memory.toU8(dac), rate, maxStep));
        }
    }

    /**
     * Changes the span of a DAC to `span`, keeping what it outputs. Fails if the span does not
     * hold that.
     */
    public static void spiRackSetSpan(RfqSpiRack rack, int module, int dac, RfqSpan span) {
        try (Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            check(Native.rfq_spi_rack_set_span(rackNative, Memory.toU8(module), Memory.toU8(dac), span.value));
        }
    }

    /**
     * Sets the voltage, in volts, that DAC `dac` of the D5a at address `module` outputs. It must
     * be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is done.
     */
    public static void spiRackSetVoltage(RfqSpiRack rack, int module, int dac, double voltage) {
        try (Memory.Uses uses = new Memory.Uses(rack)) {
            MemorySegment rackNative = uses.getPointer(rack);
            check(Native.rfq_spi_rack_set_voltage(rackNative, Memory.toU8(module), Memory.toU8(dac), voltage));
        }
    }

    /**
     * Reads a timed schedule from JSON. Free it with `rfq_timed_schedule_free`.
     */
    public static RfqTimedSchedule timedScheduleRead(String text, RfqFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment scheduleNative = arena.allocate(8L, 8L);
            check(Native.rfq_timed_schedule_read(Memory.text(arena, text), format.value, scheduleNative));
            return new RfqTimedSchedule(scheduleNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a timed schedule to `*json`. Free it with `rfq_free_string`.
     */
    public static String timedScheduleToJson(RfqTimedSchedule schedule) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(schedule)) {
            MemorySegment scheduleNative = uses.getPointer(schedule);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_timed_schedule_to_json(scheduleNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    private static void check(int status) {
        if (status == 0) {
            return;
        }
        String message = Memory.readText(Native.rfq_last_error_message());
        long line = Integer.toUnsignedLong(Native.rfq_last_error_line());
        long column = Integer.toUnsignedLong(Native.rfq_last_error_column());
        String detail = Memory.readText(Native.rfq_last_error_detail());
        throw new rfqontrol.RfqontrolException(RfqStatus.of(status), message == null ? "" : message, line, column, detail);
    }

    private static String takeText(MemorySegment text) {
        String read = Memory.readText(text);
        Native.rfq_free_string(text);
        return read;
    }
}
