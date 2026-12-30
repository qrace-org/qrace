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

//! The files of a dataset as one file: a zip archive, which numpy calls `.npz`.

use std::io::{Cursor, Read, Write};
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::{Dataset, Error, ErrorKind, files};

/// More than any file of a dataset holds, 64 million complex numbers: a small archive may hold one that would fill the
/// memory.
const MAX_FILE_BYTES: u64 = 1 << 30;

/// The dataset in the archive whose `bytes` are given. `place` is where it is, for the errors.
pub(crate) fn unpack(bytes: &[u8], place: &Path) -> Result<Dataset, Error> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|error| Error::invalid_input(format!("{}: {error}", place.display())))?;
    files::decode(place, |name| read_file(&mut archive, name, place))
}

/// The bytes of an archive of `files`, each a name and its bytes.
pub(crate) fn pack(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, Error> {
    write_files(files).map_err(|error| Error::new(ErrorKind::Io, error.to_string()))
}

fn read_file(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    place: &Path,
) -> Result<Vec<u8>, Error> {
    let path = place.join(name);
    let invalid = |message: String| Error::invalid_input(format!("{}: {message}", path.display()));
    let file = archive
        .by_name(name)
        .map_err(|error| invalid(error.to_string()))?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| invalid(error.to_string()))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(invalid(format!("is larger than {MAX_FILE_BYTES} bytes")));
    }
    Ok(bytes)
}

fn write_files(files: &[(String, Vec<u8>)]) -> zip::result::ZipResult<Vec<u8>> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in files {
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            // A file of 4 GB or more needs longer numbers in the archive.
            .large_file(u32::try_from(bytes.len()).is_err());
        archive.start_file(name, options)?;
        archive.write_all(bytes)?;
    }
    Ok(archive.finish()?.into_inner())
}
