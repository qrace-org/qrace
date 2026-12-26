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

/*
#include <stdlib.h>
#include "rfqontrol_tuner.h"
*/
import "C"

import "unsafe"

// Analyse analyses a recorded dataset, the folder at datasetPath, for one element, with no
// instrument.
func Analyse(node, datasetPath, element string) (Fits, error) {
	dataset, err := readDataset(datasetPath)
	if err != nil {
		return nil, err
	}
	defer C.rfq_tuner_dataset_free(dataset)
	memory := &cMemory{}
	defer memory.free()
	cNode, err := memory.copyText(node, "the node")
	if err != nil {
		return nil, err
	}
	cElement, err := memory.copyText(element, "the element")
	if err != nil {
		return nil, err
	}
	var fits *C.RfqTunerFits
	if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_analyse(cNode, dataset, cElement, &fits) }); err != nil {
		return nil, err
	}
	defer C.rfq_tuner_fits_free(fits)
	return toFits(fits)
}

// ReadDataset reads the dataset recorded in the folder at path, as a session with an output
// writes it.
func ReadDataset(path string) (*Dataset, error) {
	dataset, err := readDataset(path)
	if err != nil {
		return nil, err
	}
	defer C.rfq_tuner_dataset_free(dataset)
	return toDataset(dataset)
}

// readDataset has the library read a dataset, which the caller frees.
func readDataset(path string) (*C.RfqTunerDataset, error) {
	folder, err := toCString(path, "the path")
	if err != nil {
		return nil, err
	}
	defer C.free(unsafe.Pointer(folder))
	var dataset *C.RfqTunerDataset
	if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_dataset_read(folder, &dataset) }); err != nil {
		return nil, err
	}
	return dataset, nil
}
