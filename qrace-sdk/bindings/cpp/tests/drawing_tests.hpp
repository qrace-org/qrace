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

#pragma once

#include <string>
#include <vector>

#include <qrace.hpp>

#include "utils/circuits.hpp"
#include "utils/testing.hpp"

inline double get_width(const std::string& svg) {
    const std::string start = "width=\"";
    return std::stod(svg.substr(svg.find(start) + start.size()));
}

inline std::vector<Test> drawing_tests() {
    using namespace qrace;
    static const Counts some_counts = {{"00", 60}, {"11", 40}};
    return {
        {"a circuit is drawn as text", [] {
            require_contains(make_bell_pair().draw(), "q_0: ┤ H ├──■──┤M├───\n");
        }},
        {"a long circuit is folded or not", [] {
            QuantumCircuit circuit(1);
            for (int gate = 0; gate < 40; gate++) {
                circuit.h(0);
            }

            const std::string folded = circuit.draw({40});
            const std::string in_one_row = circuit.draw({-1});

            require_contains(folded, "»");
            require_equal(3, count_parts(in_one_row, "\n"));
        }},
        {"a circuit is drawn as SVG in a size and for a page", [] {
            const QuantumCircuit circuit = make_bell_pair();
            SvgOptions dark;
            dark.theme = Theme::dark;
            SvgOptions large;
            large.scale = 2;

            const std::string svg = circuit.draw_svg();

            require_equal(0U, svg.find("<svg "));
            require(svg != circuit.draw_svg(dark), "the dark drawing is the light one");
            require_equal(2 * get_width(svg), get_width(circuit.draw_svg(large)));
        }},
        {"a circuit is drawn as LaTeX in rows of as many columns as asked for", [] {
            const QuantumCircuit circuit = make_bell_pair();
            const std::string row = "\\begin{quantikz}";

            const std::string latex = circuit.draw_latex();

            require_contains(latex, "\\documentclass");
            require_equal(1, count_parts(latex, row));
            require_equal(2, count_parts(circuit.draw_latex({2}), row));
            require_equal(latex, circuit.draw_latex({-1}));
        }},
        {"counts are drawn as SVG", [] {
            HistogramOptions options;
            options.scale = 2;
            options.theme = Theme::dark;

            const std::string svg = draw_histogram_svg(some_counts);

            require_equal(0U, svg.find("<svg "));
            require_equal(2 * get_width(svg), get_width(draw_histogram_svg(some_counts, options)));
        }},
        {"runs are drawn side by side", [] {
            const std::vector<NamedCounts> runs = {
                {"ideal", some_counts},
                {"noisy", {{"00", 50}, {"01", 20}, {"11", 30}}},
            };
            HistogramOptions options;
            options.should_show_probabilities = true;

            const std::string svg = draw_histogram_of_runs_svg(runs, options);

            require_contains(svg, "<title>noisy, 01: 0.200</title>");
            require_throws<Error>([] { draw_histogram_of_runs_svg({}); });
        }},
    };
}
