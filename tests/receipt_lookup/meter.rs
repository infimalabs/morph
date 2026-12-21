//! Injected only into the disposable build. `fs::read` opens once per call.
use std::{cell::Cell, fs, io, path::Path};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Count {
    pub attempts: usize,
    pub reads: usize,
    pub bytes: usize,
    pub validations: usize,
}

pub(crate) const INDEX: usize = 0;
pub(crate) const RECEIPT: usize = 1;
pub(crate) const FINGERPRINT_INDEX: usize = 2;
pub(crate) const FINGERPRINT_OBJECT: usize = 3;
type Bill = [Count; 4];

thread_local! {
    static BILL: Cell<Bill> = const { Cell::new([Count {
        attempts: 0, reads: 0, bytes: 0, validations: 0,
    }; 4]) };
}

fn observe(path: &Path, f: impl FnOnce(&mut Count)) {
    let Some(category) = path.ancestors().nth(2).and_then(Path::file_name) else {
        return;
    };
    let category = match category.to_str() {
        Some("actions") => INDEX,
        Some("objects") => RECEIPT,
        Some("fingerprints") => FINGERPRINT_INDEX,
        Some("fingerprint-objects") => FINGERPRINT_OBJECT,
        _ => return,
    };
    BILL.with(|bill| {
        let mut counts = bill.get();
        f(&mut counts[category]);
        bill.set(counts);
    });
}

pub(super) fn read(path: &Path) -> io::Result<Vec<u8>> {
    observe(path, |count| count.attempts += 1);
    let bytes = fs::read(path)?;
    observe(path, |count| {
        count.reads += 1;
        count.bytes += bytes.len();
    });
    Ok(bytes)
}

pub(super) fn validate(path: &Path) {
    observe(path, |count| count.validations += 1);
}

pub(crate) fn take() -> Bill {
    BILL.take()
}
