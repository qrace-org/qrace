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

package qrace.tuner;

import java.nio.file.Path;
import java.util.Map;
import java.util.Objects;
import qrace.tuner.generated.QraceTunerApi;
import qrace.tuner.generated.QraceTunerDataset;
import qrace.tuner.generated.QraceTunerFits;

/** What a session with an output recorded, read and analysed again. It needs no instrument. */
public final class Recordings {
    static {
        NativeLibrary.load();
    }

    private Recordings() {
    }

    /** Reads the dataset recorded in a folder. */
    public static Dataset readDataset(Path folder) {
        try (QraceTunerDataset dataset = open(folder)) {
            return ResultReader.readDataset(dataset);
        }
    }

    /** Finds in the dataset recorded in a folder what a node would, for one qubit or coupler, by name. */
    public static Map<String, Fit> analyse(String node, Path folder, String element) {
        Arguments.checkText(node, "node");
        Arguments.checkText(element, "element");
        try (QraceTunerDataset dataset = open(folder);
                QraceTunerFits fits = QraceTunerApi.analyse(node, dataset, element)) {
            return ResultReader.readFits(fits);
        }
    }

    private static QraceTunerDataset open(Path folder) {
        return QraceTunerApi.datasetRead(Objects.requireNonNull(folder, "folder").toString());
    }
}
