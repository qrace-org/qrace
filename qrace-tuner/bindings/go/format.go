// This code is part of rfqontrol-tuner.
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

package tuner

// Format is how the text of a document is written.
type Format int

// The formats of documents. A configuration of tergite-tuner and a device state are TOML or JSON,
// and a hardware configuration of qblox-scheduler JSON or YAML.
const (
	JSON Format = iota
	YAML
	TOML
)

// String names the format, as in "JSON".
func (f Format) String() string {
	switch f {
	case JSON:
		return "JSON"
	case YAML:
		return "YAML"
	case TOML:
		return "TOML"
	default:
		return "unknown"
	}
}
