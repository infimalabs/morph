//! Offline reference for identical requests without deadlines or permission changes.
use super::{TARIFF, WAIT_PRICE};

fn dispatch_price() -> u64 {
    // Each batch returns the same single byte to every requester.
    u64::from(TARIFF.fixed) + u64::from(TARIFF.byte)
}

pub(super) fn offline(arrivals: &[u64]) -> u64 {
    let mut prefix = vec![0; arrivals.len() + 1];
    for (end, &now) in arrivals.iter().enumerate() {
        let mut delay = 0;
        let mut best = u64::MAX;
        for start in (0..=end).rev() {
            delay += (now - arrivals[start]) * WAIT_PRICE;
            if start == 0 || arrivals[start - 1] != arrivals[start] {
                best = best.min(prefix[start] + dispatch_price() + delay);
            }
        }
        prefix[end + 1] = best;
    }
    prefix[arrivals.len()]
}

pub(super) fn explain() {
    for arrivals in [&[0][..], &[0, 1][..]] {
        let immediate = dispatch_price() * arrivals.len() as u64;
        let with_wait = offline(arrivals);
        println!(
            "identical single-byte requests {arrivals:?}: issue on arrival={immediate}, offline={with_wait} (before constant transit)"
        );
    }
}
