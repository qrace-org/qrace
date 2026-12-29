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

// Command backend is a minimal quantum backend: it calibrates a chip, and runs OpenQASM 3 programs
// sent to it over HTTP.
//
//	backend CHIP_FOLDER [PORT] [CLUSTER_ADDRESS SPI_PORT]
//
// Without the address of a cluster and the port of the SPI rack that biases the coupler, it starts a twin of the chip.
package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"log"
	"math/cmplx"
	"net/http"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"sync"
	"time"

	"github.com/qrace-org/qrace/qrace-control/bindings/go/qasm"
	"github.com/qrace-org/qrace/qrace-control/bindings/go/qblox"
	"github.com/qrace-org/qrace/qrace-control/bindings/go/schedule"
	tuner "github.com/qrace-org/qrace/qrace-tuner/bindings/go"
	"github.com/qrace-org/qrace/qrace-tuner/bindings/go/twin"
)

const (
	clusterName  = "cluster0"
	lastNode     = "cz_local_phases"
	readoutShots = 200
	timeout      = 10 * time.Second
	queueLength  = 1000
	header       = `OPENQASM 3; defcalgrammar "openpulse"; include "device.inc";`
	readZeros    = header + "bit[2] c; reset $0; reset $1; c[0] = measure $0; c[1] = measure $1;"
	readOnes     = header + "bit[2] c; reset $0; reset $1; x $0; x $1; c[0] = measure $0; c[1] = measure $1;"
)

var (
	qubits   = []string{"q06", "q07"}
	couplers = []string{"q06_q07"}
)

var errUnmeasured = errors.New("a program must measure each bit of c")

// main serves the chip that the command line names.
func main() {
	if err := run(os.Args[1:]); err != nil {
		log.Fatal(err)
	}
}

// run serves the chip that the arguments name, until it fails.
func run(arguments []string) error {
	if len(arguments) == 0 || len(arguments) == 3 {
		return errors.New("usage: backend CHIP_FOLDER [PORT] [CLUSTER_ADDRESS SPI_PORT]")
	}
	folder, port, address, spiPort := arguments[0], "8000", "", ""
	if len(arguments) > 1 {
		port = arguments[1]
	}
	if len(arguments) > 3 {
		address, spiPort = arguments[2], arguments[3]
	} else {
		started, err := startTwin(folder)
		if err != nil {
			return err
		}
		defer started.Stop()
		addresses, err := started.Addresses()
		if err != nil {
			return err
		}
		address, spiPort = addresses.Cluster, addresses.Racks["spi"]
	}
	device, err := newDevice(folder, address, spiPort)
	if err != nil {
		return err
	}
	fmt.Println("listening on http://localhost:" + port)
	return http.ListenAndServe("localhost:"+port, newBackend(device).routes())
}

// startTwin starts a twin of the chip.
func startTwin(folder string) (*twin.Twin, error) {
	chip, err := twin.ReadChip(filepath.Join(folder, "chip.toml"))
	if err != nil {
		return nil, err
	}
	wiring, err := twin.ReadWiring(filepath.Join(folder, "wiring.toml"))
	if err != nil {
		return nil, err
	}
	return twin.Start(chip, wiring, twin.Options{Cluster: clusterName})
}

// job is a program that was sent, and what it has come to.
type job struct {
	ID     int            `json:"job_id"`
	Status string         `json:"status"`
	Counts map[string]int `json:"counts,omitempty"`
	Error  string         `json:"error,omitempty"`
}

// backend has the jobs, and one worker that does them in turn, as the chip does one thing at a time.
type backend struct {
	device *device
	tasks  chan func()

	mutex      sync.Mutex // for the fields below
	jobs       []job
	properties json.RawMessage
}

// newBackend calibrates the device before any job.
func newBackend(device *device) *backend {
	b := &backend{device: device, tasks: make(chan func(), queueLength), properties: json.RawMessage("{}")}
	b.tasks <- b.calibrate
	go func() {
		for task := range b.tasks {
			task()
		}
	}()
	return b
}

// routes says what answers each request.
func (b *backend) routes() http.Handler {
	routes := http.NewServeMux()
	routes.HandleFunc("GET /health", func(w http.ResponseWriter, _ *http.Request) {
		reply(w, http.StatusOK, map[string]string{"status": "ok"})
	})
	routes.HandleFunc("GET /dynamic-properties", func(w http.ResponseWriter, _ *http.Request) {
		b.mutex.Lock()
		defer b.mutex.Unlock()
		reply(w, http.StatusOK, b.properties)
	})
	routes.HandleFunc("POST /recalibration/init", func(w http.ResponseWriter, _ *http.Request) {
		b.tasks <- b.calibrate
		reply(w, http.StatusAccepted, map[string]string{"status": "pending"})
	})
	routes.HandleFunc("POST /jobs", b.takeJob)
	routes.HandleFunc("GET /jobs/{id}", b.showJob)
	routes.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
		replyError(w, http.StatusNotFound, "there is no "+r.URL.Path)
	})
	return routes
}

// takeJob puts a program in the queue.
func (b *backend) takeJob(w http.ResponseWriter, r *http.Request) {
	program, err := io.ReadAll(r.Body)
	if err != nil {
		replyError(w, http.StatusBadRequest, err.Error())
		return
	}
	text := "1000"
	if query := r.URL.Query(); query.Has("shots") {
		text = query.Get("shots")
	}
	shots, err := strconv.ParseUint(text, 10, 32)
	if err != nil {
		replyError(w, http.StatusBadRequest, "shots is no number: "+text)
		return
	}
	b.mutex.Lock()
	added := job{ID: len(b.jobs), Status: "pending"}
	b.jobs = append(b.jobs, added)
	b.mutex.Unlock()
	b.tasks <- func() { b.runJob(added.ID, string(program), uint32(shots)) }
	reply(w, http.StatusCreated, added)
}

// showJob answers with what a job has come to.
func (b *backend) showJob(w http.ResponseWriter, r *http.Request) {
	id, err := strconv.Atoi(r.PathValue("id"))
	b.mutex.Lock()
	defer b.mutex.Unlock()
	if err != nil || id < 0 || id >= len(b.jobs) {
		replyError(w, http.StatusNotFound, "there is no job "+r.PathValue("id"))
		return
	}
	reply(w, http.StatusOK, b.jobs[id])
}

// calibrate calibrates the device, or says why it could not.
func (b *backend) calibrate() {
	properties, err := b.device.calibrate()
	if err != nil {
		log.Print("a calibration failed: ", err)
		return
	}
	b.mutex.Lock()
	defer b.mutex.Unlock()
	b.properties = properties
}

// runJob runs a job's program, and keeps its counts, or why it has none.
func (b *backend) runJob(id int, program string, shots uint32) {
	b.setJob(job{ID: id, Status: "executing"})
	results, err := b.device.run(program, shots)
	if err != nil {
		b.setJob(job{ID: id, Status: "failed", Error: err.Error()})
		return
	}
	b.setJob(job{ID: id, Status: "successful", Counts: countBits(results)})
}

// setJob says what a job has come to.
func (b *backend) setJob(changed job) {
	b.mutex.Lock()
	defer b.mutex.Unlock()
	b.jobs[changed.ID] = changed
}

// device is the chip: its calibrations, as OpenPulse, and the cluster that plays them.
type device struct {
	tunerConfig  tuner.Config
	empty        schedule.DeviceConfig
	hardware     qblox.HardwareConfig
	calibrations string
}

// newDevice reads what is known of the chip before it is calibrated.
func newDevice(folder, address, spiPort string) (*device, error) {
	deviceConfig, err := tuner.ReadDeviceConfig(filepath.Join(folder, "device_config.toml"))
	if err != nil {
		return nil, err
	}
	nodeConfig, err := tuner.ReadNodeConfig(filepath.Join(folder, "node_config.toml"))
	if err != nil {
		return nil, err
	}
	spiConfig, err := tuner.ReadSPIConfig(filepath.Join(folder, "spi_config.toml"))
	if err != nil {
		return nil, err
	}
	tunerHardware, err := tuner.ReadHardwareConfig(filepath.Join(folder, "hardware.json"))
	if err != nil {
		return nil, err
	}
	hardware, err := qblox.ReadHardwareConfig(filepath.Join(folder, "hardware.json"))
	if err != nil {
		return nil, err
	}
	empty, err := schedule.NewDeviceConfig("chip", schedule.ASAP)
	if err != nil {
		return nil, err
	}
	config := tuner.Config{
		Qubits:         qubits,
		Couplers:       couplers,
		DeviceConfig:   deviceConfig,
		NodeConfig:     nodeConfig,
		SPIConfig:      spiConfig,
		SPIPort:        spiPort,
		HardwareConfig: tunerHardware,
		Clusters:       map[string]string{clusterName: address},
	}
	return &device{tunerConfig: config, empty: empty, hardware: hardware}, nil
}

// calibrate tunes the qubits and their CZ, then the readout that tells a 0 from a 1. It returns what the tuner
// found, as JSON.
func (d *device) calibrate() (json.RawMessage, error) {
	session, err := tuner.Open(d.tunerConfig)
	if err != nil {
		return nil, err
	}
	defer session.Close()
	if _, err := session.Tune(lastNode, nil); err != nil {
		return nil, err
	}
	if d.calibrations, err = session.DeviceFile(); err != nil {
		return nil, err
	}
	state, err := session.DeviceState()
	if err != nil {
		return nil, err
	}
	if err := d.calibrateReadout(); err != nil {
		return nil, err
	}
	return json.Marshal(state)
}

// calibrateReadout has each `measure` give a bit, by the line halfway between the points of 0 and of 1.
func (d *device) calibrateReadout() error {
	zeros, err := d.run(readZeros, readoutShots)
	if err != nil {
		return err
	}
	ones, err := d.run(readOnes, readoutShots)
	if err != nil {
		return err
	}
	for index := range qubits {
		zero, one := getMean(zeros[index].IQ), getMean(ones[index].IQ)
		rotation := -cmplx.Phase(one - zero)
		threshold := real((zero + one) / 2 * cmplx.Rect(1, rotation))
		d.setThreshold(index, rotation, threshold)
	}
	return nil
}

// setThreshold has a qubit's readout turned, and compared with a threshold, by the cluster itself.
func (d *device) setThreshold(qubit int, rotation, threshold float64) {
	capture := regexp.MustCompile(fmt.Sprintf(`capture_v1\((q%d_acquire, \w+)\)`, qubit))
	thresholded := fmt.Sprintf("capture_v2($1, %v, %v)", rotation, threshold)
	d.calibrations = capture.ReplaceAllString(d.calibrations, thresholded)
}

// run runs a program, and returns what it measured into each bit of its register `c`.
func (d *device) run(program string, shots uint32) ([]qblox.AcquisitionResult, error) {
	options := qasm.Options{Includes: map[string]string{"device.inc": d.calibrations}}
	compiled, err := qblox.CompileProgramWith(program, d.empty, d.hardware, shots, options)
	if err != nil {
		return nil, err
	}
	results, err := d.play(compiled.Clusters[clusterName])
	if err != nil {
		return nil, err
	}
	if len(results) == 0 {
		return nil, errUnmeasured
	}
	bits := make([]qblox.AcquisitionResult, len(results))
	for index := range bits {
		bit, isMeasured := results[fmt.Sprintf("c[%d]", index)]
		if !isMeasured {
			return nil, errUnmeasured
		}
		bits[index] = bit
	}
	return bits, nil
}

// play has the cluster play instructions, and returns what each label measured.
func (d *device) play(instructions qblox.ClusterInstructions) (map[string]qblox.AcquisitionResult, error) {
	cluster, err := qblox.Connect(d.tunerConfig.Clusters[clusterName], timeout)
	if err != nil {
		return nil, err
	}
	defer cluster.Close()
	if err := cluster.Prepare(instructions); err != nil {
		return nil, err
	}
	if err := cluster.Start(instructions); err != nil {
		return nil, err
	}
	if err := cluster.WaitDone(instructions, timeout); err != nil {
		return nil, err
	}
	return cluster.GetResults(instructions)
}

// getMean returns the middle of the points of all shots.
func getMean(points []complex128) complex128 {
	var sum complex128
	for _, point := range points {
		sum += point
	}
	return sum / complex(float64(len(points)), 0)
}

// countBits counts the shots of each outcome. Bit 0 is the last character, as in Qiskit.
func countBits(results []qblox.AcquisitionResult) map[string]int {
	counts := map[string]int{}
	for shot := range results[0].Thresholded {
		outcome := ""
		for _, result := range results {
			outcome = strconv.Itoa(int(result.Thresholded[shot])) + outcome
		}
		counts[outcome]++
	}
	return counts
}

// reply sends a value as JSON.
func reply(w http.ResponseWriter, status int, value any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	if err := json.NewEncoder(w).Encode(value); err != nil {
		log.Print(err)
	}
}

// replyError says why a request is refused.
func replyError(w http.ResponseWriter, status int, message string) {
	reply(w, status, map[string]string{"error": message})
}
