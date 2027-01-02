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

package qrace_test

import (
	"regexp"
	"strconv"
	"strings"
	"testing"

	qrace "github.com/qrace-org/qrace-go/sdk"
	. "github.com/qrace-org/qrace-go/sdk/internal/testutils"
)

func TestALongCircuitIsFoldedOrNot(t *testing.T) {
	circuit := Must(qrace.NewQuantumCircuit(1, 0))
	for range 40 {
		circuit.H(0)
	}

	folded := Must(circuit.Draw(&qrace.DrawOptions{Fold: 40}))
	whole := Must(circuit.Draw(&qrace.DrawOptions{Fold: -1}))

	RequireEqual(t, strings.Contains(folded, "»"), true)
	RequireEqual(t, strings.Contains(whole, "»"), false)
	RequireEqual(t, Must(circuit.Draw(&qrace.DrawOptions{})), Must(circuit.Draw(nil)))
}

func TestACircuitIsDrawnAsSVGInASizeAndForAPage(t *testing.T) {
	circuit := MakeBellPair()

	svg := Must(circuit.DrawSVG(nil))
	large := Must(circuit.DrawSVG(&qrace.SVGOptions{Scale: 2}))
	dark := Must(circuit.DrawSVG(&qrace.SVGOptions{Theme: qrace.ThemeDark}))

	RequireEqual(t, getWidth(t, large), 2*getWidth(t, svg))
	RequireEqual(t, getWidth(t, dark), getWidth(t, svg))
	RequireEqual(t, dark == svg, false)
	RequireEqual(t, Must(circuit.DrawSVG(&qrace.SVGOptions{})), svg)
}

func TestANotebookShowsACircuitAsSVG(t *testing.T) {
	circuit := MakeBellPair()

	shown := circuit.SimpleRender()

	RequireEqual(t, shown, map[string]any{
		"image/svg+xml": Must(circuit.DrawSVG(nil)),
		"text/plain":    Must(circuit.Draw(nil)),
	})
}

func TestANotebookShowsWhatIsWrongWithACircuit(t *testing.T) {
	circuit := MakeBellPair()
	circuit.H(7)

	shown := circuit.SimpleRender()

	RequireEqual(t, shown, map[string]any{"text/plain": circuit.Err().Error()})
}

func TestACircuitIsDrawnAsLaTeXInRowsOfAsManyColumnsAsAskedFor(t *testing.T) {
	circuit := MakeBellPair()

	whole := Must(circuit.DrawLaTeX(&qrace.LaTeXOptions{Fold: -1}))
	folded := Must(circuit.DrawLaTeX(&qrace.LaTeXOptions{Fold: 2}))

	RequireEqual(t, strings.Count(whole, `\begin{quantikz}`), 1)
	RequireEqual(t, strings.Count(folded, `\begin{quantikz}`), 2)
	RequireEqual(t, Must(circuit.DrawLaTeX(nil)), whole)
}

func TestCountsAreDrawnAsSVG(t *testing.T) {
	counts := map[string]int{"00": 60, "11": 40}

	svg := Must(qrace.DrawHistogramSVG(counts, nil))
	large := Must(qrace.DrawHistogramSVG(counts, &qrace.HistogramOptions{Scale: 2}))
	dark := Must(qrace.DrawHistogramSVG(counts, &qrace.HistogramOptions{Theme: qrace.ThemeDark}))

	RequireEqual(t, getWidth(t, large), 2*getWidth(t, svg))
	RequireEqual(t, dark == svg, false)
}

func TestRunsAreDrawnSideBySide(t *testing.T) {
	runs := []qrace.NamedCounts{
		{Name: "ideal", Counts: map[string]int{"00": 60, "11": 40}},
		{Name: "noisy", Counts: map[string]int{"00": 50, "01": 20, "11": 30}},
	}

	svg := Must(qrace.DrawHistogramOfRunsSVG(runs, &qrace.HistogramOptions{ShouldShowProbabilities: true}))
	_, err := qrace.DrawHistogramOfRunsSVG(nil, nil)

	RequireEqual(t, strings.Contains(svg, "<title>noisy, 01: 0.200</title>"), true)
	RequireEqual(t, strings.Contains(err.Error(), "1 to 4 runs"), true)
}

func getWidth(t *testing.T, svg string) float64 {
	t.Helper()
	match := regexp.MustCompile(`^<svg [^>]*width="([0-9.]+)"`).FindStringSubmatch(svg)
	if match == nil {
		t.Fatalf("no SVG with a width: %s", svg)
	}
	return Must(strconv.ParseFloat(match[1], 64))
}
