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
#cgo CFLAGS: -I${SRCDIR}/../../crates/rfqontrol-tuner-ffi/include
#cgo LDFLAGS: -L${SRCDIR}/../../target/release -lrfqontrol_tuner_ffi -Wl,-rpath,${SRCDIR}/../../target/release
#include <pthread.h>
#include <stdlib.h>
#include "rfqontrol_tuner.h"

extern void rfqTunerGoProgress(char *event, void *context);

static RfqTunerStatus tune_with_go(const RfqTunerSession *session, const char *target, void *context) {
	return rfq_tuner_tune(session, target, (RfqTunerProgress)rfqTunerGoProgress, context);
}

static RfqTunerStatus run_nodes_with_go(const RfqTunerSession *session, const char *nodes_json, void *context) {
	return rfq_tuner_run_nodes(session, nodes_json, (RfqTunerProgress)rfqTunerGoProgress, context);
}
*/
import "C"

import (
	"encoding/json"
	"fmt"
	"runtime"
	"runtime/cgo"
	"sort"
	"strings"
	"sync"
	"time"
	"unsafe"
)

// Config is how a session is opened: the fields of the C ABI's session JSON.
type Config struct {
	// Qubits to tune, numbered from 0 in this order in the device file.
	Qubits []string
	// Couplers to tune; with couplers, SPIConfig and SPIPort are needed.
	Couplers []string
	// SPIConfig is the text of tergite-tuner's spi_config.toml.
	SPIConfig string
	// SPIPort is the SPI rack's port: a serial port, or socket://HOST:PORT.
	SPIPort string
	// DeviceConfig is the text of tergite-tuner's device_config.toml.
	DeviceConfig string
	// NodeConfig is the text of its node_config.toml; it may be left empty.
	NodeConfig string
	// HardwareConfig is qblox-scheduler's hardware configuration, as JSON.
	HardwareConfig json.RawMessage
	// Clusters are each cluster's address, by its name in the hardware configuration.
	Clusters map[string]string
	// Start is an earlier run's results.json; it may be left empty.
	Start json.RawMessage
	// Output is the run's folder; nothing is written without one.
	Output string
	// Timeout is how long a cluster may take to answer, and to run a program; 60 s if 0.
	Timeout time.Duration
	// DependsOn are the nodes each named node runs after, in place of its own.
	DependsOn map[string][]string
}

type configJSON struct {
	Qubits         []string            `json:"qubits"`
	Couplers       []string            `json:"couplers,omitempty"`
	SPIConfig      string              `json:"spi_config,omitempty"`
	SPIPort        string              `json:"spi_port,omitempty"`
	DeviceConfig   string              `json:"device_config"`
	NodeConfig     string              `json:"node_config,omitempty"`
	HardwareConfig json.RawMessage     `json:"hardware_config"`
	Clusters       map[string]string   `json:"clusters"`
	Start          json.RawMessage     `json:"start,omitempty"`
	Output         string              `json:"output,omitempty"`
	TimeoutMS      int64               `json:"timeout_ms,omitempty"`
	DependsOn      map[string][]string `json:"depends_on,omitempty"`
}

// Run is a node's run: what it measured, each calibrated element's fits, and why each other one
// is not.
type Run struct {
	Node     string
	Dataset  *Dataset
	Fits     map[string]Fits
	Failures map[string]*Error
}

// Progress is a node of a tune starting (Event is "started") for its elements, or ending
// ("finished"), when Run holds its fits and failures but not yet its dataset.
type Progress struct {
	Event    string
	Node     string
	Elements []string
	Run      *Run
}

// Results are the device state, as tergite-tuner's results.json.
type Results struct {
	// Transmons are each qubit's values, nested by the segments of their names.
	Transmons map[string]map[string]any `json:"transmons"`
	// Couplers are each coupler's values.
	Couplers map[string]map[string]any `json:"couplers"`
	// Statuses are each element's statuses by node: "calibrated" or "not_calibrated".
	Statuses map[string]map[string]string `json:"cs"`
}

// Session is a calibration session: the device state, and the clusters it opened. One call runs
// at a time; a call from another goroutine waits for the one in hand. Stop may be called at any
// time, from any goroutine.
type Session struct {
	// serial is held by a call across its calls into the library, so that no other call comes
	// between them.
	serial sync.Mutex
	// mutex guards the fields below. It is not held while the library runs.
	mutex  sync.Mutex
	handle *C.RfqTunerSession
	// holder is the thread of the call in hand, if holding: a call from it is its progress
	// callback's, which cannot wait for the call that called it back.
	holder  C.pthread_t
	holding bool
	// closing is set by Close from a progress callback: the call in hand closes the session.
	closing bool
}

// Open checks the configurations, connects to each cluster, and opens a session.
func Open(config Config) (*Session, error) {
	if config.Timeout < 0 || (config.Timeout > 0 && config.Timeout < time.Millisecond) {
		return nil, &Error{
			Kind:    InvalidInput,
			Message: fmt.Sprintf("invalid input: the timeout is %v, not from 1 ms", config.Timeout),
		}
	}
	encoded, err := json.Marshal(configJSON{
		Qubits:         orEmpty(config.Qubits),
		Couplers:       config.Couplers,
		SPIConfig:      config.SPIConfig,
		SPIPort:        config.SPIPort,
		DeviceConfig:   config.DeviceConfig,
		NodeConfig:     config.NodeConfig,
		HardwareConfig: config.HardwareConfig,
		Clusters:       config.Clusters,
		Start:          config.Start,
		Output:         config.Output,
		TimeoutMS:      config.Timeout.Milliseconds(),
		DependsOn:      config.DependsOn,
	})
	if err != nil {
		return nil, &Error{Kind: InvalidInput, Message: fmt.Sprintf("invalid input: %v", err)}
	}
	text, err := toCString(string(encoded), "the configuration")
	if err != nil {
		return nil, err
	}
	defer C.free(unsafe.Pointer(text))
	var handle *C.RfqTunerSession
	if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_open(text, &handle) }); err != nil {
		return nil, err
	}
	session := &Session{handle: handle}
	runtime.SetFinalizer(session, (*Session).Close)
	return session, nil
}

// RunNode runs one node for every qubit, or every coupler, calibrated or not.
func (s *Session) RunNode(node string) (*Run, error) {
	end, err := s.begin()
	if err != nil {
		return nil, err
	}
	defer end()
	name, err := toCString(node, "the node")
	if err != nil {
		return nil, err
	}
	defer C.free(unsafe.Pointer(name))
	var text *C.char
	if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_run_node(s.handle, name, &text) }); err != nil {
		return nil, err
	}
	run, err := toRun(node, takeString(text))
	if err != nil {
		return nil, err
	}
	if run.Dataset, err = s.getDataset(node); err != nil {
		return nil, err
	}
	return run, nil
}

// Tune runs target and the nodes it depends on, for each element not yet calibrated for them,
// and returns each node's run in the order they ran: on failure, those that ended before it.
// onProgress, if not nil, is called as each node starts and ends, on the calling goroutine; a
// panic in it stops the tune, and goes on once the tune has stopped.
func (s *Session) Tune(target string, onProgress func(Progress)) ([]*Run, error) {
	name, err := toCString(target, "the target")
	if err != nil {
		return nil, err
	}
	defer C.free(unsafe.Pointer(name))
	return s.runWithProgress(onProgress, func(context unsafe.Pointer) C.RfqTunerStatus {
		return C.tune_with_go(s.handle, name, context)
	})
}

// RunNodes runs nodes in the order given, each for every qubit or coupler, calibrated or not,
// whatever they depend on; a qubit or coupler that fails one is not run for the nodes after it, nor
// a coupler whose qubit fails one. It returns each node's run as Tune does, and onProgress is as
// Tune's.
func (s *Session) RunNodes(nodes []string, onProgress func(Progress)) ([]*Run, error) {
	if nodes == nil {
		nodes = []string{}
	}
	text, err := json.Marshal(nodes)
	if err != nil {
		return nil, &Error{Kind: InvalidInput, Message: fmt.Sprintf("the nodes cannot be written as JSON: %v", err)}
	}
	names, err := toCString(string(text), "the nodes")
	if err != nil {
		return nil, err
	}
	defer C.free(unsafe.Pointer(names))
	return s.runWithProgress(onProgress, func(context unsafe.Pointer) C.RfqTunerStatus {
		return C.run_nodes_with_go(s.handle, names, context)
	})
}

// runWithProgress makes a call that reports progress to onProgress, and gives the runs it reported,
// each with its dataset.
func (s *Session) runWithProgress(onProgress func(Progress), start func(unsafe.Pointer) C.RfqTunerStatus) ([]*Run, error) {
	end, err := s.begin()
	if err != nil {
		return nil, err
	}
	defer end()

	state := &tuning{session: s, onProgress: onProgress}
	handle := cgo.NewHandle(state)
	defer handle.Delete()
	context := C.malloc(C.size_t(unsafe.Sizeof(handle)))
	defer C.free(context)
	*(*cgo.Handle)(context) = handle

	err = call(func() C.RfqTunerStatus { return start(context) })
	if state.panicked != nil {
		panic(state.panicked)
	}
	if state.err != nil {
		err = state.err
	}
	for _, run := range state.runs {
		dataset, datasetErr := s.getDataset(run.Node)
		if datasetErr != nil {
			return state.runs, datasetErr
		}
		run.Dataset = dataset
	}
	return state.runs, err
}

// Stop ends a tune before its next node, and a coupler node, of a tune or of RunNode, before its
// next current: the call then returns an Error of kind Stopped. It may be called from any
// goroutine, and from a progress callback. While neither runs, it does nothing.
func (s *Session) Stop() {
	if s == nil {
		return
	}
	s.mutex.Lock()
	defer s.mutex.Unlock()
	if s.handle != nil {
		C.rfq_tuner_stop(s.handle)
	}
}

// Results returns the device state.
func (s *Session) Results() (*Results, error) {
	text, err := s.getText(func(text **C.char) C.RfqTunerStatus { return C.rfq_tuner_get_results(s.handle, text) })
	if err != nil {
		return nil, err
	}
	results := &Results{}
	if err := json.Unmarshal([]byte(text), results); err != nil {
		return nil, &Error{Kind: Internal, Message: fmt.Sprintf("internal error: the results are not valid: %v", err)}
	}
	return results, nil
}

// ResultsJSON returns the device state as the text of tergite-tuner's results.json, which a
// later session's Config.Start takes.
func (s *Session) ResultsJSON() (string, error) {
	return s.getText(func(text **C.char) C.RfqTunerStatus { return C.rfq_tuner_get_results(s.handle, text) })
}

// DeviceFile returns the device file of the device as calibrated: OpenPulse that a program
// includes as device.inc to run the calibrated gates through rfqontrol.
func (s *Session) DeviceFile() (string, error) {
	return s.getText(func(text **C.char) C.RfqTunerStatus { return C.rfq_tuner_get_device_file(s.handle, text) })
}

// Close closes the session and its connections, once a call in hand returns: Stop ends a tune
// sooner. From a progress callback, it returns at once, and the tune closes the session as it
// returns. Closing twice, or a nil session, does nothing. A session that is not closed is closed
// once nothing refers to it.
func (s *Session) Close() {
	if s == nil {
		return
	}
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	s.mutex.Lock()
	if s.isHolder() {
		s.closing = true
		s.mutex.Unlock()
		return
	}
	s.mutex.Unlock()
	s.serial.Lock()
	defer s.serial.Unlock()
	s.mutex.Lock()
	defer s.mutex.Unlock()
	s.free()
}

// Analyse analyses a recorded dataset, the folder at datasetPath, for one element, with no
// instrument.
func Analyse(node, datasetPath, element string) (Fits, error) {
	texts := make([]*C.char, 3)
	for i, text := range []string{node, datasetPath, element} {
		converted, err := toCString(text, "an argument")
		if err != nil {
			return nil, err
		}
		defer C.free(unsafe.Pointer(converted))
		texts[i] = converted
	}
	var text *C.char
	if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_analyse(texts[0], texts[1], texts[2], &text) }); err != nil {
		return nil, err
	}
	var fits Fits
	if err := json.Unmarshal([]byte(takeString(text)), &fits); err != nil {
		return nil, &Error{Kind: Internal, Message: fmt.Sprintf("internal error: the fits are not valid: %v", err)}
	}
	return fits, nil
}

// ReadDataset reads the dataset recorded in the folder at path, as a session with an output
// writes it.
func ReadDataset(path string) (*Dataset, error) {
	folder, err := toCString(path, "the path")
	if err != nil {
		return nil, err
	}
	defer C.free(unsafe.Pointer(folder))
	var text *C.char
	if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_read_dataset(folder, &text) }); err != nil {
		return nil, err
	}
	return toDataset(takeString(text))
}

// tuning is what a tune's progress callback works on.
type tuning struct {
	session    *Session
	onProgress func(Progress)
	runs       []*Run
	err        error
	panicked   any
}

func (t *tuning) report(text string) {
	if t.panicked != nil || t.err != nil {
		return
	}
	var event struct {
		Event    string          `json:"event"`
		Node     string          `json:"node"`
		Elements []string        `json:"elements"`
		Fits     json.RawMessage `json:"fits"`
	}
	if err := json.Unmarshal([]byte(text), &event); err != nil {
		t.err = &Error{Kind: Internal, Message: fmt.Sprintf("internal error: an event is not valid: %v", err)}
		t.session.Stop()
		return
	}
	progress := Progress{Event: event.Event, Node: event.Node, Elements: event.Elements}
	if event.Event == "finished" {
		run, err := toRun(event.Node, string(event.Fits))
		if err != nil {
			t.err = err
			t.session.Stop()
			return
		}
		t.runs = append(t.runs, run)
		progress.Run = run
		for element := range run.Fits {
			progress.Elements = append(progress.Elements, element)
		}
		for element := range run.Failures {
			progress.Elements = append(progress.Elements, element)
		}
		sort.Strings(progress.Elements)
	}
	if t.onProgress == nil {
		return
	}
	// A panic must not unwind through the library: it is kept, and goes on after the tune.
	defer func() {
		if recovered := recover(); recovered != nil {
			t.panicked = recovered
			t.session.Stop()
		}
	}()
	t.onProgress(progress)
}

func toRun(node, text string) (*Run, error) {
	var fits map[string]struct {
		Fits  Fits `json:"fits"`
		Error *struct {
			Kind    string `json:"kind"`
			Message string `json:"message"`
		} `json:"error"`
	}
	if err := json.Unmarshal([]byte(text), &fits); err != nil {
		return nil, &Error{Kind: Internal, Message: fmt.Sprintf("internal error: the fits are not valid: %v", err)}
	}
	run := &Run{Node: node, Fits: map[string]Fits{}, Failures: map[string]*Error{}}
	for element, result := range fits {
		if result.Error != nil {
			kind, ok := kindsByName[result.Error.Kind]
			if !ok {
				kind = Internal
			}
			run.Failures[element] = &Error{Kind: kind, Message: result.Error.Message}
		} else {
			run.Fits[element] = result.Fits
		}
	}
	return run, nil
}

func (s *Session) getDataset(node string) (*Dataset, error) {
	name, err := toCString(node, "the node")
	if err != nil {
		return nil, err
	}
	defer C.free(unsafe.Pointer(name))
	var text *C.char
	if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_get_dataset(s.handle, name, &text) }); err != nil {
		return nil, err
	}
	return toDataset(takeString(text))
}

func (s *Session) getText(action func(**C.char) C.RfqTunerStatus) (string, error) {
	end, err := s.begin()
	if err != nil {
		return "", err
	}
	defer end()
	var text *C.char
	if err := call(func() C.RfqTunerStatus { return action(&text) }); err != nil {
		return "", err
	}
	return takeString(text), nil
}

// begin starts a call: it waits for the call in hand, and refuses one from that call's progress
// callback, and one on a closed session. end, which the caller defers, ends it.
func (s *Session) begin() (end func(), err error) {
	closed := &Error{Kind: InvalidInput, Message: "invalid input: the session is closed"}
	if s == nil {
		return nil, closed
	}
	// The thread is the call's: its progress callback runs on it, as does each call into the
	// library, whose last error is kept per thread.
	runtime.LockOSThread()
	s.mutex.Lock()
	nested := s.isHolder()
	s.mutex.Unlock()
	if nested {
		runtime.UnlockOSThread()
		return nil, &Error{
			Kind: InvalidInput,
			Message: "invalid input: the session is in a call on this thread, such as a tune whose " +
				"progress called back: call it after the call returns",
		}
	}
	s.serial.Lock()
	s.mutex.Lock()
	if s.handle == nil {
		s.mutex.Unlock()
		s.serial.Unlock()
		runtime.UnlockOSThread()
		return nil, closed
	}
	s.holder, s.holding = C.pthread_self(), true
	s.mutex.Unlock()
	return func() {
		s.mutex.Lock()
		s.holding = false
		if s.closing {
			s.free()
		}
		s.mutex.Unlock()
		s.serial.Unlock()
		runtime.UnlockOSThread()
	}, nil
}

// isHolder reports whether the calling thread is in a call on the session. s.mutex is held.
func (s *Session) isHolder() bool {
	return s.holding && C.pthread_equal(s.holder, C.pthread_self()) != 0
}

// free closes the handle. s.mutex is held.
func (s *Session) free() {
	if s.handle != nil {
		C.rfq_tuner_close(s.handle)
		s.handle = nil
	}
}

// call runs a function of the C ABI and turns its failure into an *Error.
func call(action func() C.RfqTunerStatus) error {
	// The message of a failure is kept per thread, and a goroutine may change threads between
	// two calls into C. A progress callback runs on the thread of its tune.
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()

	status := action()
	if status == C.RFQ_TUNER_OK {
		return nil
	}
	kind := ErrorKind(status)
	if kind < Connection || kind > AnalysisFailed {
		kind = Internal
	}
	return &Error{Kind: kind, Message: C.GoString(C.rfq_tuner_last_error_message())}
}

func takeString(text *C.char) string {
	defer C.rfq_tuner_free_string(text)
	return C.GoString(text)
}

func toCString(text, name string) (*C.char, error) {
	if strings.ContainsRune(text, 0) {
		return nil, &Error{Kind: InvalidInput, Message: fmt.Sprintf("invalid input: %s holds a zero byte", name)}
	}
	return C.CString(text), nil
}

func orEmpty(texts []string) []string {
	if texts == nil {
		return []string{}
	}
	return texts
}
