//! Open the split field fixture as one file, without changing its record order.

use std::{
    fs::{self, File},
    io::{self, Chain, Read},
    path::Path,
};

pub const FIELD_RECORDS: &[u8] = concat!(
    include_str!("snapshot/field-records.txt/first.txt"),
    include_str!("snapshot/field-records.txt/second.txt"),
)
.as_bytes();

fn split(path: &Path) -> bool {
    let fixture = Path::new("examples/support/snapshot/field-records.txt");
    path.is_dir()
        && (path.ends_with(fixture)
            || path
                .canonicalize()
                .is_ok_and(|resolved| resolved.ends_with(fixture)))
}

pub fn is_file(path: &Path) -> bool {
    path.is_file() || split(path)
}

enum Input {
    Single(File),
    Split(Chain<File, File>),
}

impl Read for Input {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Single(input) => input.read(buf),
            Self::Split(input) => input.read(buf),
        }
    }
}

fn parts(path: &Path) -> io::Result<Chain<File, File>> {
    Ok(File::open(path.join("first.txt"))?.chain(File::open(path.join("second.txt"))?))
}

pub fn open(path: impl AsRef<Path>) -> io::Result<impl Read> {
    let path = path.as_ref();
    if split(path) {
        Ok(Input::Split(parts(path)?))
    } else {
        Ok(Input::Single(File::open(path)?))
    }
}

pub fn read(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    let path = path.as_ref();
    if !split(path) {
        return fs::read(path);
    }
    let mut bytes = Vec::new();
    parts(path)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}

pub fn text(path: impl AsRef<Path>) -> io::Result<String> {
    let path = path.as_ref();
    if !split(path) {
        return fs::read_to_string(path);
    }
    let mut text = String::new();
    parts(path)?.read_to_string(&mut text)?;
    Ok(text)
}
