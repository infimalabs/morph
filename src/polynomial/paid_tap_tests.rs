use super::repeated_taps;
use crate::paid_read::price_read;

const M: usize = 6;
const MISS: usize = M;
const REPLIES: usize = (M + 1) * (M + 1);
const WRONG: u64 = 12;
const TWO: u64 = 5;
const THREE: u64 = 3;
const DEADLINE: u8 = 3;
const SECOND_FETCH_TIME: u8 = 1;
const LAST_START: u8 = DEADLINE - SECOND_FETCH_TIME;
const EXPIRED: u8 = DEADLINE + 1;

#[derive(Clone, Copy)]
enum Buy {
    Stop,
    Two,
    Three,
    Both,
    AfterThree,
    CopiedThree,
    Direct,
}

#[derive(Clone, Copy)]
struct Trace {
    opening: usize,
    reply: [usize; 2],
    fee: u64,
}

fn retrieve(opening: usize, [two, three]: [usize; 2], arrival: u8, buy: Buy) -> Trace {
    let timely = if arrival <= DEADLINE { three } else { MISS };
    let (reply, fee) = match buy {
        Buy::Stop => ([MISS, MISS], 0),
        Buy::Two => ([two, MISS], TWO),
        Buy::Three => ([MISS, timely], THREE),
        Buy::Both => ([two, timely], TWO + THREE),
        Buy::AfterThree if arrival <= LAST_START => ([two, three], THREE + TWO),
        Buy::AfterThree => ([MISS, timely], THREE),
        Buy::CopiedThree => ([timely, timely], 2 * THREE),
        Buy::Direct => ([opening, MISS], 8),
    };
    Trace {
        opening,
        reply,
        fee,
    }
}

fn bill<const N: usize>(b: usize, arrivals: [u8; N], buy: Buy) -> u64 {
    // Generate both taps from each native opening before deciding what to retrieve.
    let sealed: [_; M] = std::array::from_fn(|a| repeated_taps(M, [a, b], [2, 3]));
    let worlds =
        arrivals.map(|at| std::array::from_fn::<_, M, _>(|a| retrieve(a, sealed[a], at, buy)));
    let mass = (M * N) as u64;
    let mut table = [[0; M]; REPLIES];
    let mut fees = 0;
    for world in worlds.iter().flatten() {
        let [i, j] = world.reply;
        for (a, loss) in table[i * (M + 1) + j].iter_mut().enumerate() {
            if a != world.opening {
                *loss += WRONG;
            }
        }
        fees += world.fee;
    }
    let priced = price_read(&table, mass, 0).unwrap();
    assert_eq!(priced.stop, 10 * mass);
    // Literal referee: for each delivered answer try every possible action
    // against every compatible world, with no joint table or row minima API.
    let literal: u64 = (0..=M)
        .flat_map(|i| (0..=M).map(move |j| [i, j]))
        .map(|reply| {
            (0..M)
                .map(|guess| {
                    worlds
                        .iter()
                        .flatten()
                        .filter(|w| w.reply == reply && w.opening != guess)
                        .count() as u64
                        * WRONG
                })
                .min()
                .unwrap()
        })
        .sum();
    assert_eq!(priced.informed, literal);
    priced.informed + fees
}

#[test]
fn paid_clock_taps_are_complementary_but_copies_are_not() {
    let plan = [
        Buy::Stop,
        Buy::Two,
        Buy::Three,
        Buy::Both,
        Buy::AfterThree,
        Buy::CopiedThree,
        Buy::Direct,
    ];
    for b in 0..M {
        assert_eq!(
            plan.map(|buy| bill(b, [LAST_START], buy)),
            [10, 11, 11, 8, 8, 14, 8].map(|x| x * M as u64)
        );
    }
}

#[test]
fn paid_clock_taps_can_buy_after_success_but_not_after_the_cutoff() {
    for b in 0..M {
        let mut eight = [EXPIRED; 8];
        eight[..5].fill(LAST_START);
        assert_eq!(bill(b, eight, Buy::Stop), 80 * M as u64);
        assert_eq!(bill(b, eight, Buy::Both), 82 * M as u64); // 41/4
        assert_eq!(bill(b, eight, Buy::AfterThree), 79 * M as u64);
        assert_eq!(bill(b, eight, Buy::Direct), 64 * M as u64);

        let five = [LAST_START, LAST_START, LAST_START, EXPIRED, EXPIRED];
        assert_eq!(bill(b, five, Buy::AfterThree), bill(b, five, Buy::Stop));
        let below = [LAST_START, LAST_START, EXPIRED, EXPIRED, EXPIRED];
        assert!(bill(b, below, Buy::AfterThree) > bill(b, below, Buy::Stop));

        // Still visible for the last action, but no time to fetch the other tap.
        eight[..5].fill(DEADLINE);
        assert_eq!(bill(b, eight, Buy::AfterThree), 94 * M as u64);
        assert_eq!(bill(b, eight, Buy::AfterThree), bill(b, eight, Buy::Three));
        assert_eq!(bill(b, eight, Buy::Both), 82 * M as u64);
    }
}
