//! Frozen revisions shared by the check-order trial and the allowance trial.

/// A revision's caller-visible file hint, then its observable outcome: the
/// check it breaks. Negative values mean an unrelated file and an unperturbed
/// green run, respectively.
pub(crate) type Revision = (i8, i8);

pub(crate) const CASES: [(&str, &[Revision]); 4] = [
    (
        "quiet",
        &[(-1, -1), (0, -1), (1, -1), (2, -1), (-1, -1), (0, -1)],
    ),
    ("persistent, matching file", &[(2, 2); 6]),
    (
        "bursts, misleading file",
        &[(1, 2), (0, 2), (1, 2), (1, -1), (2, 0), (2, 0)],
    ),
    (
        "changes every revision, misleading file",
        &[(1, 0), (2, 1), (0, 2), (1, 0), (2, 1), (0, 2)],
    ),
];

/// The menu order with check `id` moved to the front, the rest in menu order.
pub(crate) fn prefer<const N: usize>(menu: [usize; N], id: i8) -> [usize; N] {
    let mut order = menu;
    if let Some(pos) = order.iter().position(|&c| c as i8 == id) {
        order[..=pos].rotate_right(1);
    }
    order
}
