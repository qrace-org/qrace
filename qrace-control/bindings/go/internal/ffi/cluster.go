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

package ffi

/*
#include <stdlib.h>
#include "rfqontrol.h"
*/
import "C"

import (
	"runtime"
	"unsafe"
)

// QbloxCluster is an open handle. It is not safe for use by several goroutines at once.
type QbloxCluster struct {
	handle *C.RfqQbloxCluster
}

func QbloxConnect(address string, timeoutMs uint32) (*QbloxCluster, error) {
	cAddress, textErr := newText("address", address)
	if textErr != nil {
		return nil, textErr
	}
	defer C.free(unsafe.Pointer(cAddress))
	cluster := &QbloxCluster{}
	err := call(func() C.RfqStatus {
		return C.rfq_qblox_connect(cAddress, C.uint32_t(timeoutMs), &cluster.handle)
	})
	if err != nil {
		return nil, err
	}
	return cluster, nil
}

// Close frees the handle. Closing twice does nothing.
func (c *QbloxCluster) Close() {
	C.rfq_qblox_close(c.handle)
	c.handle = nil
}

// Identity is a cluster's answer to *IDN?. Serial and FirmwareVersion are empty if it did not
// report them.
type Identity struct {
	Manufacturer, Model, Serial, FirmwareVersion string
	ScpiMajor, ScpiMinor                         uint32
}

func (c *QbloxCluster) GetIdentity() (Identity, error) {
	var identity C.RfqIdentity
	if err := call(func() C.RfqStatus { return C.rfq_qblox_get_identity(c.handle, &identity) }); err != nil {
		return Identity{}, err
	}
	return Identity{
		Manufacturer:    C.GoString(identity.manufacturer),
		Model:           C.GoString(identity.model),
		Serial:          getString(identity.serial),
		FirmwareVersion: getString(identity.firmware_version),
		ScpiMajor:       uint32(identity.scpi_major),
		ScpiMinor:       uint32(identity.scpi_minor),
	}, nil
}

// Module is a module in one of a cluster's slots.
type Module struct {
	Slot  uint32
	Model string
	IsRF  bool
}

func (c *QbloxCluster) GetModules() ([]Module, error) {
	var count C.size_t
	if err := call(func() C.RfqStatus { return C.rfq_qblox_get_module_count(c.handle, &count) }); err != nil {
		return nil, err
	}
	modules := make([]Module, count)
	for index := range modules {
		var module C.RfqModule
		err := call(func() C.RfqStatus { return C.rfq_qblox_get_module(c.handle, C.size_t(index), &module) })
		if err != nil {
			return nil, err
		}
		modules[index] = Module{Slot: uint32(module.slot), Model: C.GoString(module.model), IsRF: bool(module.is_rf)}
	}
	return modules, nil
}

func (c *QbloxCluster) CheckErrorQueue() error {
	return call(func() C.RfqStatus { return C.rfq_qblox_check_error_queue(c.handle) })
}

func (c *QbloxCluster) SetReferenceSource(isInternal bool) error {
	return call(func() C.RfqStatus {
		return C.rfq_qblox_set_reference_source(c.handle, C.bool(isInternal))
	})
}

func (c *QbloxCluster) ArmSequencer(slot, sequencer uint32) error {
	return call(func() C.RfqStatus {
		return C.rfq_qblox_arm_sequencer(c.handle, C.uint32_t(slot), C.uint32_t(sequencer))
	})
}

func (c *QbloxCluster) StartSequencer(slot, sequencer uint32) error {
	return call(func() C.RfqStatus {
		return C.rfq_qblox_start_sequencer(c.handle, C.uint32_t(slot), C.uint32_t(sequencer))
	})
}

func (c *QbloxCluster) StopSequencer(slot, sequencer uint32) error {
	return call(func() C.RfqStatus {
		return C.rfq_qblox_stop_sequencer(c.handle, C.uint32_t(slot), C.uint32_t(sequencer))
	})
}

func (c *QbloxCluster) StartAllSequencers() error {
	return call(func() C.RfqStatus { return C.rfq_qblox_start_all_sequencers(c.handle) })
}

func (c *QbloxCluster) StopAllSequencers() error {
	return call(func() C.RfqStatus { return C.rfq_qblox_stop_all_sequencers(c.handle) })
}

// statuses and states are the names of the library's enums, as a cluster writes them.
var (
	statuses = map[C.RfqSequencerStatuses]string{
		C.RFQ_SEQUENCER_STATUS_OKAY:    "OKAY",
		C.RFQ_SEQUENCER_STATUS_WARNING: "WARNING",
		C.RFQ_SEQUENCER_STATUS_ERROR:   "ERROR",
	}
	states = map[C.RfqSequencerStates]string{
		C.RFQ_SEQUENCER_STATE_IDLE:       "IDLE",
		C.RFQ_SEQUENCER_STATE_ARMED:      "ARMED",
		C.RFQ_SEQUENCER_STATE_RUNNING:    "RUNNING",
		C.RFQ_SEQUENCER_STATE_Q1_STOPPED: "Q1_STOPPED",
		C.RFQ_SEQUENCER_STATE_STOPPED:    "STOPPED",
	}
)

// SequencerStatus is a sequencer's status, copied out of the library.
type SequencerStatus struct {
	Status, State                  string
	ExitCode                       int32
	InfoFlags, WarnFlags, ErrFlags []string
	Log                            string
}

func (c *QbloxCluster) GetSequencerStatus(slot, sequencer uint32) (SequencerStatus, error) {
	return getStatus(func(report **C.RfqSequencerReport) C.RfqStatus {
		return C.rfq_qblox_get_sequencer_status(c.handle, C.uint32_t(slot), C.uint32_t(sequencer), report)
	})
}

func (c *QbloxCluster) WaitForSequencer(slot, sequencer, timeoutMs uint32) (SequencerStatus, error) {
	return getStatus(func(report **C.RfqSequencerReport) C.RfqStatus {
		return C.rfq_qblox_wait_for_sequencer(
			c.handle, C.uint32_t(slot), C.uint32_t(sequencer), C.uint32_t(timeoutMs), report)
	})
}

func (c *QbloxCluster) Prepare(instructions Document[ClusterInstructions]) error {
	return c.runInstructions(instructions, func(cluster *C.RfqQbloxCluster, i *C.RfqClusterInstructions) C.RfqStatus {
		return C.rfq_qblox_prepare(cluster, i)
	})
}

func (c *QbloxCluster) Start(instructions Document[ClusterInstructions]) error {
	return c.runInstructions(instructions, func(cluster *C.RfqQbloxCluster, i *C.RfqClusterInstructions) C.RfqStatus {
		return C.rfq_qblox_start(cluster, i)
	})
}

func (c *QbloxCluster) Arm(instructions Document[ClusterInstructions]) error {
	return c.runInstructions(instructions, func(cluster *C.RfqQbloxCluster, i *C.RfqClusterInstructions) C.RfqStatus {
		return C.rfq_qblox_arm(cluster, i)
	})
}

func (c *QbloxCluster) WaitDone(instructions Document[ClusterInstructions], timeoutMs uint32) error {
	return c.runInstructions(instructions, func(cluster *C.RfqQbloxCluster, i *C.RfqClusterInstructions) C.RfqStatus {
		return C.rfq_qblox_wait_done(cluster, i, C.uint32_t(timeoutMs))
	})
}

// getStatus runs a call that writes a sequencer's report, reads it and frees it.
func getStatus(action func(report **C.RfqSequencerReport) C.RfqStatus) (SequencerStatus, error) {
	var report *C.RfqSequencerReport
	if err := call(func() C.RfqStatus { return action(&report) }); err != nil {
		return SequencerStatus{}, err
	}
	defer C.rfq_sequencer_report_free(report)
	var status C.RfqSequencerStatus
	if err := call(func() C.RfqStatus { return C.rfq_sequencer_report_get(report, &status) }); err != nil {
		return SequencerStatus{}, err
	}
	return SequencerStatus{
		Status:    statuses[C.RfqSequencerStatuses(status.status)],
		State:     states[C.RfqSequencerStates(status.state)],
		ExitCode:  int32(status.exit_code),
		InfoFlags: getStrings(status.info_flags, status.info_flag_count),
		WarnFlags: getStrings(status.warn_flags, status.warn_flag_count),
		ErrFlags:  getStrings(status.err_flags, status.err_flag_count),
		Log:       C.GoString(status.log),
	}, nil
}

// runInstructions runs a call of the cluster that takes a cluster's instructions.
func (c *QbloxCluster) runInstructions(
	instructions Document[ClusterInstructions],
	action func(cluster *C.RfqQbloxCluster, instructions *C.RfqClusterInstructions) C.RfqStatus,
) error {
	h, err := instructions.get()
	if err != nil {
		return err
	}
	defer runtime.KeepAlive(h)
	return call(func() C.RfqStatus { return action(c.handle, (*C.RfqClusterInstructions)(h.pointer)) })
}
