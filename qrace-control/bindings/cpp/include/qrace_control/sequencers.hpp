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

#include <cstddef>
#include <cstdint>
#include <filesystem>
#include <map>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include <qrace_control/detail/check.hpp>
#include <qrace_control/detail/document.hpp>
#include <qrace_control/detail/generated.hpp>

namespace qrace::control {

using SequencerStatuses = generated::SequencerStatuses;
using SequencerStates = generated::SequencerStates;
using ModuleParameter = generated::ModuleParameter;
/// The outputs, or the inputs, of the paths of a sequencer.
using ChannelMap = generated::ChannelMap;
/// The raw input of one path of a readout module.
using ScopePath = generated::ScopePath;

/// A waveform or a weight of a sequence: samples between -1 and 1.
struct Waveform {
    std::vector<double> data{};
    /// The number the program refers to it by, or none for the cluster to pick one.
    std::optional<int> index{};
};

/// Room for what a program acquires.
struct AcquisitionSpec {
    int num_bins = 0;
    std::optional<int> index{};
};

/// What a sequencer runs: its Q1ASM program, waveforms, weights and acquisitions, each by name.
class Sequence {
public:
    explicit Sequence(
        const std::string& program,
        const std::map<std::string, Waveform>& waveforms = {},
        const std::map<std::string, Waveform>& weights = {},
        const std::map<std::string, AcquisitionSpec>& acquisitions = {}
    )
        : handle_(generated::sequence_new(
              program, write_waveforms(waveforms), write_waveforms(weights), write_acquisitions(acquisitions))) {}

    /// Reads a sequence file of qblox-instruments, whose name ends in `.json`.
    static Sequence from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        return Sequence(generated::sequence_read(document.text, document.format));
    }

    /// Reads the text of a sequence file. A misspelled key and a name given twice are refused.
    static Sequence from_json(const std::string& text) {
        return Sequence(generated::sequence_read(text, generated::Format::json));
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::Sequence& handle() const {
        return handle_;
    }

private:
    explicit Sequence(generated::Sequence handle) : handle_(std::move(handle)) {}

    static std::optional<std::uint32_t> write_index(std::optional<int> index) {
        if (!index) {
            return std::nullopt;
        }
        return detail::check_count(*index, "an index");
    }

    static std::vector<generated::Waveform> write_waveforms(const std::map<std::string, Waveform>& waveforms) {
        std::vector<generated::Waveform> written;
        for (const auto& [name, waveform] : waveforms) {
            written.push_back({name, waveform.data, write_index(waveform.index)});
        }
        return written;
    }

    static std::vector<generated::AcquisitionSpec> write_acquisitions(
        const std::map<std::string, AcquisitionSpec>& acquisitions
    ) {
        std::vector<generated::AcquisitionSpec> written;
        for (const auto& [name, spec] : acquisitions) {
            written.push_back({name, detail::check_count(spec.num_bins, "num_bins"), write_index(spec.index)});
        }
        return written;
    }

    generated::Sequence handle_;
};

/// How a sequencer is.
struct SequencerStatus {
    SequencerStatuses status;
    SequencerStates state;
    /// Zero on firmware that reports none.
    int exit_code;
    std::vector<std::string> info_flags;
    std::vector<std::string> warn_flags;
    std::vector<std::string> err_flags;
    std::string log;
};

/// The integrated input of each path, one value per bin. A bin nothing was acquired into is NaN.
struct IntegratedBins {
    std::vector<double> path0;
    std::vector<double> path1;
    std::vector<double> threshold;
    std::vector<std::uint32_t> avg_cnt;
};

/// One named acquisition of a sequencer.
struct SequencerAcquisition {
    int index;
    ScopePath scope_path0;
    ScopePath scope_path1;
    IntegratedBins bins;
};

namespace detail {

inline std::vector<std::string> read_texts(const std::vector<std::optional<std::string>>& texts) {
    std::vector<std::string> read;
    for (const auto& text : texts) {
        read.push_back(text.value());
    }
    return read;
}

inline SequencerStatus read_status(const generated::SequencerReport& report) {
    const generated::SequencerStatus status = generated::sequencer_report_get(report);
    return {
        status.status,
        status.state,
        status.exit_code,
        read_texts(status.info_flags),
        read_texts(status.warn_flags),
        read_texts(status.err_flags),
        status.log.value_or(""),
    };
}

inline std::map<std::string, SequencerAcquisition> read_acquisitions(const generated::Acquisitions& handle) {
    std::map<std::string, SequencerAcquisition> acquisitions;
    const std::size_t count = generated::acquisitions_get_count(handle);
    for (std::size_t i = 0; i < count; i++) {
        const generated::Acquisition item = generated::acquisitions_get(handle, i);
        acquisitions.emplace(
            item.name.value(),
            SequencerAcquisition{
                static_cast<int>(item.index),
                item.scope_path0,
                item.scope_path1,
                {item.integration_path0, item.integration_path1, item.threshold, item.avg_cnt},
            });
    }
    return acquisitions;
}

}  // namespace detail

}  // namespace qrace::control
