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

use crate::dataset::{DESCRIPTION_FILE, Dataset, Error, ErrorKind, files};

/// More than any dataset holds, 128 million complex numbers: a small archive may hold what would fill the memory.
const MAX_BYTES: u64 = 2 << 30;
/// More than a description says of a hundred thousand variables.
const MAX_DESCRIPTION_BYTES: u64 = 64 << 20;

/// An archive that files are read from, until they are too large together.
struct Archive<'a> {
    files: ZipArchive<Cursor<&'a [u8]>>,
    /// Where it is, for the errors.
    place: &'a Path,
    bytes_left: u64,
}

/// The dataset in the archive whose `bytes` are given. `place` is where it is, for the errors.
pub(crate) fn unpack(bytes: &[u8], place: &Path) -> Result<Dataset, Error> {
    let mut archive = Archive::open(bytes, place, MAX_BYTES)?;
    files::decode(place, |name| archive.read(name))
}

/// The bytes of an archive of `files`, each a name and its bytes.
pub(crate) fn pack(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, Error> {
    write_files(files).map_err(|error| Error::new(ErrorKind::Io, error.to_string()))
}

impl<'a> Archive<'a> {
    /// The archive in `bytes`, of whose files no more than `max_bytes` are read.
    fn open(bytes: &'a [u8], place: &'a Path, max_bytes: u64) -> Result<Self, Error> {
        let files = ZipArchive::new(Cursor::new(bytes))
            .map_err(|error| Error::invalid_input(format!("{}: {error}", place.display())))?;
        Ok(Self {
            files,
            place,
            bytes_left: max_bytes,
        })
    }

    /// The bytes of the file of that name.
    fn read(&mut self, name: &str) -> Result<Vec<u8>, Error> {
        let path = self.place.join(name);
        let invalid =
            |message: String| Error::invalid_input(format!("{}: {message}", path.display()));
        let limit = match name {
            DESCRIPTION_FILE => self.bytes_left.min(MAX_DESCRIPTION_BYTES),
            _ => self.bytes_left,
        };
        let file = self
            .files
            .by_name(name)
            .map_err(|error| invalid(error.to_string()))?;
        let mut bytes = Vec::new();
        file.take(limit + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| invalid(error.to_string()))?;
        let length = bytes.len() as u64;
        if length > limit {
            return Err(invalid("the dataset is too large to be read".to_owned()));
        }
        self.bytes_left -= length;
        Ok(bytes)
    }
}

/// Writes `files` one after the other, compressed.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_that_are_too_large_together_are_not_read() {
        let files = ["a.npy", "b.npy"].map(|name| (name.to_owned(), vec![0; 1000]));
        let bytes = pack(&files).unwrap();
        let place = Path::new("job.npz");

        let mut enough = Archive::open(&bytes, place, 2000).unwrap();
        let mut too_few = Archive::open(&bytes, place, 1999).unwrap();

        assert_eq!(enough.read("a.npy").unwrap().len(), 1000);
        assert_eq!(enough.read("b.npy").unwrap().len(), 1000);
        too_few.read("a.npy").unwrap();
        let error = too_few.read("b.npy").unwrap_err();
        assert!(error.message.ends_with("too large to be read"), "{error}");
    }

    #[test]
    fn a_description_that_is_too_large_is_not_read() {
        let length = MAX_DESCRIPTION_BYTES as usize + 1;
        let bytes = pack(&[(DESCRIPTION_FILE.to_owned(), vec![0; length])]).unwrap();

        let mut archive = Archive::open(&bytes, Path::new("job.npz"), MAX_BYTES).unwrap();

        assert!(archive.read(DESCRIPTION_FILE).is_err());
    }
}
