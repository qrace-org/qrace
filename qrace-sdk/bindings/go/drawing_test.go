// This code is part of alqontrol.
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

package alqontrol_test

import (
	"regexp"
	"strconv"
	"strings"
	"testing"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
	. "github.com/chalmersnextlabs/alqontrol/bindings/go/internal/testutils"
)

func TestALongCircuitIsFoldedOrNot(t *testing.T) {
	circuit := Must(alqontrol.NewQuantumCircuit(1, 0))
	for range 40 {
		circuit.H(0)
	}

	folded := Must(circuit.Draw(&alqontrol.DrawOptions{Fold: 40}))
	whole := Must(circuit.Draw(&alqontrol.DrawOptions{Fold: -1}))

	RequireEqual(t, strings.Contains(folded, "»"), true)
	RequireEqual(t, strings.Contains(whole, "»"), false)
	RequireEqual(t, Must(circuit.Draw(&alqontrol.DrawOptions{})), Must(circuit.Draw(nil)))
}

func TestACircuitIsDrawnAsSVGInASizeAndForAPage(t *testing.T) {
	circuit := MakeBellPair()

	svg := Must(circuit.DrawSVG(nil))
	large := Must(circuit.DrawSVG(&alqontrol.SVGOptions{Scale: 2}))
	dark := Must(circuit.DrawSVG(&alqontrol.SVGOptions{Theme: alqontrol.ThemeDark}))

	RequireEqual(t, getWidth(t, large), 2*getWidth(t, svg))
	RequireEqual(t, getWidth(t, dark), getWidth(t, svg))
	RequireEqual(t, dark == svg, false)
	RequireEqual(t, Must(circuit.DrawSVG(&alqontrol.SVGOptions{})), svg)
}

func TestACircuitIsDrawnAsLaTeXInRowsOfAsManyColumnsAsAskedFor(t *testing.T) {
	circuit := MakeBellPair()

	whole := Must(circuit.DrawLaTeX(&alqontrol.LaTeXOptions{Fold: -1}))
	folded := Must(circuit.DrawLaTeX(&alqontrol.LaTeXOptions{Fold: 2}))

	RequireEqual(t, strings.Count(whole, `\begin{quantikz}`), 1)
	RequireEqual(t, strings.Count(folded, `\begin{quantikz}`), 2)
	RequireEqual(t, Must(circuit.DrawLaTeX(nil)), whole)
}

func TestCountsAreDrawnAsSVG(t *testing.T) {
	counts := map[string]int{"00": 60, "11": 40}

	svg := Must(alqontrol.DrawHistogramSVG(counts, nil))
	large := Must(alqontrol.DrawHistogramSVG(counts, &alqontrol.HistogramOptions{Scale: 2}))
	dark := Must(alqontrol.DrawHistogramSVG(counts, &alqontrol.HistogramOptions{Theme: alqontrol.ThemeDark}))

	RequireEqual(t, getWidth(t, large), 2*getWidth(t, svg))
	RequireEqual(t, dark == svg, false)
}

func getWidth(t *testing.T, svg string) float64 {
	t.Helper()
	match := regexp.MustCompile(`^<svg [^>]*width="([0-9.]+)"`).FindStringSubmatch(svg)
	if match == nil {
		t.Fatalf("no SVG with a width: %s", svg)
	}
	return Must(strconv.ParseFloat(match[1], 64))
}
