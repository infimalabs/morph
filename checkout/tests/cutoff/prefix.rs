//! Trial only. The caller owns the ordered records and latches the first stop.

#[derive(Debug, Eq, PartialEq)]
pub enum Cut {
    Rows,
    Bytes(usize),
    Admit(usize),
}

/// Charge one record or leave the accepted prefix unchanged. A lazy reader
/// need not access length at a row stop. A writer can pass a prepaid width.
pub fn take<E>(
    shown: usize,
    used: &mut usize,
    rows: usize,
    bytes: usize,
    measure: impl FnOnce() -> Result<usize, E>,
) -> Result<Cut, E> {
    if shown >= rows {
        return Ok(Cut::Rows);
    }
    let width = measure()?;
    match used.checked_add(width) {
        Some(total) if total <= bytes => {
            *used = total;
            Ok(Cut::Admit(width))
        }
        _ => Ok(Cut::Bytes(width)),
    }
}
