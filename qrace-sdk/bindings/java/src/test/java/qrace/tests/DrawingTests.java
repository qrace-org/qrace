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

package qrace.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import qrace.Counts;
import qrace.DrawOptions;
import qrace.HistogramOptions;
import qrace.LatexOptions;
import qrace.NamedCounts;
import qrace.QraceException;
import qrace.QuantumCircuit;
import qrace.SvgOptions;
import qrace.Theme;
import qrace.tests.utils.Circuits;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.junit.jupiter.api.Test;

/** Drawings of circuits and of counts. */
class DrawingTests {
    private static final Map<String, Long> SOME_COUNTS = Map.of("00", 60L, "11", 40L);
    private static final Pattern LATEX_ROW = Pattern.compile("\\\\begin\\{quantikz}");
    private static final Pattern WIDTH = Pattern.compile("width=\"([0-9.]+)\"");

    @Test
    void a_circuit_is_drawn_as_text() {
        try (QuantumCircuit circuit = Circuits.newBellPair()) {
            assertTrue(circuit.draw().contains("q_0: ┤ H ├──■──┤M├───\n"), circuit.draw());
        }
    }

    @Test
    void a_long_circuit_is_folded_or_not() {
        try (QuantumCircuit circuit = new QuantumCircuit(1)) {
            for (int gate = 0; gate < 40; gate++) {
                circuit.h(0);
            }

            String folded = circuit.draw(new DrawOptions().withFold(40));
            String inOneRow = circuit.draw(new DrawOptions().withFold(-1));

            assertTrue(folded.lines().allMatch(line -> line.length() <= 40), folded);
            assertEquals(3, inOneRow.lines().count());
        }
    }

    @Test
    void a_circuit_is_drawn_as_svg_in_a_size_and_for_a_page() {
        try (QuantumCircuit circuit = Circuits.newBellPair()) {
            String svg = circuit.drawSvg();
            String dark = circuit.drawSvg(new SvgOptions().withTheme(Theme.DARK));
            String large = circuit.drawSvg(new SvgOptions().withScale(2));

            assertTrue(svg.startsWith("<svg "), svg);
            assertNotEquals(svg, dark);
            assertEquals(2 * getWidth(svg), getWidth(large));
        }
    }

    @Test
    void a_circuit_is_drawn_as_latex_in_rows_of_as_many_columns_as_asked_for() {
        try (QuantumCircuit circuit = Circuits.newBellPair()) {
            String latex = circuit.drawLatex();
            String folded = circuit.drawLatex(new LatexOptions().withFold(2));
            String inOneRow = circuit.drawLatex(new LatexOptions().withFold(-1));

            assertTrue(latex.contains("\\documentclass"), latex);
            assertEquals(1, countRows(latex));
            assertEquals(2, countRows(folded));
            assertEquals(latex, inOneRow);
        }
    }

    @Test
    void counts_are_drawn_as_svg() {
        String svg = Counts.drawHistogramSvg(SOME_COUNTS);
        String large =
            Counts.drawHistogramSvg(SOME_COUNTS, new HistogramOptions().withScale(2).withTheme(Theme.DARK));

        assertTrue(svg.startsWith("<svg "), svg);
        assertEquals(2 * getWidth(svg), getWidth(large));
    }

    @Test
    void runs_are_drawn_side_by_side() {
        List<NamedCounts> runs = List.of(
            new NamedCounts("ideal", SOME_COUNTS),
            new NamedCounts("noisy", Map.of("00", 50L, "01", 20L, "11", 30L)));

        String svg =
            Counts.drawHistogramOfRunsSvg(runs, new HistogramOptions().withShouldShowProbabilities(true));

        assertTrue(svg.contains("<title>noisy, 01: 0.200</title>"), svg);
        assertThrows(QraceException.class, () -> Counts.drawHistogramOfRunsSvg(List.of()));
    }

    private static long countRows(String latex) {
        return LATEX_ROW.matcher(latex).results().count();
    }

    private static double getWidth(String svg) {
        Matcher width = WIDTH.matcher(svg);
        assertTrue(width.find(), svg);
        return Double.parseDouble(width.group(1));
    }
}
