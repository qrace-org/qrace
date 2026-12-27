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

package rfqontrol.tuner.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Path;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import rfqontrol.tuner.Dataset;
import rfqontrol.tuner.ErrorKind;
import rfqontrol.tuner.NodeRun;
import rfqontrol.tuner.Recordings;
import rfqontrol.tuner.RfqontrolTunerException;
import rfqontrol.tuner.Session;
import rfqontrol.tuner.tests.utils.Outputs;
import rfqontrol.tuner.tests.utils.TwoTransmons;

class RecordingsTests {
    private static final String RESONATOR = "resonator_spectroscopy";

    @Test
    void a_recorded_dataset_is_read_and_analysed() {
        Dataset dataset = Recordings.readDataset(TwoTransmons.RECORDED);
        var fits = Recordings.analyse(RESONATOR, TwoTransmons.RECORDED, "q06");

        assertFalse(dataset.variables().isEmpty());
        dataset.variables().values().forEach(
            variable -> assertEquals(variable.axes().size(), variable.shape().size()));
        assertTrue(dataset.attributes().startsWith("{"), dataset.attributes());
        assertTrue(fits.get("frequency").value() > 6e9);
    }

    @Test
    void a_dataset_that_is_not_there_is_refused() {
        var error = assertThrows(
            RfqontrolTunerException.class, () -> Recordings.readDataset(Path.of("missing")));

        assertEquals(ErrorKind.IO, error.getKind());
    }

    @Test
    void what_a_session_records_is_analysed_to_the_same_fits(@TempDir Path output) throws IOException {
        try (var chip = new TwoTransmons(); var session = Session.open(chip.getOptions().withOutput(output))) {
            NodeRun run = session.runNode(RESONATOR);

            Path folder = Outputs.findDatasets(output).getFirst();
            assertEquals(run.dataset(), Recordings.readDataset(folder));
            assertEquals(run.fits().get("q06"), Recordings.analyse(RESONATOR, folder, "q06"));
        }
    }
}
