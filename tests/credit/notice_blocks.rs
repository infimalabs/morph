//! Block i has i intervening forced payments. The message format and
//! schedule of distances are public; no prefix tree over lock strings.
use super::*;

const BLOCKS: usize = 9;
const EPOCH: u32 = 17;
type Locks = [bool; BLOCKS];

fn pack(locks: Locks, skip: usize) -> Vec<u8> {
    let mut bytes = EPOCH.to_le_bytes().to_vec();
    for chunk in locks[skip..].chunks(8) {
        let mut byte = 0;
        for (i, &a) in chunk.iter().enumerate() {
            byte |= u8::from(a) << i;
        }
        bytes.push(byte);
    }
    bytes
}

#[derive(Clone, Copy)]
struct Issuer<'a> {
    paid: i64,
    skip: usize,
    notice: Option<&'a [u8]>,
}

impl<'a> Issuer<'a> {
    fn receive(frame: &'a [u8], skip: usize, on_time: bool) -> Self {
        let notice = frame
            .strip_prefix(&EPOCH.to_le_bytes()[..])
            .filter(|bits| on_time && bits.len() == (BLOCKS - skip).div_ceil(8));
        Self {
            paid: 0,
            skip,
            notice,
        }
    }

    fn split(&self, block: usize, visible: &[Offer]) -> i64 {
        let announced = visible.get(block + 1).map(|offer| offer.3 == A);
        let last_a = announced.or_else(|| {
            let i = block - self.skip;
            Some(self.notice?[i / 8] & (1 << (i % 8)) != 0)
        });
        // At block boundaries the ideal cumulative payment is integral.
        // Without advice, catch up if behind; otherwise break ties toward B.
        let due = (block * (block + 1) / 2) as i64;
        i64::from(last_a.map_or(self.paid < due, |a| !a))
    }
}

fn replay(
    locks: Locks,
    h: usize,
    frame: &[u8],
    skip: usize,
    on_time: bool,
) -> (i64, [i64; BLOCKS]) {
    let mut issuer = Issuer::receive(frame, skip, on_time);
    let mut tape = Vec::new();
    let mut peak = 0;
    let mut openings = [0; BLOCKS];
    for (block, last) in locks.into_iter().enumerate() {
        let start = tape.len();
        tape.push(SPLIT);
        tape.extend(std::iter::repeat_n(FORCED, block));
        tape.push(lock(last));
        let visible = &tape[start..tape.len().min(start + h + 1)];
        let next = issuer.split(block, visible);
        // Restart at the split with just the original arrival, paid count
        // and public cursor. A missed opening cutoff stays missed.
        issuer = Issuer {
            paid: issuer.paid,
            ..Issuer::receive(frame, skip, on_time)
        };
        openings[block] = issuer.split(block, visible);
        assert_eq!(openings[block], next);
        for t in start..tape.len() {
            let a = if t == start {
                openings[block]
            } else {
                i64::from(tape[t].3 == A)
            };
            assert!(legal(tape[t].3, a, 1 - a));
            issuer.paid += a;
            peak = peak.max(Ledger::at(&tape[..=t]).error(issuer.paid));
        }
        if issuer.notice.is_some() || h >= BLOCKS {
            assert_eq!(Ledger::at(&tape).error(issuer.paid), 0);
        }
    }
    (peak, openings)
}

#[test]
fn nested_grant_notice_pays_for_only_unseen_locks() {
    let locks = std::array::from_fn(|i| i % 2 == 0);
    let full = pack(locks, 0);
    let expected = locks.map(|a| i64::from(!a));
    for h in 0..=BLOCKS {
        let compact = pack(locks, h);
        let (peak, splits) = replay(locks, h, &compact, h, true);
        assert_eq!(splits, expected);
        assert_eq!(peak, UNIT / 2);
        assert_eq!(replay(locks, h, &full, 0, true), (peak, splits));
    }
    let h = 1;
    let compact = pack(locks, h);
    let mut stale = compact.clone();
    stale[0] ^= 1;
    let skip = replay(locks, h, &[], h, false);
    assert_eq!((skip.0, skip.1[1], expected[1]), (UNIT, 0, 1));
    assert_eq!(replay(locks, h, &stale, h, true), skip);
    assert_eq!(replay(locks, h, &compact, h, false), skip);
    let preview = replay(locks, BLOCKS, &[], BLOCKS, false);
    assert_eq!(preview, (UNIT / 2, expected));
    let fee = compact.len() as i64;
    let extra = (BLOCKS - h) as i64;
    let bills = [
        UNIT / 2 + fee,
        UNIT / 2 + full.len() as i64,
        skip.0,
        preview.0 + extra,
        skip.0 + fee,
    ];
    println!("compact {compact:?}, full {full:?}; compact/full/skip/preview/late bills {bills:?}");
    assert_eq!(bills, [13, 14, 16, 16, 21]);
    // With eight releases visible the last lock alone needs a bit.
    // It still occupies the same payload byte as all eight hidden at h=1.
    assert_eq!(pack(locks, BLOCKS - 1).len(), compact.len());
}
