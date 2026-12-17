use super::*;
use crate::experimental::frame::BallRead;
use std::vec::Vec;

const AMOUNTS: [f64; 4] = [0.0, 0.3, 0.7, 1.0];
const SHARES: [f64; 5] = [0.0, 0.2, 0.5, 0.8, 1.0];

// Keep documented bend::tests selectors independent of file layout.
::core::include!("charts.rs");
::core::include!("stretch.rs");
::core::include!("radial.rs");
::core::include!("routes.rs");
