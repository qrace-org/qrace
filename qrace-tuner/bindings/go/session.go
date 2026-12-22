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

extern void rfqTunerGoProgress(RfqTunerEvent *event, void *context);

static RfqTunerStatus tune_with_go(const RfqTunerSession *session, const char *target, void *context) {
	return rfq_tuner_tune(session, target, (RfqTunerProgress)rfqTunerGoProgress, context);
}

static RfqTunerStatus run_nodes_with_go(const RfqTunerSession *session, const char *const *nodes, size_t count, void *context) {
	return rfq_tuner_run_nodes(session, nodes, count, (RfqTunerProgress)rfqTunerGoProgress, context);
}
*/
import "C"

import (
	"runtime"
	"runtime/cgo"
	"strings"
	"sync"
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

// Run is a node's run: what it measured, each calibrated element's fits, and why each other one
// is not.
type Run struct {
	Node     string
	Dataset  *Dataset
	Fits     map[string]Fits
	Failures map[string]*Error
}

// Event is whether a node of a tune is starting or has ended.
type Event int

// The events of a tune.
const (
	Started Event = iota
	Finished
)

// String names the event, as in "started".
func (e Event) String() string {
	if e == Started {
		return "started"
	}
	return "finished"
}

// Progress is a node of a tune starting (Started) for its elements, or ending (Finished), when Run
// holds its fits, failures and dataset.
type Progress struct {
	Event    Event
	Node     string
	Elements []string
	Run      *Run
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

// Open checks the configuration, connects to each cluster, and opens a session.
func Open(config Config) (*Session, error) {
	if config.Timeout < 0 || (config.Timeout > 0 && config.Timeout < time.Millisecond) {
		return nil, invalid("the timeout is %v, not from 1 ms", config.Timeout)
	}
	memory := &cMemory{}
	defer memory.free()
	cConfig, err := memory.newConfig(config)
	if err != nil {
		return nil, err
	}
	defer runtime.KeepAlive(config)
	var handle *C.RfqTunerSession
	if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_open(cConfig, &handle) }); err != nil {
		return nil, err
	}
	session := &Session{handle: handle}
	runtime.SetFinalizer(session, (*Session).Close)
	return session, nil
}

// cMemory is what C memory a call is given, freed once the call returns: a C struct may not
// point to Go memory.
type cMemory struct {
	pointers []unsafe.Pointer
}

func (m *cMemory) alloc(size uintptr) unsafe.Pointer {
	if size == 0 {
		size = 1
	}
	pointer := C.calloc(1, C.size_t(size))
	m.pointers = append(m.pointers, pointer)
	return pointer
}

func (m *cMemory) text(text, name string) (*C.char, error) {
	converted, err := toCString(text, name)
	if err != nil {
		return nil, err
	}
	m.pointers = append(m.pointers, unsafe.Pointer(converted))
	return converted, nil
}

// optionalText is text, or null if it is empty.
func (m *cMemory) optionalText(text, name string) (*C.char, error) {
	if text == "" {
		return nil, nil
	}
	return m.text(text, name)
}

// texts is an array of texts, or null if there are none.
func (m *cMemory) texts(texts []string, name string) (**C.char, C.size_t, error) {
	if len(texts) == 0 {
		return nil, 0, nil
	}
	array := unsafe.Slice((**C.char)(m.alloc(uintptr(len(texts))*unsafe.Sizeof((*C.char)(nil)))), len(texts))
	for i, text := range texts {
		converted, err := m.text(text, name)
		if err != nil {
			return nil, 0, err
		}
		array[i] = converted
	}
	return &array[0], C.size_t(len(texts)), nil
}

func (m *cMemory) free() {
	for _, pointer := range m.pointers {
		C.free(pointer)
	}
}

// newConfig is the configuration as the library takes it. The documents' handles stay the
// caller's, who keeps config alive until the library is done with them.
func (m *cMemory) newConfig(config Config) (*C.RfqTunerSessionConfig, error) {
	cConfig := (*C.RfqTunerSessionConfig)(m.alloc(unsafe.Sizeof(C.RfqTunerSessionConfig{})))
	var err error
	if cConfig.qubits, cConfig.qubit_count, err = m.texts(config.Qubits, "a qubit"); err != nil {
		return nil, err
	}
	if cConfig.couplers, cConfig.coupler_count, err = m.texts(config.Couplers, "a coupler"); err != nil {
		return nil, err
	}
	cConfig.device_config = (*C.RfqTunerDeviceConfig)(config.DeviceConfig.pointer())
	cConfig.node_config = (*C.RfqTunerNodeConfig)(config.NodeConfig.pointer())
	cConfig.hardware_config = (*C.RfqTunerHardwareConfig)(config.HardwareConfig.pointer())
	cConfig.spi_config = (*C.RfqTunerSpiConfig)(config.SPIConfig.pointer())
	cConfig.start = (*C.RfqTunerDeviceState)(config.Start.pointer())
	if cConfig.spi_port, err = m.optionalText(config.SPIPort, "the SPI port"); err != nil {
		return nil, err
	}
	if cConfig.output, err = m.optionalText(config.Output, "the output"); err != nil {
		return nil, err
	}
	cConfig.timeout_ms = C.uint64_t(config.Timeout.Milliseconds())
	if len(config.Clusters) > 0 {
		clusters := unsafe.Slice((*C.RfqTunerCluster)(m.alloc(uintptr(len(config.Clusters))*unsafe.Sizeof(C.RfqTunerCluster{}))), len(config.Clusters))
		i := 0
		for name, address := range config.Clusters {
			if clusters[i].name, err = m.text(name, "a cluster's name"); err != nil {
				return nil, err
			}
			if clusters[i].address, err = m.text(address, "a cluster's address"); err != nil {
				return nil, err
			}
			i++
		}
		cConfig.clusters, cConfig.cluster_count = &clusters[0], C.size_t(len(clusters))
	}
	if len(config.DependsOn) > 0 {
		dependencies := unsafe.Slice((*C.RfqTunerDependency)(m.alloc(uintptr(len(config.DependsOn))*unsafe.Sizeof(C.RfqTunerDependency{}))), len(config.DependsOn))
		i := 0
		for node, nodes := range config.DependsOn {
			if dependencies[i].node, err = m.text(node, "a node"); err != nil {
				return nil, err
			}
			if dependencies[i].nodes, dependencies[i].node_count, err = m.texts(nodes, "a node"); err != nil {
				return nil, err
			}
			i++
		}
		cConfig.depends_on, cConfig.depends_on_count = &dependencies[0], C.size_t(len(dependencies))
	}
	return cConfig, nil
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
	var run *C.RfqTunerRun
	if err := call(func() C.RfqTunerStatus { return C.rfq_tuner_run_node(s.handle, name, &run) }); err != nil {
		return nil, err
	}
	defer C.rfq_tuner_run_free(run)
	return toRun(node, run)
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
	memory := &cMemory{}
	defer memory.free()
	names, count, err := memory.texts(nodes, "a node")
	if err != nil {
		return nil, err
	}
	return s.runWithProgress(onProgress, func(context unsafe.Pointer) C.RfqTunerStatus {
		return C.run_nodes_with_go(s.handle, names, count, context)
	})
}

// runWithProgress makes a call that reports progress to onProgress, and gives the runs it reported.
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

// DeviceState returns the device state, which a later session's Config.Start takes.
func (s *Session) DeviceState() (DeviceState, error) {
	end, err := s.begin()
	if err != nil {
		return DeviceState{}, err
	}
	defer end()
	var pointer unsafe.Pointer
	err = call(func() C.RfqTunerStatus {
		return C.rfq_tuner_get_device_state(s.handle, (**C.RfqTunerDeviceState)(unsafe.Pointer(&pointer)))
	})
	if err != nil {
		return DeviceState{}, err
	}
	return newState(hold(deviceStateKind, pointer), nil)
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
	dataset, err := readDataset(datasetPath)
	if err != nil {
		return nil, err
	}
	defer C.rfq_tuner_dataset_free(dataset)
	memory := &cMemory{}
	defer memory.free()
	cNode, err := memory.text(node, "the node")
	if err != nil {
		return nil, err
	}
	cElement, err := memory.text(element, "the element")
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

// tuning is what a tune's progress callback works on.
type tuning struct {
	session    *Session
	onProgress func(Progress)
	runs       []*Run
	err        error
	panicked   any
}

// report reads an event while the library holds it, and tells onProgress.
func (t *tuning) report(event *C.RfqTunerEvent) {
	if t.panicked != nil || t.err != nil {
		return
	}
	progress := Progress{Node: C.GoString(event.node), Elements: toStrings(event.elements, event.element_count)}
	if event.kind == C.RFQ_TUNER_STARTED {
		progress.Event = Started
	} else {
		run, err := toRun(progress.Node, event.run)
		if err != nil {
			t.err = err
			t.session.Stop()
			return
		}
		t.runs = append(t.runs, run)
		progress.Event, progress.Run = Finished, run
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
	closed := invalid("the session is closed")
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
	return toError(status, C.GoString(C.rfq_tuner_last_error_message()))
}

// toError is the error of a status the library gave, and its message.
func toError(status C.RfqTunerStatus, message string) *Error {
	kind := ErrorKind(status)
	if kind < Connection || kind > AnalysisFailed {
		kind = Internal
	}
	return &Error{Kind: kind, Message: message}
}

func takeString(text *C.char) string {
	defer C.rfq_tuner_free_string(text)
	return C.GoString(text)
}

func toCString(text, name string) (*C.char, error) {
	if strings.ContainsRune(text, 0) {
		return nil, invalid("%s holds a zero byte", name)
	}
	return C.CString(text), nil
}
