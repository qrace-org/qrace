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

// RoundTripChip has the library make a chip of a Go one, and reads it back.
func RoundTripChip(chip Chip) (Chip, error) {
	made, err := newChip(chip)
	if err != nil {
		return Chip{}, err
	}
	defer freeChip(made)
	return getChip(made)
}

// RoundTripWiring does the same for a wiring.
func RoundTripWiring(wiring Wiring) (Wiring, error) {
	made, err := newWiring(wiring)
	if err != nil {
		return Wiring{}, err
	}
	defer freeWiring(made)
	return getWiring(made)
}
