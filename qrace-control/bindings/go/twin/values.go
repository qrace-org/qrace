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

package twin

/*
#include <stdlib.h>
#include "rfqontrol_twin.h"
*/
import "C"

import (
	"maps"
	"slices"
	"unsafe"

	"github.com/chalmersnextlabs/rfqontrol/bindings/go/internal/input"
)

// cMemory is C memory that the values of a call are laid out in: a C struct may not point to Go
// memory. free frees all of it.
type cMemory struct {
	allocated []unsafe.Pointer
}

func (m *cMemory) allocate(size C.size_t) unsafe.Pointer {
	memory := C.calloc(1, size)
	m.allocated = append(m.allocated, memory)
	return memory
}

// newArray is an array of count zero values of a C type.
func newArray[T any](m *cMemory, count int) []T {
	var value T
	return unsafe.Slice((*T)(m.allocate(C.size_t(max(count, 1))*C.size_t(unsafe.Sizeof(value)))), count)
}

func (m *cMemory) text(name, value string) (*C.char, error) {
	text, err := newText(name, value)
	if err == nil {
		m.allocated = append(m.allocated, unsafe.Pointer(text))
	}
	return text, err
}

// double, uint64 and the like copy a number that may be left out: null if it is.
func (m *cMemory) double(value *float64) *C.double {
	if value == nil {
		return nil
	}
	number := (*C.double)(m.allocate(C.sizeof_double))
	*number = C.double(*value)
	return number
}

func (m *cMemory) uint64(value *uint64) *C.uint64_t {
	if value == nil {
		return nil
	}
	number := (*C.uint64_t)(m.allocate(C.sizeof_uint64_t))
	*number = C.uint64_t(*value)
	return number
}

func (m *cMemory) uint32(value *uint32) *C.uint32_t {
	if value == nil {
		return nil
	}
	number := (*C.uint32_t)(m.allocate(C.sizeof_uint32_t))
	*number = C.uint32_t(*value)
	return number
}

func (m *cMemory) bool(value *bool) *C.bool {
	if value == nil {
		return nil
	}
	flag := (*C.bool)(m.allocate(C.sizeof_bool))
	*flag = C.bool(*value)
	return flag
}

func (m *cMemory) free() {
	for _, memory := range m.allocated {
		C.free(memory)
	}
}

// newChip has the library make and check a chip. Free it with rfq_twin_chip_free.
func newChip(chip Chip) (*C.RfqTwinChip, error) {
	memory := &cMemory{}
	defer memory.free()
	values, err := memory.chip(chip)
	if err != nil {
		return nil, err
	}
	var made *C.RfqTwinChip
	err = call(func() C.RfqTwinStatus { return C.rfq_twin_chip_new(values, &made) })
	return made, err
}

// newWiring has the library make and check a wiring. Free it with rfq_twin_wiring_free.
func newWiring(wiring Wiring) (*C.RfqTwinWiring, error) {
	memory := &cMemory{}
	defer memory.free()
	values, err := memory.wiring(wiring)
	if err != nil {
		return nil, err
	}
	var made *C.RfqTwinWiring
	err = call(func() C.RfqTwinStatus { return C.rfq_twin_wiring_new(values, &made) })
	return made, err
}

// freeChip and freeWiring are what the tests, which cannot call C, free with.
func freeChip(chip *C.RfqTwinChip) {
	C.rfq_twin_chip_free(chip)
}

func freeWiring(wiring *C.RfqTwinWiring) {
	C.rfq_twin_wiring_free(wiring)
}

// chip lays out the values of a chip, its names in order so that what is refused is the same
// each time.
func (m *cMemory) chip(chip Chip) (*C.RfqTwinChipValues, error) {
	values := (*C.RfqTwinChipValues)(m.allocate(C.sizeof_RfqTwinChipValues))
	transmons := newArray[C.RfqTwinTransmon](m, len(chip.Transmons))
	for index, name := range slices.Sorted(maps.Keys(chip.Transmons)) {
		transmon := chip.Transmons[name]
		var direction C.RfqTwinPhaseDirection
		switch transmon.PhaseDirection {
		case "", PhaseBehind:
			direction = C.RFQ_TWIN_PHASE_BEHIND
		case PhaseAhead:
			direction = C.RFQ_TWIN_PHASE_AHEAD
		default:
			return nil, input.Invalid("the phase_direction of transmon %s is %q, and must be %q or %q",
				name, transmon.PhaseDirection, PhaseAhead, PhaseBehind)
		}
		cName, err := m.text("name", name)
		if err != nil {
			return nil, err
		}
		transmons[index] = C.RfqTwinTransmon{
			name:            cName,
			frequency:       C.double(transmon.Frequency),
			anharmonicity:   C.double(transmon.Anharmonicity),
			rabi_frequency:  C.double(transmon.RabiFrequency),
			t1:              C.double(transmon.T1),
			t2:              C.double(transmon.T2),
			phase_direction: uint32(direction),

			residual_population: C.double(transmon.ResidualPopulation),
			frequency_drift:     C.double(transmon.FrequencyDrift),
		}
	}
	resonators := newArray[C.RfqTwinResonator](m, len(chip.Resonators))
	for index, name := range slices.Sorted(maps.Keys(chip.Resonators)) {
		resonator := chip.Resonators[name]
		cName, err := m.text("name", name)
		if err != nil {
			return nil, err
		}
		resonators[index] = C.RfqTwinResonator{
			name:               cName,
			frequency:          C.double(resonator.Frequency),
			dispersive_shift:   C.double(resonator.DispersiveShift),
			bare_frequency:     C.double(resonator.BareFrequency),
			critical_amplitude: C.double(resonator.CriticalAmplitude),
			internal_quality:   C.double(resonator.InternalQuality),
			coupling_quality:   C.double(resonator.CouplingQuality),
		}
	}
	couplers := newArray[C.RfqTwinCoupler](m, len(chip.Couplers))
	for index, name := range slices.Sorted(maps.Keys(chip.Couplers)) {
		coupler := chip.Couplers[name]
		made := &couplers[index]
		for _, text := range []struct {
			name, value string
			target      **C.char
		}{
			{"name", name, &made.name},
			{"transmons", coupler.Transmons[0], &made.transmons[0]},
			{"transmons", coupler.Transmons[1], &made.transmons[1]},
		} {
			cText, err := m.text(text.name, text.value)
			if err != nil {
				return nil, err
			}
			*text.target = cText
		}
		made.max_frequency = C.double(coupler.MaxFrequency)
		made.asymmetry = C.double(coupler.Asymmetry)
		made.anharmonicity = C.double(coupler.Anharmonicity)
		made.couplings = [2]C.double{C.double(coupler.Couplings[0]), C.double(coupler.Couplings[1])}
		made.direct_coupling = C.double(coupler.DirectCoupling)
		made.t1 = m.double(coupler.T1)
		made.t2 = m.double(coupler.T2)
		made.flux_offset = C.double(coupler.FluxOffset)
		made.flux_per_current = C.double(coupler.FluxPerCurrent)
		made.flux_per_amplitude = C.double(coupler.FluxPerAmplitude)
	}
	values.transmons, values.transmon_count = unsafe.SliceData(transmons), C.size_t(len(transmons))
	values.resonators, values.resonator_count = unsafe.SliceData(resonators), C.size_t(len(resonators))
	values.couplers, values.coupler_count = unsafe.SliceData(couplers), C.size_t(len(couplers))
	values.static_zz = m.bool(chip.StaticZZ)
	values.noise_seed = m.uint64(chip.NoiseSeed)
	values.flux_phase_bins = m.uint32(chip.FluxPhaseBins)
	return values, nil
}

func (m *cMemory) connector(connector Connector) (C.RfqTwinConnector, error) {
	component, err := m.text("component", connector.Component)
	if err != nil {
		return C.RfqTwinConnector{}, err
	}
	return C.RfqTwinConnector{
		component: component,
		slot:      C.uint32_t(connector.Slot),
		index:     C.uint32_t(connector.Index),
		gain:      C.double(connector.Gain),
	}, nil
}

// wiring lays out the values of a wiring, as chip does those of a chip.
func (m *cMemory) wiring(wiring Wiring) (*C.RfqTwinWiringValues, error) {
	values := (*C.RfqTwinWiringValues)(m.allocate(C.sizeof_RfqTwinWiringValues))
	var err error
	drives := newArray[C.RfqTwinDrive](m, len(wiring.Drives))
	for index, transmon := range slices.Sorted(maps.Keys(wiring.Drives)) {
		if drives[index].transmon, err = m.text("transmon", transmon); err != nil {
			return nil, err
		}
		if drives[index].connector, err = m.connector(wiring.Drives[transmon]); err != nil {
			return nil, err
		}
	}
	feedlines := newArray[C.RfqTwinFeedline](m, len(wiring.Feedlines))
	for index, line := range wiring.Feedlines {
		made := &feedlines[index]
		transmons := newArray[*C.char](m, len(line.Transmons))
		for hung, transmon := range line.Transmons {
			if transmons[hung], err = m.text("transmons", transmon); err != nil {
				return nil, err
			}
		}
		made.transmons, made.transmon_count = unsafe.SliceData(transmons), C.size_t(len(transmons))
		if made.source, err = m.connector(line.Source); err != nil {
			return nil, err
		}
		if made.sink, err = m.connector(line.Sink); err != nil {
			return nil, err
		}
		made.noise = C.double(line.Noise)
		made.delay = C.int64_t(line.Delay)
	}
	fluxes := newArray[C.RfqTwinFluxLine](m, len(wiring.Fluxes))
	for index, coupler := range slices.Sorted(maps.Keys(wiring.Fluxes)) {
		line := wiring.Fluxes[coupler]
		if fluxes[index].coupler, err = m.text("coupler", coupler); err != nil {
			return nil, err
		}
		if fluxes[index].port, err = m.connector(line.Port); err != nil {
			return nil, err
		}
		fluxes[index].mixer_frequency = m.double(line.MixerFrequency)
	}
	biases := newArray[C.RfqTwinBiasLine](m, len(wiring.Biases))
	for index, coupler := range slices.Sorted(maps.Keys(wiring.Biases)) {
		line := wiring.Biases[coupler]
		if biases[index].coupler, err = m.text("coupler", coupler); err != nil {
			return nil, err
		}
		if biases[index].component, err = m.text("component", line.Component); err != nil {
			return nil, err
		}
		biases[index].module = C.uint8_t(line.Module)
		biases[index].dac = C.uint8_t(line.Dac)
		biases[index].resistance = m.double(line.Resistance)
	}
	values.drives, values.drive_count = unsafe.SliceData(drives), C.size_t(len(drives))
	values.feedlines, values.feedline_count = unsafe.SliceData(feedlines), C.size_t(len(feedlines))
	values.fluxes, values.flux_count = unsafe.SliceData(fluxes), C.size_t(len(fluxes))
	values.biases, values.bias_count = unsafe.SliceData(biases), C.size_t(len(biases))
	crosstalk := newArray[C.RfqTwinCrosstalk](m, len(wiring.Crosstalk))
	for index, value := range wiring.Crosstalk {
		if crosstalk[index].line, err = m.text("line", value.Line); err != nil {
			return nil, err
		}
		if crosstalk[index].transmon, err = m.text("transmon", value.Transmon); err != nil {
			return nil, err
		}
		crosstalk[index].gain = C.double(value.Gain)
		crosstalk[index].phase = C.double(value.Phase)
	}
	values.crosstalk, values.crosstalk_count = unsafe.SliceData(crosstalk), C.size_t(len(crosstalk))
	synq := newArray[*C.char](m, len(wiring.SYNQ))
	for index, cluster := range wiring.SYNQ {
		if synq[index], err = m.text("synq", cluster); err != nil {
			return nil, err
		}
	}
	values.synq, values.synq_count = unsafe.SliceData(synq), C.size_t(len(synq))
	return values, nil
}

// getChip copies the values of a chip of the library's, which point into it.
func getChip(chip *C.RfqTwinChip) (Chip, error) {
	var values C.RfqTwinChipValues
	if err := call(func() C.RfqTwinStatus { return C.rfq_twin_chip_get_values(chip, &values) }); err != nil {
		return Chip{}, err
	}
	read := Chip{
		Transmons:     map[string]Transmon{},
		Resonators:    map[string]Resonator{},
		Couplers:      map[string]Coupler{},
		StaticZZ:      copyNumber[bool](values.static_zz),
		NoiseSeed:     copyNumber[uint64](values.noise_seed),
		FluxPhaseBins: copyNumber[uint32](values.flux_phase_bins),
	}
	for _, transmon := range unsafe.Slice(values.transmons, values.transmon_count) {
		direction := PhaseBehind
		if transmon.phase_direction == C.RFQ_TWIN_PHASE_AHEAD {
			direction = PhaseAhead
		}
		read.Transmons[C.GoString(transmon.name)] = Transmon{
			Frequency:      float64(transmon.frequency),
			Anharmonicity:  float64(transmon.anharmonicity),
			RabiFrequency:  float64(transmon.rabi_frequency),
			T1:             float64(transmon.t1),
			T2:             float64(transmon.t2),
			PhaseDirection: direction,

			ResidualPopulation: float64(transmon.residual_population),
			FrequencyDrift:     float64(transmon.frequency_drift),
		}
	}
	for _, resonator := range unsafe.Slice(values.resonators, values.resonator_count) {
		read.Resonators[C.GoString(resonator.name)] = Resonator{
			Frequency:         float64(resonator.frequency),
			DispersiveShift:   float64(resonator.dispersive_shift),
			BareFrequency:     float64(resonator.bare_frequency),
			CriticalAmplitude: float64(resonator.critical_amplitude),
			InternalQuality:   float64(resonator.internal_quality),
			CouplingQuality:   float64(resonator.coupling_quality),
		}
	}
	for _, coupler := range unsafe.Slice(values.couplers, values.coupler_count) {
		read.Couplers[C.GoString(coupler.name)] = Coupler{
			Transmons:        [2]string{C.GoString(coupler.transmons[0]), C.GoString(coupler.transmons[1])},
			MaxFrequency:     float64(coupler.max_frequency),
			Asymmetry:        float64(coupler.asymmetry),
			Anharmonicity:    float64(coupler.anharmonicity),
			Couplings:        [2]float64{float64(coupler.couplings[0]), float64(coupler.couplings[1])},
			DirectCoupling:   float64(coupler.direct_coupling),
			T1:               copyNumber[float64](coupler.t1),
			T2:               copyNumber[float64](coupler.t2),
			FluxOffset:       float64(coupler.flux_offset),
			FluxPerCurrent:   float64(coupler.flux_per_current),
			FluxPerAmplitude: float64(coupler.flux_per_amplitude),
		}
	}
	return read, nil
}

func getConnector(connector C.RfqTwinConnector) Connector {
	return Connector{
		Component: C.GoString(connector.component),
		Slot:      uint32(connector.slot),
		Index:     uint32(connector.index),
		Gain:      float64(connector.gain),
	}
}

// getWiring copies the values of a wiring of the library's, which point into it.
func getWiring(wiring *C.RfqTwinWiring) (Wiring, error) {
	var values C.RfqTwinWiringValues
	if err := call(func() C.RfqTwinStatus { return C.rfq_twin_wiring_get_values(wiring, &values) }); err != nil {
		return Wiring{}, err
	}
	read := Wiring{
		Drives:    map[string]Connector{},
		Feedlines: []Feedline{},
		Fluxes:    map[string]FluxLine{},
		Biases:    map[string]BiasLine{},
	}
	for _, drive := range unsafe.Slice(values.drives, values.drive_count) {
		read.Drives[C.GoString(drive.transmon)] = getConnector(drive.connector)
	}
	for _, line := range unsafe.Slice(values.feedlines, values.feedline_count) {
		transmons := []string{}
		for _, transmon := range unsafe.Slice(line.transmons, line.transmon_count) {
			transmons = append(transmons, C.GoString(transmon))
		}
		read.Feedlines = append(read.Feedlines, Feedline{
			Transmons: transmons,
			Source:    getConnector(line.source),
			Sink:      getConnector(line.sink),
			Noise:     float64(line.noise),
			Delay:     int64(line.delay),
		})
	}
	for _, line := range unsafe.Slice(values.fluxes, values.flux_count) {
		read.Fluxes[C.GoString(line.coupler)] = FluxLine{
			Port:           getConnector(line.port),
			MixerFrequency: copyNumber[float64](line.mixer_frequency),
		}
	}
	for _, line := range unsafe.Slice(values.biases, values.bias_count) {
		read.Biases[C.GoString(line.coupler)] = BiasLine{
			Component:  C.GoString(line.component),
			Module:     uint8(line.module),
			Dac:        uint8(line.dac),
			Resistance: copyNumber[float64](line.resistance),
		}
	}
	for _, value := range unsafe.Slice(values.crosstalk, values.crosstalk_count) {
		read.Crosstalk = append(read.Crosstalk, Crosstalk{
			Line:     C.GoString(value.line),
			Transmon: C.GoString(value.transmon),
			Gain:     float64(value.gain),
			Phase:    float64(value.phase),
		})
	}
	for _, cluster := range unsafe.Slice(values.synq, values.synq_count) {
		read.SYNQ = append(read.SYNQ, C.GoString(cluster))
	}
	return read, nil
}

// copyNumber copies what a pointer of the library's points to into Go; nil stays nil. G and T
// are a Go type and the C type of the same size.
func copyNumber[G, T any](value *T) *G {
	if value == nil {
		return nil
	}
	number := *(*G)(unsafe.Pointer(value))
	return &number
}
