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
"""Shots of two states and what scikit-learn's LinearDiscriminantAnalysis makes of them."""
import json
import sys

import numpy as np
from sklearn.discriminant_analysis import LinearDiscriminantAnalysis
from sklearn.metrics import confusion_matrix

rng = np.random.default_rng(5)
covariance = [[2.0e-8, 0.6e-8], [0.6e-8, 1.0e-8]]
ground = rng.multivariate_normal([1.0e-4, -2.0e-4], covariance, size=1000)
excited = rng.multivariate_normal([3.0e-4, -1.2e-4], covariance, size=900)
iq = np.vstack([ground, excited])
states = np.array([0] * len(ground) + [1] * len(excited))
lda = LinearDiscriminantAnalysis(solver="svd", store_covariance=True)
classified = lda.fit(iq, states).predict(iq)
matrix = confusion_matrix(states, classified, normalize="true")
json.dump(
    {
        "about": "Shots of two states, and scikit-learn 1.5.2's LinearDiscriminantAnalysis(solver='svd') of them.",
        "i": iq[:, 0].tolist(),
        "q": iq[:, 1].tolist(),
        "states": states.tolist(),
        "coef": lda.coef_[0].tolist(),
        "intercept": float(lda.intercept_[0]),
        "means": lda.means_.tolist(),
        "predicted": classified.tolist(),
        "confusion": matrix.tolist(),
        "fidelity": float(np.trace(matrix) / 2),
    },
    open(sys.argv[1], "w"),
)
