//! What each menu command must print for the figures the menu quotes.

#[path = "checks/allocation.rs"]
mod allocation;
#[path = "checks/demos.rs"]
mod demos;
#[path = "checks/dispatch.rs"]
mod dispatch;
#[path = "checks/research.rs"]
mod research;

/// One menu command, named by the exact text the menu shows.
#[derive(Clone, Copy)]
pub struct Check {
    pub command: &'static str,
    /// Placeholder words in the command and what the tour runs in their place.
    pub with: &'static [(&'static str, &'static str)],
    /// A phrase the menu must still contain beside the command, and the text
    /// the program must print for it. A text listed twice must print twice.
    pub figures: &'static [(&'static str, &'static [&'static str])],
}

const fn check(
    command: &'static str,
    figures: &'static [(&'static str, &'static [&'static str])],
) -> Check {
    Check {
        command,
        with: &[],
        figures,
    }
}

const LEN: usize = demos::CHECKS.len()
    + allocation::CHECKS.len()
    + dispatch::CHECKS.len()
    + research::CHECKS.len();

pub const CHECKS: &[Check] = &{
    let (demos, allocation, dispatch, research) = (
        demos::CHECKS,
        allocation::CHECKS,
        dispatch::CHECKS,
        research::CHECKS,
    );
    let mut checks = [demos[0]; LEN];
    let (head, rest) = checks.split_at_mut(demos.len());
    head.copy_from_slice(demos);
    let (head, rest) = rest.split_at_mut(allocation.len());
    head.copy_from_slice(allocation);
    let (head, tail) = rest.split_at_mut(dispatch.len());
    head.copy_from_slice(dispatch);
    tail.copy_from_slice(research);
    checks
};
