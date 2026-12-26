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
#include "rfqontrol_tuner.h"
*/
import "C"

import (
	"time"
	"unsafe"
)

// Config is how a session is opened. Its configurations are the library's own types, read and
// checked where they are made; Open checks the rest.
type Config struct {
	// Qubits to tune, numbered from 0 in this order in the device file.
	Qubits []string
	// Couplers to tune; with couplers, SPIConfig and SPIPort are needed.
	Couplers []string
	// DeviceConfig is tergite-tuner's device_config.toml.
	DeviceConfig DeviceConfig
	// NodeConfig is its node_config.toml; the zero value is none.
	NodeConfig NodeConfig
	// HardwareConfig is qblox-scheduler's hardware configuration.
	HardwareConfig HardwareConfig
	// Clusters are each cluster's address, by its name in the hardware configuration.
	Clusters map[string]string
	// SPIConfig is tergite-tuner's spi_config.toml; the zero value is none. It is given with
	// SPIPort.
	SPIConfig SPIConfig
	// SPIPort is the SPI rack's port: a serial port, or socket://HOST:PORT.
	SPIPort string
	// Start is an earlier session's device state; the zero value is none.
	Start DeviceState
	// Output is the run's folder; nothing is written without one.
	Output string
	// Timeout is how long a cluster may take to answer, and to run a program; 60 s if 0.
	Timeout time.Duration
	// DependsOn are the nodes each named node runs after, in place of its own.
	DependsOn map[string][]string
}

// newConfig is the configuration as the library takes it. The documents' handles stay the
// caller's, who keeps config alive until the library is done with them.
func (m *cMemory) newConfig(config Config) (*C.RfqTunerSessionConfig, error) {
	cConfig := (*C.RfqTunerSessionConfig)(m.alloc(unsafe.Sizeof(C.RfqTunerSessionConfig{})))
	var err error
	if cConfig.qubits, cConfig.qubit_count, err = m.copyTexts(config.Qubits, "a qubit"); err != nil {
		return nil, err
	}
	if cConfig.couplers, cConfig.coupler_count, err = m.copyTexts(config.Couplers, "a coupler"); err != nil {
		return nil, err
	}
	cConfig.device_config = (*C.RfqTunerDeviceConfig)(config.DeviceConfig.pointer())
	cConfig.node_config = (*C.RfqTunerNodeConfig)(config.NodeConfig.pointer())
	cConfig.hardware_config = (*C.RfqTunerHardwareConfig)(config.HardwareConfig.pointer())
	cConfig.spi_config = (*C.RfqTunerSpiConfig)(config.SPIConfig.pointer())
	cConfig.start = (*C.RfqTunerDeviceState)(config.Start.pointer())
	if cConfig.spi_port, err = m.copyOptionalText(config.SPIPort, "the SPI port"); err != nil {
		return nil, err
	}
	if cConfig.output, err = m.copyOptionalText(config.Output, "the output"); err != nil {
		return nil, err
	}
	cConfig.timeout_ms = C.uint64_t(config.Timeout.Milliseconds())
	if cConfig.clusters, cConfig.cluster_count, err = m.copyClusters(config.Clusters); err != nil {
		return nil, err
	}
	if cConfig.depends_on, cConfig.depends_on_count, err = m.copyDependencies(config.DependsOn); err != nil {
		return nil, err
	}
	return cConfig, nil
}

// copyClusters is an array of each cluster's name and address, or null if there are none.
func (m *cMemory) copyClusters(addresses map[string]string) (*C.RfqTunerCluster, C.size_t, error) {
	if len(addresses) == 0 {
		return nil, 0, nil
	}
	size := uintptr(len(addresses)) * unsafe.Sizeof(C.RfqTunerCluster{})
	clusters := unsafe.Slice((*C.RfqTunerCluster)(m.alloc(size)), len(addresses))
	i := 0
	for name, address := range addresses {
		var err error
		if clusters[i].name, err = m.copyText(name, "a cluster's name"); err != nil {
			return nil, 0, err
		}
		if clusters[i].address, err = m.copyText(address, "a cluster's address"); err != nil {
			return nil, 0, err
		}
		i++
	}
	return &clusters[0], C.size_t(len(clusters)), nil
}

// copyDependencies is an array of the nodes each node runs after, or null if there are none.
func (m *cMemory) copyDependencies(dependsOn map[string][]string) (*C.RfqTunerDependency, C.size_t, error) {
	if len(dependsOn) == 0 {
		return nil, 0, nil
	}
	size := uintptr(len(dependsOn)) * unsafe.Sizeof(C.RfqTunerDependency{})
	dependencies := unsafe.Slice((*C.RfqTunerDependency)(m.alloc(size)), len(dependsOn))
	i := 0
	for node, nodes := range dependsOn {
		var err error
		if dependencies[i].node, err = m.copyText(node, "a node"); err != nil {
			return nil, 0, err
		}
		if dependencies[i].nodes, dependencies[i].node_count, err = m.copyTexts(nodes, "a node"); err != nil {
			return nil, 0, err
		}
		i++
	}
	return &dependencies[0], C.size_t(len(dependencies)), nil
}
