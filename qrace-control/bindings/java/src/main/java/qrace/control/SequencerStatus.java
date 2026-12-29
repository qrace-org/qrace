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

package qrace.control;

import java.util.List;
import qrace.control.QraceControlLayer.QraceControlApi;
import qrace.control.QraceControlLayer.QraceControlSequencerReport;
import qrace.control.QraceControlLayer.QraceControlSequencerStatus;

/**
 * What a sequencer says of itself.
 *
 * @param status Whether it is well.
 * @param state What it is doing.
 * @param exitCode What its program ended with.
 * @param infoFlags What it reports for information.
 * @param warnFlags What it warns of.
 * @param errFlags What went wrong.
 * @param log What the cluster logged for it.
 */
public record SequencerStatus(
        Statuses status,
        States state,
        int exitCode,
        List<String> infoFlags,
        List<String> warnFlags,
        List<String> errFlags,
        String log) {
    /** How bad a sequencer's flags are. */
    public enum Statuses { OKAY, WARNING, ERROR }

    /** Where a sequencer is in a run. */
    public enum States { IDLE, ARMED, RUNNING, Q1_STOPPED, STOPPED }

    /** Copies a status out of the library, and gives the memory of the report back. */
    static SequencerStatus read(QraceControlSequencerReport report) {
        try (report) {
            QraceControlSequencerStatus status = QraceControlApi.sequencerReportGet(report);
            return new SequencerStatus(
                Statuses.valueOf(status.status().name()),
                States.valueOf(status.state().name()),
                status.exitCode(),
                List.of(status.infoFlags()),
                List.of(status.warnFlags()),
                List.of(status.errFlags()),
                status.log() == null ? "" : status.log());
        }
    }
}
