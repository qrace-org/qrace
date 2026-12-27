// This code is part of alqontrol.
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

/// The files of the repository that the tests read.
enum Repository {
    /// Gives the path of a file, from its path in the repository.
    static func getPath(_ file: String) -> String {
        let folders = #filePath.split(separator: "/").dropLast(6)
        return "/" + folders.joined(separator: "/") + "/" + file
    }
}
