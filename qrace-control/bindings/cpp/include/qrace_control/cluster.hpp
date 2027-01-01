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

#pragma once

#include <chrono>
#include <cstddef>
#include <cstdint>
#include <limits>
#include <map>
#include <optional>
#include <stdexcept>
#include <string>

#include <qrace_control/compile.hpp>
#include <qrace_control/detail/check.hpp>
#include <qrace_control/detail/generated.hpp>
#include <qrace_control/results.hpp>
#include <qrace_control/sequencers.hpp>

namespace qrace::control {

/// What a cluster says it is.
struct Identity {
    std::string manufacturer;
    std::string model;
    /// Its serial number, if it says it.
    std::optional<std::string> serial;
    /// The version of its firmware, if it says it.
    std::optional<std::string> firmware_version;
};

/// A module in a slot of a cluster.
struct ClusterModule {
    /// The slot, from 1.
    int slot;
    /// What it is, as the cluster names it: `cluster_qcm`.
    std::string model;
    /// Whether it mixes its signals to radio frequencies itself.
    bool is_rf;
};

namespace detail {

inline constexpr std::chrono::milliseconds default_timeout = std::chrono::seconds(10);

/// A time to wait as the library takes it.
inline std::uint32_t check_timeout(std::chrono::milliseconds timeout) {
    if (timeout.count() <= 0 || timeout.count() > std::numeric_limits<std::uint32_t>::max()) {
        throw std::invalid_argument("a timeout is above 0, and 49 days at most");
    }
    return static_cast<std::uint32_t>(timeout.count());
}

}  // namespace detail

/// A connection to a Qblox cluster, which closes when it is destroyed. Every call waits for the
/// cluster. Two threads must not use one at the same time: each run has its cluster to itself.
class Cluster {
public:
    /// Connects to the cluster at an address: `192.168.0.2`, or with a port, `localhost:5025`.
    /// `timeout` is how long to wait for the connection, and for each answer after it.
    explicit Cluster(const std::string& address, std::chrono::milliseconds timeout = detail::default_timeout)
        : handle_(generated::qblox_connect(address, detail::check_timeout(timeout))),
          run_control_(generated::qblox_get_run_control(handle_)) {}

    /// Asks the cluster what it is.
    Identity get_identity() {
        const generated::Identity identity = generated::qblox_get_identity(handle_);
        return {
            identity.manufacturer.value(),
            identity.model.value(),
            identity.serial,
            identity.firmware_version,
        };
    }

    /// Asks the cluster for its modules, and gives them by slot.
    std::map<int, ClusterModule> get_modules() {
        std::map<int, ClusterModule> modules;
        const std::size_t count = generated::qblox_get_module_count(handle_);
        for (std::size_t i = 0; i < count; i++) {
            const generated::Module module = generated::qblox_get_module(handle_, i);
            const int slot = static_cast<int>(module.slot);
            modules.emplace(slot, ClusterModule{slot, module.model.value(), module.is_rf});
        }
        return modules;
    }

    /// Sets the cluster up to run instructions: its settings, programs and waveforms.
    void prepare(const ClusterInstructions& instructions) {
        generated::qblox_prepare(handle_, instructions.handle());
    }

    /// Starts instructions the cluster is prepared for, all its sequencers together.
    void start(const ClusterInstructions& instructions) {
        generated::qblox_start(handle_, instructions.handle());
    }

    /// Waits until every sequencer of the instructions has stopped. One that still runs after
    /// `timeout`, or that stopped on an error, is an `Error`.
    void wait_done(
        const ClusterInstructions& instructions,
        std::chrono::milliseconds timeout = detail::default_timeout
    ) {
        generated::qblox_wait_done(handle_, instructions.handle(), detail::check_timeout(timeout));
    }

    /// Stops the run that another thread waits for: every sequencer of the cluster stops, and the
    /// call that waits throws an `Error` of the kind `stopped`. The next run is not stopped.
    void stop_run() const {
        generated::run_control_stop(run_control_);
    }

    /// Gives what a run of the instructions measured, once it is done, by the label of the
    /// acquisition: a bit of the program, as `c[0]`.
    std::map<std::string, AcquisitionResult> get_results(const ClusterInstructions& instructions) {
        return detail::read_results(generated::qblox_get_results(handle_, instructions.handle()));
    }

    /// Runs instructions from their start to their results: the four steps above. `timeout` is that
    /// of `wait_done`.
    std::map<std::string, AcquisitionResult> run(
        const ClusterInstructions& instructions,
        std::chrono::milliseconds timeout = detail::default_timeout
    ) {
        // Refused before the cluster is touched, and not halfway.
        detail::check_timeout(timeout);
        prepare(instructions);
        start(instructions);
        wait_done(instructions, timeout);
        return get_results(instructions);
    }

    /// Replaces the sequence of a sequencer. Slots count from 1 and sequencers from 0.
    void upload_sequence(int slot, int sequencer, const Sequence& sequence) {
        generated::qblox_upload_sequence(handle_, check_slot(slot), check_sequencer(sequencer), sequence.handle());
    }

    void arm_sequencer(int slot, int sequencer) {
        generated::qblox_arm_sequencer(handle_, check_slot(slot), check_sequencer(sequencer));
    }

    void start_sequencer(int slot, int sequencer) {
        generated::qblox_start_sequencer(handle_, check_slot(slot), check_sequencer(sequencer));
    }

    void stop_sequencer(int slot, int sequencer) {
        generated::qblox_stop_sequencer(handle_, check_slot(slot), check_sequencer(sequencer));
    }

    void start_all_sequencers() {
        generated::qblox_start_all_sequencers(handle_);
    }

    void stop_all_sequencers() {
        generated::qblox_stop_all_sequencers(handle_);
    }

    void check_error_queue() {
        generated::qblox_check_error_queue(handle_);
    }

    /// Arms the sequencers that the instructions use.
    void arm(const ClusterInstructions& instructions) {
        generated::qblox_arm(handle_, instructions.handle());
    }

    SequencerStatus get_sequencer_status(int slot, int sequencer) {
        return detail::read_status(
            generated::qblox_get_sequencer_status(handle_, check_slot(slot), check_sequencer(sequencer)));
    }

    /// Waits until a sequencer no longer runs, and gives how it is then.
    SequencerStatus wait_for_sequencer(
        int slot,
        int sequencer,
        std::chrono::milliseconds timeout = detail::default_timeout
    ) {
        return detail::read_status(generated::qblox_wait_for_sequencer(
            handle_, check_slot(slot), check_sequencer(sequencer), detail::check_timeout(timeout)));
    }

    /// Gives what a sequencer acquired, by the name of each acquisition.
    std::map<std::string, SequencerAcquisition> get_acquisitions(int slot, int sequencer) {
        return detail::read_acquisitions(
            generated::qblox_get_acquisitions(handle_, check_slot(slot), check_sequencer(sequencer)));
    }

    /// Clears what a sequencer acquired, keeping its acquisitions.
    void delete_acquisition_data(int slot, int sequencer) {
        generated::qblox_delete_acquisition_data(handle_, check_slot(slot), check_sequencer(sequencer));
    }

    /// Moves the trace that the scope of a module recorded into an acquisition.
    void store_scope_acquisition(int slot, int sequencer, const std::string& name) {
        generated::qblox_store_scope_acquisition(handle_, check_slot(slot), check_sequencer(sequencer), name);
    }

    void set_reference_source(bool is_internal) {
        generated::qblox_set_reference_source(handle_, is_internal);
    }

    /// Sets one number of a module. The index says which output, input or oscillator.
    void set_module_parameter(int slot, ModuleParameter parameter, int index, double value) {
        generated::qblox_set_module_parameter(
            handle_, check_slot(slot), parameter, detail::check_count(index, "an index"), value);
    }

    double get_module_parameter(int slot, ModuleParameter parameter, int index) {
        return generated::qblox_get_module_parameter(
            handle_, check_slot(slot), parameter, detail::check_count(index, "an index"));
    }

    /// Gives the configuration of a sequencer as the text of JSON.
    std::string get_sequencer_config(int slot, int sequencer) {
        return generated::qblox_get_sequencer_config(handle_, check_slot(slot), check_sequencer(sequencer)).value();
    }

    /// Changes parts of a configuration: a JSON object of each new value by its JSON pointer, as
    /// `{"/seq_proc/sync_en": true}`.
    void update_sequencer_config(int slot, int sequencer, const std::string& changes_json) {
        generated::qblox_update_sequencer_config(
            handle_, check_slot(slot), check_sequencer(sequencer), changes_json);
    }

    std::string get_scope_config(int slot) {
        return generated::qblox_get_scope_config(handle_, check_slot(slot)).value();
    }

    void update_scope_config(int slot, const std::string& changes_json) {
        generated::qblox_update_scope_config(handle_, check_slot(slot), changes_json);
    }

    std::string get_io_channel_config(int slot, int channel) {
        return generated::qblox_get_io_channel_config(handle_, check_slot(slot), check_channel(channel)).value();
    }

    void update_io_channel_config(int slot, int channel, const std::string& changes_json) {
        generated::qblox_update_io_channel_config(handle_, check_slot(slot), check_channel(channel), changes_json);
    }

    std::string get_io_channel_scope_data(int slot, int channel) {
        return generated::qblox_get_io_channel_scope_data(handle_, check_slot(slot), check_channel(channel)).value();
    }

    ChannelMap get_channel_map(int slot, int sequencer) {
        return generated::channels_get(
            generated::qblox_get_channel_map(handle_, check_slot(slot), check_sequencer(sequencer)));
    }

    void set_channel_map(int slot, int sequencer, const ChannelMap& map) {
        generated::qblox_set_channel_map(handle_, check_slot(slot), check_sequencer(sequencer), map);
    }

    ChannelMap get_acquisition_channel_map(int slot, int sequencer) {
        return generated::channels_get(
            generated::qblox_get_acquisition_channel_map(handle_, check_slot(slot), check_sequencer(sequencer)));
    }

    void set_acquisition_channel_map(int slot, int sequencer, const ChannelMap& map) {
        generated::qblox_set_acquisition_channel_map(handle_, check_slot(slot), check_sequencer(sequencer), map);
    }

private:
    static std::uint32_t check_slot(int slot) {
        return detail::check_count(slot, "a slot");
    }

    static std::uint32_t check_sequencer(int sequencer) {
        return detail::check_count(sequencer, "a sequencer");
    }

    static std::uint32_t check_channel(int channel) {
        return detail::check_count(channel, "a channel");
    }

    generated::QbloxCluster handle_;
    /// What stops a run, which the library lets any thread use.
    generated::RunControl run_control_;
};

}  // namespace qrace::control
