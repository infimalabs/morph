//! Opt-in APIs that may change independently of the default kernel.

#![cfg_attr(
    feature = "experimental",
    doc = "
The `experimental` Cargo feature implies `std`. Start from what you have:

- **Counts at fixed intervals, candidate recurrences supplied:** [`rank::Reader`]
  tests them and predicts the next count or abstains.
- **Counts at fixed intervals, no supplied recurrence:** [`stream::Reader`]
  fits a joint recurrence, checks the split on a new count, and tracks its parts.
- **One window of consecutive readings:** [`rank::certify`] can give a lower
  bound on state dimension for a time-invariant linear system with no external
  input, one fixed scalar measurement and a stated error bound. It does not
  count sensors, determine the exact dimension, or make a forecast.
  `Inconclusive` certifies no bound; determinant overflow is an error.
- **Six calibrated qubit reads:** [`binary_port::certify`] bounds how
  much one fixed binary port can distinguish any two inputs.
- **Two aligned integer tapes:** [`crate::polynomial::factor_order`] finds the
  first differing derivative at a root with the supplied minimal polynomial.
- **A monic integer recurrence law:** [`polynomial::CoprimeSplit`] splits
  it along coprime factors into blocks that each evolve under their own
  law; [`polynomial::Projectors`] reads each block's part of the newest
  samples, and [`crate::polynomial::cadence`] a block's repeat stride and scale.
- **A known reversible history:** [`joining`] shows how to step, park and
  restore it, including what must be retained to undo a switch.

After a miss, `rank::Reader` with `Slide` retests the retained window;
with `Restart` it keeps only the new count.

For other operations, [`atlas`] indexes the checked mechanisms by what
they change or preserve. The library docs include the proof cards; commands
that run Cargo examples require the repository checkout. Source links open
the repository's default branch; the published archive records its own
revision as `git.sha1` in `.cargo_vcs_info.json`.
"
)]
//! Enable `experimental-grants` for [`grants`] without `std` or an allocator.

#[cfg(feature = "experimental")]
pub mod advisory;
#[cfg(feature = "experimental")]
pub mod arc;
#[cfg(feature = "experimental")]
pub mod atlas;
#[cfg(feature = "experimental")]
pub mod bend;
#[cfg(feature = "experimental")]
pub mod binary_port;
#[cfg(feature = "experimental")]
pub mod bridge;
#[cfg(feature = "experimental")]
pub mod cartan;
#[cfg(feature = "experimental")]
pub mod concentric;
#[cfg(feature = "experimental")]
pub mod dial;
#[cfg(feature = "experimental")]
pub mod evidence;
#[cfg(feature = "experimental")]
pub mod fill;
#[cfg(feature = "experimental")]
pub mod frame;
#[cfg(feature = "experimental")]
pub mod golden_lift;
pub mod grants;
#[cfg(feature = "experimental")]
pub mod hold;
#[cfg(feature = "experimental")]
pub mod icosian;
#[cfg(feature = "experimental")]
pub mod integer_lift;
#[cfg(feature = "experimental")]
pub mod joining;
#[cfg(feature = "experimental")]
pub mod laguerre;
#[cfg(any(feature = "experimental", all(test, feature = "std")))]
pub mod layered;
#[cfg(feature = "experimental")]
pub mod leech;
#[cfg(feature = "experimental")]
pub mod picture;
#[cfg(feature = "experimental")]
pub mod polynomial;
#[cfg(feature = "experimental")]
pub mod ports;
#[cfg(feature = "experimental")]
pub mod pump;
#[cfg(feature = "experimental")]
pub mod quasicrystal;
#[cfg(feature = "experimental")]
pub mod rank;
#[cfg(feature = "experimental")]
pub mod rank32;
#[cfg(feature = "experimental")]
pub mod rational_turn;
#[cfg(any(feature = "experimental", all(test, feature = "std")))]
pub mod rauzy;
#[cfg(feature = "experimental")]
pub mod readiness;
#[cfg(feature = "experimental")]
pub mod reflections;
#[cfg(feature = "experimental")]
pub mod rim;
#[cfg(feature = "experimental")]
pub mod rotating_port;
#[cfg(feature = "experimental")]
pub mod shared_middle;
#[cfg(feature = "experimental")]
pub mod shunt;
#[cfg(feature = "experimental")]
pub mod star;
#[cfg(feature = "experimental")]
pub mod stream;
#[cfg(feature = "experimental")]
pub mod unified;
#[cfg(feature = "experimental")]
pub mod unit_law;

/// Put the low 32 bits in even positions. The hull interleaves two
/// coordinates; the Cantor radius interleaves one address with itself.
#[cfg(feature = "experimental")]
fn spread_bits(mut x: u64) -> u64 {
    x &= 0xffff_ffff;
    x = (x | x << 16) & 0x0000_ffff_0000_ffff;
    x = (x | x << 8) & 0x00ff_00ff_00ff_00ff;
    x = (x | x << 4) & 0x0f0f_0f0f_0f0f_0f0f;
    x = (x | x << 2) & 0x3333_3333_3333_3333;
    (x | x << 1) & 0x5555_5555_5555_5555
}
