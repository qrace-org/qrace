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

package qrace.control.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.function.LongUnaryOperator;
import java.util.stream.IntStream;
import org.junit.jupiter.api.Test;
import qrace.control.AcquisitionProtocol;
import qrace.control.AcquisitionResult;
import qrace.control.BinMode;
import qrace.control.Cluster;
import qrace.control.CompileOptions;
import qrace.control.Complex;
import qrace.control.DeviceConfig;
import qrace.control.ErrorKind;
import qrace.control.OutputResult;
import qrace.control.OutputType;
import qrace.control.Outputs;
import qrace.control.ControlException;
import qrace.control.tests.utils.TwoQubits;

/** The bits of a register joined, and the outputs of a program worked out from its results. */
class OutputsTests {
    private static final int SHOTS = 20;
    private static final String WITH_OUTPUTS = """
        qubit q; bit c; reset q; x q; c = measure q;
        output int[8] sign; sign = 1 - 2 * int(c);
        output float angle_; angle_ = pi * float(int(c));
        output array[uint, 2] pair; pair[0] = int(c); pair[1] = 2;
        output bit copy; copy = c;
        """;

    @Test
    void the_bits_of_a_register_are_one_number_for_each_repetition() {
        Map<String, AcquisitionResult> results = new LinkedHashMap<>();
        results.put("c[0]", makeBit(1, 0, 1));
        results.put("c[2]", makeBit(0, 1, 1));
        results.put("c[63]", makeBit(0, 0, 1));
        // Measured into twice in each repetition: the last is what the bit ends as.
        results.put("twice", new AcquisitionResult.Thresholded(
            AcquisitionProtocol.THRESHOLDED_IQ_INTEGRATION, BinMode.APPEND, 3, List.of(0.0, 1.0, 1.0, 0.0, 1.0, 1.0)));
        results.put("d", makeBit(1, Double.NaN, 1));
        results.put("iq", new AcquisitionResult.Iq(
            AcquisitionProtocol.SSB_INTEGRATION_COMPLEX, BinMode.AVERAGE, 1, List.of(new Complex(0.5, 0.25))));

        assertEquals(List.of(1L, 4L, Long.MIN_VALUE + 5), Outputs.joinBits(results, "c"));
        assertEquals(List.of(1L, 0L, 1L), Outputs.joinBits(results, "twice"));
        assertInvalid(() -> Outputs.joinBits(results, "d"), "'d' is NaN in repetition 1, not 0 or 1");
        assertInvalid(
            () -> Outputs.joinBits(results, "iq"),
            "'iq' is not a bit: it is measured with the protocol SSBIntegrationComplex");
        assertInvalid(() -> Outputs.joinBits(results, "e"), "the results have no bit of 'e'");
    }

    @Test
    void results_of_every_kind_are_taken_beside_the_bits() {
        List<List<Double>> windows =
            IntStream.range(0, 100).mapToObj(window -> List.of(window + 0.0, window + 0.5)).toList();
        AcquisitionProtocol count = AcquisitionProtocol.TRIGGER_COUNT;
        Map<String, AcquisitionResult> results = Map.of(
            "c", makeBit(1, 0),
            "traces", new AcquisitionResult.TimeTraces(AcquisitionProtocol.TIMETAG_TRACE, BinMode.APPEND, 1, windows),
            "times", new AcquisitionResult.Times(AcquisitionProtocol.TIMETAG, BinMode.APPEND, 2, List.of(1.5, 2.5)),
            "counts", new AcquisitionResult.Counts(count, BinMode.APPEND, 2, List.of(3.0, 4.0)),
            "spread", new AcquisitionResult.Distribution(count, BinMode.DISTRIBUTION, 2, List.of(3L), List.of(2L)));

        assertEquals(List.of(1L, 0L), Outputs.joinBits(results, "c"));
        assertInvalid(() -> Outputs.joinBits(results, "traces"), "'traces' is not a bit");
        assertInvalid(() -> Outputs.joinBits(results, "spread"), "'spread' is not a bit");
    }

    @Test
    void what_is_not_results_is_not_joined() {
        Map<String, AcquisitionResult> none = new LinkedHashMap<>();
        none.put("c", null);

        assertThrows(NullPointerException.class, () -> Outputs.joinBits(null, "c"));
        assertThrows(NullPointerException.class, () -> Outputs.joinBits(Map.of(), null));
        assertThrows(NullPointerException.class, () -> Outputs.joinBits(none, "c"));
    }

    @Test
    void a_program_runs_and_its_outputs_are_worked_out_from_the_bits_of_each_shot() throws IOException {
        CompileOptions options = new CompileOptions().withRepetitions(SHOTS);
        try (var compiled = TwoQubits.compile(WITH_OUTPUTS, options);
                var twin = TwoQubits.startTwin();
                var cluster = Cluster.connect(twin.clusterAddress())) {
            Map<String, AcquisitionResult> results = cluster.run(compiled.clusters().get("cluster"));
            List<Double> bits = ((AcquisitionResult.Thresholded) results.get("c")).values();

            Map<String, OutputResult> outputs = Outputs.computeOutputs(WITH_OUTPUTS, results, options);

            assertEquals(Set.of("sign", "angle_", "pair", "copy"), outputs.keySet());
            OutputResult sign = outputs.get("sign");
            assertEquals(new OutputResult(OutputType.INT, 8, List.of(), mapBits(bits, bit -> 1 - 2 * bit)), sign);
            assertEquals(bits.stream().map(bit -> Math.PI * bit).toList(), outputs.get("angle_").values());
            assertEquals(List.of(2), outputs.get("pair").shape());
            List<Long> pairs = new ArrayList<>();
            bits.forEach(bit -> pairs.addAll(List.of(bit.longValue(), 2L)));
            assertEquals(pairs, outputs.get("pair").values());
            assertEquals(bits.stream().map(bit -> bit == 1).toList(), outputs.get("copy").values());
            assertNull(outputs.get("copy").width());
            assertInvalid(() -> Outputs.computeOutputs(WITH_OUTPUTS, Map.of(), options), "no bit 'c'");
        }
    }

    @Test
    void a_duration_of_a_gate_is_worked_out_for_a_device() throws IOException {
        String program = "qubit q; bit c; output int n; delay[durationof({ x q; })] q; n = 1; c = measure q;";
        Map<String, AcquisitionResult> results = Map.of("c", makeBit(0));

        try (DeviceConfig device = DeviceConfig.fromFile(TwoQubits.FOLDER.resolve("device.json"))) {
            Map<String, OutputResult> outputs =
                Outputs.computeOutputs(program, results, new CompileOptions(), device);

            assertEquals(List.of(1L), outputs.get("n").values());
            ControlException refusal =
                assertThrows(ControlException.class, () -> Outputs.computeOutputs(program, results));
            assertEquals(ErrorKind.UNSUPPORTED, refusal.getKind());
            assertTrue(refusal.getMessage().contains("without the device"), refusal.getMessage());
        }
    }

    /** What a bit was measured as in each repetition. */
    private static AcquisitionResult makeBit(double... values) {
        List<Double> bits = Arrays.stream(values).boxed().toList();
        return new AcquisitionResult.Thresholded(
            AcquisitionProtocol.THRESHOLDED_IQ_INTEGRATION, BinMode.APPEND, values.length, bits);
    }

    private static List<Long> mapBits(List<Double> bits, LongUnaryOperator map) {
        return bits.stream().map(bit -> map.applyAsLong(bit.longValue())).toList();
    }

    /** Checks that the library refuses a call as invalid input, with a message that has a text in it. */
    private static void assertInvalid(Runnable call, String text) {
        ControlException refusal = assertThrows(ControlException.class, call::run);
        assertEquals(ErrorKind.INVALID_INPUT, refusal.getKind(), refusal.getMessage());
        assertTrue(refusal.getMessage().contains(text), refusal.getMessage());
    }
}
