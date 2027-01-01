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

import Qrace
import Testing

struct DrawingTests {
    @Test("A circuit is drawn as text")
    func drawsText() throws {
        #expect(try Circuits.makeBellPair().draw().contains("q_0: ┤ H ├──■──┤M├───\n"))
    }

    @Test("A long circuit is folded or not")
    func foldsText() throws {
        var circuit = try QuantumCircuit(1)
        for _ in 0..<40 {
            try circuit.h(0)
        }

        #expect(try circuit.draw(fold: 40).contains("»"))
        #expect(try circuit.draw(fold: -1).split(separator: "\n").count == 3)
    }

    @Test("A circuit is drawn as SVG in a size and for a page")
    func drawsSVG() throws {
        let circuit = try Circuits.makeBellPair()

        let svg = try circuit.drawSVG()

        #expect(svg.hasPrefix("<svg "))
        #expect(try circuit.drawSVG(theme: .dark) != svg)
        #expect(try getWidth(circuit.drawSVG(scale: 2)) == 2 * getWidth(svg))
    }

    @Test("A circuit is drawn as LaTeX in rows of as many columns as asked for")
    func drawsLaTeX() throws {
        let circuit = try Circuits.makeBellPair()
        let row = "\\begin{quantikz}"

        let latex = try circuit.drawLaTeX()

        #expect(latex.contains("\\documentclass"))
        #expect(latex.ranges(of: row).count == 1)
        #expect(try circuit.drawLaTeX(fold: 2).ranges(of: row).count == 2)
        #expect(try circuit.drawLaTeX(fold: -1) == latex)
    }

    @Test("Counts are drawn as SVG")
    func drawsHistogram() throws {
        let counts = ["00": 60, "11": 40]

        let svg = try drawHistogramSVG(counts)

        #expect(svg.hasPrefix("<svg "))
        #expect(try drawHistogramSVG(counts, theme: .dark) != svg)
        #expect(try getWidth(drawHistogramSVG(counts, scale: 2)) == 2 * getWidth(svg))
    }

    @Test("Runs are drawn side by side")
    func drawsHistogramOfRuns() throws {
        let runs = [
            NamedCounts(name: "ideal", counts: ["00": 60, "11": 40]),
            NamedCounts(name: "noisy", counts: ["00": 50, "01": 20, "11": 30]),
        ]

        let svg = try drawHistogramOfRunsSVG(runs, shouldShowProbabilities: true)

        #expect(svg.contains("<title>noisy, 01: 0.200</title>"))
        #expect(throws: QraceError.self) { try drawHistogramOfRunsSVG([]) }
    }

    private func getWidth(_ svg: String) throws -> Double {
        let match = try #require(svg.firstMatch(of: /width="([0-9.]+)"/))
        return try #require(Double(match.1))
    }
}
