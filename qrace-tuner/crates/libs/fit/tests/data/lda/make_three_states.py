# This code is part of rfqontrol-tuner.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""Shots of three states and what scikit-learn's LinearDiscriminantAnalysis makes of them."""
import json
import sys

import numpy as np
from sklearn.discriminant_analysis import LinearDiscriminantAnalysis
from sklearn.metrics import confusion_matrix

rng = np.random.default_rng(11)
covariance = [[2.0e-8, 0.5e-8], [0.5e-8, 1.2e-8]]
counts = [1000, 950, 900]
centres = [[1.0e-4, -2.0e-4], [3.0e-4, -1.0e-4], [2.2e-4, 1.0e-4]]
iq = np.vstack([rng.multivariate_normal(c, covariance, size=n) for c, n in zip(centres, counts)])
states = np.repeat([0, 1, 2], counts)
lda = LinearDiscriminantAnalysis(solver="svd", store_covariance=True)
classified = lda.fit(iq, states).predict(iq)
matrix = confusion_matrix(states, classified, normalize="true")
json.dump(
    {
        "about": "Shots of three states, and scikit-learn 1.5.2's LinearDiscriminantAnalysis(solver='svd') of them.",
        "i": iq[:, 0].tolist(),
        "q": iq[:, 1].tolist(),
        "states": states.tolist(),
        "coef": lda.coef_.tolist(),
        "intercept": lda.intercept_.tolist(),
        "means": lda.means_.tolist(),
        "predicted": classified.tolist(),
        "confusion": matrix.tolist(),
        "fidelity": float(np.trace(matrix) / 3),
    },
    open(sys.argv[1], "w"),
)
