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

package rfqontrol;

import java.util.Arrays;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.TreeMap;
import java.util.stream.LongStream;
import rfqontrol.RfqontrolLayer.RfqAcquisitionResult;
import rfqontrol.RfqontrolLayer.RfqApi;
import rfqontrol.RfqontrolLayer.RfqConversionOptions;
import rfqontrol.RfqontrolLayer.RfqNumbers;
import rfqontrol.RfqontrolLayer.RfqOutput;
import rfqontrol.RfqontrolLayer.RfqOutputs;

/** What a run of a program measured, as the program names it: its {@code output} variables and its registers. */
public final class Outputs {
    static {
        NativeLibrary.RFQONTROL.load();
    }

    private Outputs() {
    }

    /** Works out the outputs of a program that was run once, and was given no inputs. */
    public static Map<String, OutputResult> computeOutputs(String program, Map<String, AcquisitionResult> results) {
        return computeOutputs(program, results, new CompileOptions(), null);
    }

    /** Works out the outputs of a program that has no {@code durationof} or {@code stretch} of its gates. */
    public static Map<String, OutputResult> computeOutputs(
            String program, Map<String, AcquisitionResult> results, CompileOptions options) {
        return computeOutputs(program, results, options, null);
    }

    /**
     * Works out the {@code output} variables of an OpenQASM 3 program from what a run of it measured, by
     * name.
     *
     * @param program The program that was run.
     * @param results Those of all the clusters that ran it, by label.
     * @param options Those it was compiled with, its repetitions among them.
     * @param device The device it was compiled for, which a {@code durationof} or a {@code stretch} of its
     *     gates needs, or null.
     */
    public static Map<String, OutputResult> computeOutputs(
            String program, Map<String, AcquisitionResult> results, CompileOptions options, DeviceConfig device) {
        Arguments.checkText(program, "program");
        RfqAcquisitionResult[] written = ResultWriter.writeAll(results);
        Objects.requireNonNull(options, "options");
        try (RfqConversionOptions handle = RfqApi.conversionOptionsNew()) {
            Compiler.writeOptions(handle, options);
            if (device != null) {
                RfqApi.conversionOptionsSetDevice(handle, device.getHandle());
            }
            try (RfqOutputs outputs = RfqApi.computeOutputs(program, handle, written, options.repetitions())) {
                return readAll(outputs);
            }
        }
    }

    /**
     * Joins the bits of a register: one number for each repetition, whose bit {@code k} is what
     * {@code register[k]} was measured as.
     */
    public static List<Long> joinBits(Map<String, AcquisitionResult> results, String register) {
        RfqAcquisitionResult[] written = ResultWriter.writeAll(results);
        Arguments.checkText(register, "register");
        try (RfqNumbers numbers = RfqApi.qbloxJoinBits(written, register)) {
            return LongStream.of(RfqApi.numbersGet(numbers)).boxed().toList();
        }
    }

    private static Map<String, OutputResult> readAll(RfqOutputs outputs) {
        Map<String, OutputResult> read = new TreeMap<>();
        long count = RfqApi.outputsGetCount(outputs);
        for (long index = 0; index < count; index++) {
            RfqOutput output = RfqApi.outputsGet(outputs, index);
            read.put(output.name(), read(output));
        }
        return Collections.unmodifiableMap(read);
    }

    private static OutputResult read(RfqOutput output) {
        OutputType kind = OutputType.valueOf(output.outputType().name());
        Integer width = output.width() == 0 ? null : Math.toIntExact(output.width());
        List<Integer> shape = LongStream.of(output.shape()).mapToObj(Math::toIntExact).toList();
        List<?> values = switch (kind) {
            case BOOL, BIT -> readBools(output.bools());
            case INT, UINT -> LongStream.of(output.integers()).boxed().toList();
            case FLOAT, ANGLE -> Arrays.stream(output.floats()).boxed().toList();
        };
        return new OutputResult(kind, width, shape, values);
    }

    private static List<Boolean> readBools(boolean[] values) {
        Boolean[] boxed = new Boolean[values.length];
        for (int index = 0; index < values.length; index++) {
            boxed[index] = values[index];
        }
        return List.of(boxed);
    }
}
