//! Four-state Mealy fixture. Each output says whether the *old* state was zero.
#[derive(Clone, Copy)]
pub(crate) enum Symbol {
    Rotate,
    Decrement,
}

pub(crate) fn step(state: u8, symbol: Symbol) -> (u8, bool) {
    let next = match symbol {
        Symbol::Rotate => [1, 2, 3, 0],
        Symbol::Decrement => [0, 0, 1, 2],
    };
    (next[usize::from(state)], state == 0)
}
