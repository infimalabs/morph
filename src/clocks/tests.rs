use super::{
    HEPTAGON, Pair, Rests, across_share, around, cover_four_rests, forms, four_rests, prepare,
    read, turn_share, window_rests, window_three,
};
use crate::cover;
use core::f64::consts::{PI, TAU};
use std::{println, vec, vec::Vec};

#[cfg(feature = "experimental")]
mod charts;
mod exact;
#[cfg(feature = "experimental")]
mod laws;
mod probe;
mod readings;
#[cfg(feature = "experimental")]
mod regions;
#[cfg(feature = "experimental")]
mod spacing;
mod two_turns;

// Keep documented selectors in `clocks::tests`.
::core::include!("tests/strip_witnesses.rs");
::core::include!("tests/window_witnesses.rs");
