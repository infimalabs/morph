use morph::cover;
use morph::turn::{golden, plastic};
use std::f64::consts::TAU;

pub(super) fn centers(count: usize) -> Vec<[f64; 2]> {
    (0..count as u64)
        .map(|i| {
            let [turn, area] = cover::golden(i, count as u64);
            let (sin, cos) = (TAU * turn).sin_cos();
            let r = area.sqrt();
            [r * cos, r * sin]
        })
        .collect()
}

pub(super) fn beat_weights(count: usize) -> Vec<f64> {
    let mut weights: Vec<_> = (0..count as u64)
        .map(|i| {
            let d = golden(i).wrapping_sub(plastic(i).0);
            0.5 + 1.25 * d.min(d.wrapping_neg()) as f64 / (1u64 << 63) as f64
        })
        .collect();
    let rms = (weights.iter().map(|w| w * w).sum::<f64>() / count as f64).sqrt();
    weights.iter_mut().for_each(|w| *w /= rms);
    weights
}

/// NumPy Generator(PCG64(0)).permutation: Fisher–Yates with masked rejection
/// on 32-bit draws, taking the low half of each 64-bit output first.
pub(super) fn shuffle<T>(items: &mut [T]) {
    let mut state = 35399562948360463058890781895381311971u128;
    let mut high = None;
    for i in (1..items.len()).rev() {
        let limit = u32::try_from(i).unwrap();
        let mask = u32::MAX >> limit.leading_zeros();
        loop {
            let draw = high.take().unwrap_or_else(|| {
                state = state
                    .wrapping_mul(47026247687942121848144207491837523525)
                    .wrapping_add(87136372517582989555478159403783844777);
                let word =
                    ((state >> 64) as u64 ^ state as u64).rotate_right((state >> 122) as u32);
                high = Some((word >> 32) as u32);
                word as u32
            }) & mask;
            if draw <= limit {
                items.swap(i, draw as usize);
                break;
            }
        }
    }
}
