/*
 * This code is part of rfqontrol-tuner.
 *
 * (C) Copyright Chalmers Next Labs 2026
 *
 * This code is licensed under the Apache License, Version 2.0. You may
 * obtain a copy of this license in the LICENSE file in the root directory
 * of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
 *
 * Any modifications or derivative works of this code must retain this
 * copyright notice, and modified files need to carry a notice indicating
 * that they have been altered from the originals.
 */

/* Generated from the Rust source by cbindgen. Do not edit: see CONTRIBUTING.md. */

#ifndef RFQONTROL_TUNER_H
#define RFQONTROL_TUNER_H

#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#ifndef RFQ_FORMAT_DEFINED
#define RFQ_FORMAT_DEFINED
/* How the text of a document is written. Defined alike in rfqontrol.h and rfqontrol_twin.h. */
typedef enum RfqFormat {
  RFQ_FORMAT_JSON = 0,
  RFQ_FORMAT_YAML = 1,
  RFQ_FORMAT_TOML = 2,
} RfqFormat;
#endif

// What a function did: `RFQ_TUNER_OK`, or why it failed, which `rfq_tuner_last_error_message` says.
enum RfqTunerStatus
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : int32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  RFQ_TUNER_OK = 0,
  // An instrument could not be reached, or the connection broke.
  RFQ_TUNER_CONNECTION_ERROR = 1,
  // An instrument did not answer in time.
  RFQ_TUNER_TIMEOUT = 2,
  // An instrument answered with something its protocol does not allow.
  RFQ_TUNER_PROTOCOL_ERROR = 3,
  // An instrument reported an error of its own.
  RFQ_TUNER_INSTRUMENT_ERROR = 4,
  // An instrument, or something asked of it, is not supported.
  RFQ_TUNER_UNSUPPORTED = 5,
  // The caller passed a value that cannot be used.
  RFQ_TUNER_INVALID_INPUT = 6,
  // A fault in rfqontrol-tuner itself.
  RFQ_TUNER_INTERNAL_ERROR = 7,
  // The caller stopped what was being done before it was done.
  RFQ_TUNER_STOPPED = 8,
  // A file could not be read or written.
  RFQ_TUNER_IO_ERROR = 9,
  // An analysis could not find what it looks for.
  RFQ_TUNER_ANALYSIS_FAILED = 10,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum RfqTunerStatus RfqTunerStatus;
#else
typedef int32_t RfqTunerStatus;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// Whether a node of a tune is starting or has ended.
typedef enum RfqTunerEventKind {
  RFQ_TUNER_STARTED = 0,
  RFQ_TUNER_FINISHED = 1,
} RfqTunerEventKind;

#if defined(RFQ_TUNER_TWIN)
// The type of a module of a twin's cluster.
typedef enum RfqTunerModuleType {
#if defined(RFQ_TUNER_TWIN)
  RFQ_TUNER_QCM = 0,
#endif
#if defined(RFQ_TUNER_TWIN)
  RFQ_TUNER_QCM_RF = 1,
#endif
#if defined(RFQ_TUNER_TWIN)
  RFQ_TUNER_QRM = 2,
#endif
#if defined(RFQ_TUNER_TWIN)
  RFQ_TUNER_QRM_RF = 3,
#endif
#if defined(RFQ_TUNER_TWIN)
  RFQ_TUNER_QTM = 4,
#endif
} RfqTunerModuleType;
#endif

// What a node measured: its axes and variables by name, and what it was run with.
typedef struct RfqTunerDataset RfqTunerDataset;

// tergite-tuner's `device_config.toml`, checked.
typedef struct RfqTunerDeviceConfig RfqTunerDeviceConfig;

// The device state, as tergite-tuner's `results.json`: each element's values, and its status per node.
typedef struct RfqTunerDeviceState RfqTunerDeviceState;

// The values an analysis found of one element, by name.
typedef struct RfqTunerFits RfqTunerFits;

// A qblox-scheduler hardware configuration, checked as rfqontrol checks it.
typedef struct RfqTunerHardwareConfig RfqTunerHardwareConfig;

// tergite-tuner's `node_config.toml`, checked.
typedef struct RfqTunerNodeConfig RfqTunerNodeConfig;

// What a node found of each element, and what it measured, from `rfq_tuner_run_node` or a tune's progress.
typedef struct RfqTunerRun RfqTunerRun;

// A calibration session: the device state, and the clusters it opened.
typedef struct RfqTunerSession RfqTunerSession;

// tergite-tuner's `spi_config.toml`, checked.
typedef struct RfqTunerSpiConfig RfqTunerSpiConfig;

#if defined(RFQ_TUNER_TWIN)
// A running twin.
typedef struct RfqTunerTwin RfqTunerTwin;
#endif

#if defined(RFQ_TUNER_TWIN)
// A chip of the twin, checked: each value in its range, and its names matching.
typedef struct RfqTunerTwinChip RfqTunerTwinChip;
#endif

#if defined(RFQ_TUNER_TWIN)
// How the twin's instruments are wired to a chip, checked as far as it can be without the chip and the
// cluster, which starting a twin checks.
typedef struct RfqTunerTwinWiring RfqTunerTwinWiring;
#endif

// A cluster of the hardware configuration, by its name there, and its address, `HOST` or `HOST:PORT`.
typedef struct RfqTunerCluster {
  const char *name;
  const char *address;
} RfqTunerCluster;

// The nodes a node runs after, in place of those it runs after in the graph.
typedef struct RfqTunerDependency {
  const char *node;
  const char *const *nodes;
  size_t node_count;
} RfqTunerDependency;

// What a session is opened with. A null pointer, with a count of 0, or a timeout of 0 leaves a field out;
// `qubits`, `device_config`, `hardware_config` and `clusters` are needed. The handles are copied: they may
// be freed once `rfq_tuner_open` returns.
typedef struct RfqTunerSessionConfig {
  // The qubits to tune, numbered from 0 in this order in the device file.
  const char *const *qubits;
  size_t qubit_count;
  // The couplers to tune, each of two of the qubits; with couplers, `spi_config` and `spi_port` are
  // needed.
  const char *const *couplers;
  size_t coupler_count;
  const struct RfqTunerDeviceConfig *device_config;
  const struct RfqTunerNodeConfig *node_config;
  const struct RfqTunerHardwareConfig *hardware_config;
  // The address of each cluster of the hardware configuration.
  const struct RfqTunerCluster *clusters;
  size_t cluster_count;
  const struct RfqTunerSpiConfig *spi_config;
  // The SPI rack's serial port, or `socket://HOST:PORT`; given with `spi_config`.
  const char *spi_port;
  // An earlier run's device state, laid over the device configuration.
  const struct RfqTunerDeviceState *start;
  // The run's folder; nothing is written without one.
  const char *output;
  // How long a cluster may take to answer, and to run a program beyond how long it plays: 60,000 if 0.
  uint64_t timeout_ms;
  const struct RfqTunerDependency *depends_on;
  size_t depends_on_count;
} RfqTunerSessionConfig;

// A node of a tune starting, for its elements, or ending, with its run. Its pointers are valid during the
// call it is passed to.
typedef struct RfqTunerEvent {
  enum RfqTunerEventKind kind;
  const char *node;
  // The qubits or couplers the node runs for, or ran for.
  const char *const *elements;
  size_t element_count;
  // What the node found and measured, once it has ended; null as it starts.
  const struct RfqTunerRun *run;
} RfqTunerEvent;

// Told, with `context`, as each node of a tune starts and ends.
typedef void (*RfqTunerProgress)(const struct RfqTunerEvent *event, void *context);

// One element of a run: `RFQ_TUNER_OK` with its `fits`, or the status and the `message` of why it is not
// calibrated, with `fits` null. Its pointers are valid until the run is freed.
typedef struct RfqTunerOutcome {
  const char *element;
  RfqTunerStatus status;
  const char *message;
  const struct RfqTunerFits *fits;
} RfqTunerOutcome;

// A value an analysis found, with its standard error if the fit gives one. `name` is valid until what holds
// it is freed.
typedef struct RfqTunerFit {
  const char *name;
  double value;
  // The standard error, if `has_error`.
  double error;
  bool has_error;
} RfqTunerFit;

// What a sweep steps through. Its pointers are valid until what holds the dataset is freed.
typedef struct RfqTunerAxis {
  const char *name;
  const double *values;
  size_t length;
  // Its attributes, a JSON object.
  const char *attributes;
} RfqTunerAxis;

// What was measured over the axes it names, in C order, the last axis varying fastest: `length` is the
// product of their lengths. `imaginary` is null for a real variable. Its pointers are valid until what
// holds the dataset is freed.
typedef struct RfqTunerVariable {
  const char *name;
  const char *const *axes;
  size_t axis_count;
  const double *real;
  const double *imaginary;
  size_t length;
  // Its attributes, a JSON object.
  const char *attributes;
} RfqTunerVariable;

#if defined(RFQ_TUNER_TWIN)
// A module of a twin's cluster, in a slot.
typedef struct RfqTunerModule {
  uint32_t slot;
  enum RfqTunerModuleType module_type;
} RfqTunerModule;
#endif

#if defined(RFQ_TUNER_TWIN)
// How a twin is started. Zeros and nulls are the defaults.
typedef struct RfqTunerTwinOptions {
  // The name the wiring gives the cluster; `cluster` if null.
  const char *cluster;
  // The cluster's local port; 0 picks a free one.
  uint16_t port;
  // What the noise starts from, in place of the chip's `noise_seed`; the chip's if null.
  const uint64_t *seed;
  // `module_count` modules, each in a slot the wiring would give another module. Each other slot the
  // wiring names gets the module it needs.
  const struct RfqTunerModule *modules;
  size_t module_count;
  // The answer to `*IDN?`; that of a cluster if null.
  const char *idn;
} RfqTunerTwinOptions;
#endif

#if defined(RFQ_TUNER_TWIN)
// An SPI rack of a twin, by the name the wiring gives it, and its port, `socket://HOST:PORT`.
typedef struct RfqTunerRack {
  const char *name;
  const char *port;
} RfqTunerRack;
#endif

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

// The reason the calling thread's last call failed. It is never null, and the library owns it: do not free
// it. It is valid until the thread next calls the library, and a call that succeeds leaves it as it was.
const char *rfq_tuner_last_error_message(void);

// Frees a string the library returned. Null is ignored.
//
// # Safety
//
// `text` is null, or a string an output of this library returned that is not yet freed.
void rfq_tuner_free_string(char *text);

// Opens a session, connecting to each cluster, and to the SPI rack with couplers. The session is the
// caller's, to close with `rfq_tuner_close`.
//
// # Safety
//
// `config` points to a configuration whose strings are null or zero-terminated, whose arrays hold as many
// items as their counts say, and whose handles are null or live handles of their types; `session` can be
// written to.
RfqTunerStatus rfq_tuner_open(const struct RfqTunerSessionConfig *config,
                              struct RfqTunerSession **session);

// Closes a session and frees it. Null is ignored.
//
// # Safety
//
// `session` is null, or a session `rfq_tuner_open` gave that is not yet closed and is not in use.
void rfq_tuner_close(struct RfqTunerSession *session);

// Runs `target` and the nodes it depends on, for each element not yet calibrated for them. `on_progress`,
// if not null, is told with `context` as each node starts and ends, on the calling thread.
//
// # Safety
//
// `session` is an open session; `target` is a zero-terminated string; `on_progress` is null or a
// function that may be called with `context` while this call lasts.
RfqTunerStatus rfq_tuner_tune(const struct RfqTunerSession *session,
                              const char *target,
                              RfqTunerProgress on_progress,
                              void *context);

// Runs `node_count` nodes, in the order given, each for every qubit or coupler, calibrated or not, whatever
// they depend on; one that fails a node is not run for the nodes after it. `on_progress` is as
// `rfq_tuner_tune`'s.
//
// # Safety
//
// `session` is an open session; `nodes` points to `node_count` zero-terminated strings; `on_progress` is
// null or a function that may be called with `context` while this call lasts.
RfqTunerStatus rfq_tuner_run_nodes(const struct RfqTunerSession *session,
                                   const char *const *nodes,
                                   size_t node_count,
                                   RfqTunerProgress on_progress,
                                   void *context);

// Runs one node for every qubit, or every coupler, calibrated or not, and gives its run: each element's
// fits or failure, and its dataset. The run is the caller's, to free with `rfq_tuner_run_free`.
//
// # Safety
//
// `session` is an open session; `node` is a zero-terminated string; `run` can be written to.
RfqTunerStatus rfq_tuner_run_node(const struct RfqTunerSession *session,
                                  const char *node,
                                  struct RfqTunerRun **run);

// The device state: each element's values, and its status per node, which a later session may start from.
// It is the caller's, to free with `rfq_tuner_device_state_free`.
//
// # Safety
//
// `session` is an open session; `state` can be written to.
RfqTunerStatus rfq_tuner_get_device_state(const struct RfqTunerSession *session,
                                          struct RfqTunerDeviceState **state);

// The device file of the device as calibrated: OpenPulse that a program includes as `device.inc` to
// run the calibrated gates through rfqontrol. The text is the caller's, to free with
// `rfq_tuner_free_string`.
//
// # Safety
//
// `session` is an open session; `openpulse` can be written to.
RfqTunerStatus rfq_tuner_get_device_file(const struct RfqTunerSession *session, char **openpulse);

// Asks the session's tune to stop before its next node, and a coupler node, of a tune or of
// `rfq_tuner_run_node`, before its next current: the call then returns `RFQ_TUNER_STOPPED`, and the
// couplers' currents are put back. It may be called from any thread, and from a progress callback. While
// neither runs, it does nothing. Null is ignored.
//
// # Safety
//
// `session` is null or an open session.
void rfq_tuner_stop(const struct RfqTunerSession *session);

// Reads a device configuration from TOML or JSON text, and checks it.
//
// On success `*config` is a handle to free with `rfq_tuner_device_config_free`; on failure it is null.
// Text that is not a device configuration, or a format it is not read from, is `RFQ_TUNER_INVALID_INPUT`.
//
// # Safety
//
// `text` is a zero-terminated string, `format` one of `RfqFormat`, and `config` can be written to.
RfqTunerStatus rfq_tuner_device_config_read(const char *text,
                                            RfqFormat format,
                                            struct RfqTunerDeviceConfig **config);

// Writes a device configuration to `*json`, each element with its `all` section under it. Free it with
// `rfq_tuner_free_string`.
//
// # Safety
//
// `config` is a handle from `rfq_tuner_device_config_read`, and `json` can be written to.
RfqTunerStatus rfq_tuner_device_config_to_json(const struct RfqTunerDeviceConfig *config,
                                               char **json);

// Frees a device configuration. Null is ignored.
//
// # Safety
//
// `config` is null or a handle that was not freed before.
void rfq_tuner_device_config_free(struct RfqTunerDeviceConfig *config);

// Reads a node configuration from TOML or JSON text, as `rfq_tuner_device_config_read` reads a device
// configuration. Free it with `rfq_tuner_node_config_free`.
//
// # Safety
//
// As for `rfq_tuner_device_config_read`.
RfqTunerStatus rfq_tuner_node_config_read(const char *text,
                                          RfqFormat format,
                                          struct RfqTunerNodeConfig **config);

// Writes a node configuration to `*json`. Free it with `rfq_tuner_free_string`.
//
// # Safety
//
// `config` is a handle from `rfq_tuner_node_config_read`, and `json` can be written to.
RfqTunerStatus rfq_tuner_node_config_to_json(const struct RfqTunerNodeConfig *config, char **json);

// Frees a node configuration. Null is ignored.
//
// # Safety
//
// `config` is null or a handle that was not freed before.
void rfq_tuner_node_config_free(struct RfqTunerNodeConfig *config);

// Reads an SPI configuration from TOML or JSON text, as `rfq_tuner_device_config_read` reads a device
// configuration: each DAC's module, number, ramp and limit, in their ranges. Free it with
// `rfq_tuner_spi_config_free`.
//
// # Safety
//
// As for `rfq_tuner_device_config_read`.
RfqTunerStatus rfq_tuner_spi_config_read(const char *text,
                                         RfqFormat format,
                                         struct RfqTunerSpiConfig **config);

// Writes an SPI configuration to `*json`, each DAC with its ramp and limit. Free it with
// `rfq_tuner_free_string`.
//
// # Safety
//
// `config` is a handle from `rfq_tuner_spi_config_read`, and `json` can be written to.
RfqTunerStatus rfq_tuner_spi_config_to_json(const struct RfqTunerSpiConfig *config, char **json);

// Frees an SPI configuration. Null is ignored.
//
// # Safety
//
// `config` is null or a handle that was not freed before.
void rfq_tuner_spi_config_free(struct RfqTunerSpiConfig *config);

// Reads a hardware configuration from JSON or YAML text, and checks it as rfqontrol's
// `rfq_hardware_config_read` does. Free it with `rfq_tuner_hardware_config_free`.
//
// # Safety
//
// As for `rfq_tuner_device_config_read`.
RfqTunerStatus rfq_tuner_hardware_config_read(const char *text,
                                              RfqFormat format,
                                              struct RfqTunerHardwareConfig **config);

// Writes a hardware configuration to `*json`. Free it with `rfq_tuner_free_string`.
//
// # Safety
//
// `config` is a handle from `rfq_tuner_hardware_config_read`, and `json` can be written to.
RfqTunerStatus rfq_tuner_hardware_config_to_json(const struct RfqTunerHardwareConfig *config,
                                                 char **json);

// Frees a hardware configuration. Null is ignored.
//
// # Safety
//
// `config` is null or a handle that was not freed before.
void rfq_tuner_hardware_config_free(struct RfqTunerHardwareConfig *config);

// Reads a device state from JSON, as a run's `results.json`, or TOML text, and checks it: its elements'
// values, and each status `calibrated` or `not_calibrated`. Free it with `rfq_tuner_device_state_free`.
//
// # Safety
//
// As for `rfq_tuner_device_config_read`.
RfqTunerStatus rfq_tuner_device_state_read(const char *text,
                                           RfqFormat format,
                                           struct RfqTunerDeviceState **state);

// Writes a device state to `*json`, as a run's `results.json`. Free it with `rfq_tuner_free_string`.
//
// # Safety
//
// `state` is a handle of a device state, and `json` can be written to.
RfqTunerStatus rfq_tuner_device_state_to_json(const struct RfqTunerDeviceState *state,
                                              char **json);

// Frees a device state. Null is ignored.
//
// # Safety
//
// `state` is null or a handle that was not freed before.
void rfq_tuner_device_state_free(struct RfqTunerDeviceState *state);

// Writes to `*node` the name of the node that ran. It is valid until the run is freed.
//
// # Safety
//
// `run` is a live run, and `node` can be written to.
RfqTunerStatus rfq_tuner_run_get_node(const struct RfqTunerRun *run, const char **node);

// Writes to `*count` how many elements the node ran for.
//
// # Safety
//
// `run` is a live run, and `count` can be written to.
RfqTunerStatus rfq_tuner_run_get_count(const struct RfqTunerRun *run, size_t *count);

// Writes to `*outcome` the element at `index`, from 0, in the order of their names, and what the node found
// of it.
//
// # Safety
//
// `run` is a live run, and `outcome` can be written to.
RfqTunerStatus rfq_tuner_run_get(const struct RfqTunerRun *run,
                                 size_t index,
                                 struct RfqTunerOutcome *outcome);

// Writes to `*dataset` what the node measured. It is the run's, valid until the run is freed: do not free it.
//
// # Safety
//
// `run` is a live run, and `dataset` can be written to.
RfqTunerStatus rfq_tuner_run_get_dataset(const struct RfqTunerRun *run,
                                         const struct RfqTunerDataset **dataset);

// Frees a run from `rfq_tuner_run_node`. Null is ignored. A run a tune's progress tells of is the library's.
//
// # Safety
//
// `run` is null or a run `rfq_tuner_run_node` gave that was not freed before.
void rfq_tuner_run_free(struct RfqTunerRun *run);

// Writes to `*count` how many values the fits hold.
//
// # Safety
//
// `fits` is a live handle of fits, and `count` can be written to.
RfqTunerStatus rfq_tuner_fits_get_count(const struct RfqTunerFits *fits, size_t *count);

// Writes to `*fit` the value at `index`, from 0, in the order of their names.
//
// # Safety
//
// `fits` is a live handle of fits, and `fit` can be written to.
RfqTunerStatus rfq_tuner_fits_get(const struct RfqTunerFits *fits,
                                  size_t index,
                                  struct RfqTunerFit *fit);

// Frees fits from `rfq_tuner_analyse`. Null is ignored. The fits of a run are the run's.
//
// # Safety
//
// `fits` is null or fits `rfq_tuner_analyse` gave that were not freed before.
void rfq_tuner_fits_free(struct RfqTunerFits *fits);

// Reads the dataset recorded in the folder at `path`, as a session with an output writes it. It is the
// caller's, to free with `rfq_tuner_dataset_free`.
//
// # Safety
//
// `path` is a zero-terminated string, and `dataset` can be written to.
RfqTunerStatus rfq_tuner_dataset_read(const char *path,
                                      struct RfqTunerDataset **dataset);

// Writes to `*attributes` what the dataset was run with, a JSON object. It is the dataset's: do not free it.
//
// # Safety
//
// `dataset` is a live dataset, and `attributes` can be written to.
RfqTunerStatus rfq_tuner_dataset_get_attributes(const struct RfqTunerDataset *dataset,
                                                const char **attributes);

// Writes to `*count` how many axes the dataset has.
//
// # Safety
//
// `dataset` is a live dataset, and `count` can be written to.
RfqTunerStatus rfq_tuner_dataset_get_axis_count(const struct RfqTunerDataset *dataset,
                                                size_t *count);

// Writes to `*axis` the axis at `index`, from 0, in the order of their names.
//
// # Safety
//
// `dataset` is a live dataset, and `axis` can be written to.
RfqTunerStatus rfq_tuner_dataset_get_axis(const struct RfqTunerDataset *dataset,
                                          size_t index,
                                          struct RfqTunerAxis *axis);

// Writes to `*count` how many variables the dataset has.
//
// # Safety
//
// `dataset` is a live dataset, and `count` can be written to.
RfqTunerStatus rfq_tuner_dataset_get_variable_count(const struct RfqTunerDataset *dataset,
                                                    size_t *count);

// Writes to `*variable` the variable at `index`, from 0, in the order of their names.
//
// # Safety
//
// `dataset` is a live dataset, and `variable` can be written to.
RfqTunerStatus rfq_tuner_dataset_get_variable(const struct RfqTunerDataset *dataset,
                                              size_t index,
                                              struct RfqTunerVariable *variable);

// Frees a dataset from `rfq_tuner_dataset_read`. Null is ignored. A run's dataset is the run's.
//
// # Safety
//
// `dataset` is null or a dataset `rfq_tuner_dataset_read` gave that was not freed before.
void rfq_tuner_dataset_free(struct RfqTunerDataset *dataset);

// Analyses a dataset for one element, with no instrument, and gives what it found: fits the caller frees
// with `rfq_tuner_fits_free`.
//
// # Safety
//
// `node` and `element` are zero-terminated strings, `dataset` a live dataset, and `fits` can be written to.
RfqTunerStatus rfq_tuner_analyse(const char *node,
                                 const struct RfqTunerDataset *dataset,
                                 const char *element,
                                 struct RfqTunerFits **fits);

#if defined(RFQ_TUNER_TWIN)
// Reads a chip of the twin from JSON, YAML or TOML text, and checks it, as rfqontrol's `rfq_twin_chip_read`
// does. Free it with `rfq_tuner_twin_chip_free`.
//
// # Safety
//
// `text` is a zero-terminated string, `format` one of `RfqFormat`, and `chip` can be written to.
RfqTunerStatus rfq_tuner_twin_chip_read(const char *text,
                                        RfqFormat format,
                                        struct RfqTunerTwinChip **chip);
#endif

#if defined(RFQ_TUNER_TWIN)
// Writes a chip to `*json`, every attribute of it set. Free it with `rfq_tuner_free_string`.
//
// # Safety
//
// `chip` is a handle of a chip, and `json` can be written to.
RfqTunerStatus rfq_tuner_twin_chip_to_json(const struct RfqTunerTwinChip *chip, char **json);
#endif

#if defined(RFQ_TUNER_TWIN)
// Frees a chip. Null is ignored.
//
// # Safety
//
// `chip` is null or a handle that was not freed before.
void rfq_tuner_twin_chip_free(struct RfqTunerTwinChip *chip);
#endif

#if defined(RFQ_TUNER_TWIN)
// Reads a wiring from JSON, YAML or TOML text, as `rfq_tuner_twin_chip_read` reads a chip. Its values are
// checked as far as they can be without the chip and the cluster, which starting a twin checks. Free it
// with `rfq_tuner_twin_wiring_free`.
//
// # Safety
//
// As for `rfq_tuner_twin_chip_read`.
RfqTunerStatus rfq_tuner_twin_wiring_read(const char *text,
                                          RfqFormat format,
                                          struct RfqTunerTwinWiring **wiring);
#endif

#if defined(RFQ_TUNER_TWIN)
// Writes a wiring to `*json`. Free it with `rfq_tuner_free_string`.
//
// # Safety
//
// `wiring` is a handle of a wiring, and `json` can be written to.
RfqTunerStatus rfq_tuner_twin_wiring_to_json(const struct RfqTunerTwinWiring *wiring, char **json);
#endif

#if defined(RFQ_TUNER_TWIN)
// Frees a wiring. Null is ignored.
//
// # Safety
//
// `wiring` is null or a handle that was not freed before.
void rfq_tuner_twin_wiring_free(struct RfqTunerTwinWiring *wiring);
#endif

#if defined(RFQ_TUNER_TWIN)
// Starts a twin of a chip and the wiring of the instruments to it, on free local ports. The chip and the
// wiring are copied: they may be freed once it returns. `options` is null for the defaults. A chip and a
// wiring that do not fit each other, or a module that does not fit the wiring, are
// `RFQ_TUNER_INVALID_INPUT`. The twin is the caller's, to stop with `rfq_tuner_twin_stop`.
//
// # Safety
//
// `chip` and `wiring` are handles of their types. `options` is null or points to options whose strings are
// null or zero-terminated, whose `seed` is null or points to a number, whose `modules` points to
// `module_count` modules, and whose module types are each one of `RfqTunerModuleType`. `twin` can be
// written to.
RfqTunerStatus rfq_tuner_twin_start(const struct RfqTunerTwinChip *chip,
                                    const struct RfqTunerTwinWiring *wiring,
                                    const struct RfqTunerTwinOptions *options,
                                    struct RfqTunerTwin **twin);
#endif

#if defined(RFQ_TUNER_TWIN)
// Writes to `*address` the cluster's address, `HOST:PORT`, a cluster's of a session's configuration. It is
// the twin's, valid until it stops: do not free it.
//
// # Safety
//
// `twin` is a running twin, and `address` can be written to.
RfqTunerStatus rfq_tuner_twin_get_cluster_address(const struct RfqTunerTwin *twin,
                                                  const char **address);
#endif

#if defined(RFQ_TUNER_TWIN)
// Writes to `*count` how many SPI racks the twin has.
//
// # Safety
//
// `twin` is a running twin, and `count` can be written to.
RfqTunerStatus rfq_tuner_twin_get_rack_count(const struct RfqTunerTwin *twin, size_t *count);
#endif

#if defined(RFQ_TUNER_TWIN)
// Writes to `*rack` the SPI rack at `index`, from 0, in the order of their names: its port is a session's
// `spi_port`. Its strings are the twin's, valid until it stops.
//
// # Safety
//
// `twin` is a running twin, and `rack` can be written to.
RfqTunerStatus rfq_tuner_twin_get_rack(const struct RfqTunerTwin *twin,
                                       size_t index,
                                       struct RfqTunerRack *rack);
#endif

#if defined(RFQ_TUNER_TWIN)
// Stops a twin: its instruments stop listening, and it is freed. Null is ignored.
//
// # Safety
//
// `twin` is null, or a running twin that is not used again.
void rfq_tuner_twin_stop(struct RfqTunerTwin *twin);
#endif

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* RFQONTROL_TUNER_H */
