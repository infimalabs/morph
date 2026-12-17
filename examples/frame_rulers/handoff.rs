//! Bounded exact fixture. Matrix columns are tested on a basis, not just on the running seed.
use morph::experimental::{
    frame::{FrameStep, SixRegister},
    rank::{LevelClock, LevelRead, Residues},
};
use morph::ring::Plastic;

type State = [i64; 2];
type Map = [State; 2];
const A: Map = [[0, 1], [1, 1]]; // one Fibonacci tick
const B: Map = [[2, 1], [1, 1]]; // two ticks in reversed coordinate order
const H: Map = [[0, 1], [1, 0]];
fn apply(m: Map, x: State) -> State {
    m.map(|r| r[0] * x[0] + r[1] * x[1])
}
fn advance(mut x: State, m: Map, n: usize) -> State {
    for _ in 0..n {
        x = apply(m, x);
    }
    x
}

#[derive(Clone, Copy)]
struct Clock {
    tick: Map,
    stride: usize,
    phase: Option<usize>,
    output: usize,
}
const FINE: Clock = Clock {
    tick: A,
    stride: 1,
    phase: Some(0),
    output: 0,
};
const COARSE: Clock = Clock {
    tick: B,
    stride: 2,
    phase: Some(0),
    output: 1,
};
#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    UnknownPhase,
    OffGrid,
    DifferentUpdate,
    DifferentOutput,
}
impl Clock {
    fn marked(self, t: usize) -> Result<bool, Refusal> {
        Ok(t % self.stride == self.phase.ok_or(Refusal::UnknownPhase)?)
    }
}
#[derive(Clone, Copy)]
struct Run {
    clock: Clock,
    stamp: usize,
    state: State,
}
impl Run {
    fn transfer(self, to: Clock) -> Result<Self, Refusal> {
        let from = self.clock;
        if !from.marked(self.stamp)? || !to.marked(self.stamp)? {
            return Err(Refusal::OffGrid);
        }
        // Product is a common interval for the declared 1:2 pair in both directions.
        for e in [[1, 0], [0, 1]] {
            let h = apply(H, e);
            if apply(H, advance(e, from.tick, to.stride)) != advance(h, to.tick, from.stride) {
                return Err(Refusal::DifferentUpdate);
            }
            if e[from.output] != h[to.output] {
                return Err(Refusal::DifferentOutput);
            }
        }
        Ok(Self {
            clock: to,
            stamp: self.stamp,
            state: apply(H, self.state),
        })
    }
    fn at(self, target: usize) -> Result<Self, Refusal> {
        if !self.clock.marked(target)? {
            return Err(Refusal::OffGrid);
        }
        let delta = target.checked_sub(self.stamp).expect("future target");
        Ok(Self {
            state: advance(self.state, self.clock.tick, delta / self.clock.stride),
            stamp: target,
            ..self
        })
    }
    fn read(self) -> i64 {
        self.state[self.clock.output]
    }
}
#[derive(Debug)]
struct Promise {
    issued: usize,
    target: usize,
    value: i64,
}
impl Promise {
    fn issue(run: Run, t: usize) -> Result<Self, Refusal> {
        Ok(Self {
            issued: run.stamp,
            target: t,
            value: run.at(t)?.read(),
        })
    }
}

#[test]
fn handoff_keeps_pending_events_through_the_round_trip() {
    let seed = Run {
        clock: FINE,
        stamp: 0,
        state: [2, 3],
    };
    let mut current = seed;
    let mut queue = Vec::new();
    let mut settled = Vec::new();
    for physical in 0..=10 {
        if current.clock.marked(physical).unwrap() {
            current = current.at(physical).unwrap();
        }
        match physical {
            0 => {
                for t in [3, 4, 7] {
                    queue.push(Promise::issue(current, t).unwrap());
                }
            }
            2 => {
                current = current.transfer(COARSE).unwrap();
                assert!(matches!(Promise::issue(current, 3), Err(Refusal::OffGrid)));
                queue.push(Promise::issue(current, 8).unwrap());
            }
            6 => {
                current = current.transfer(FINE).unwrap();
                queue.push(Promise::issue(current, 9).unwrap());
            }
            _ => (),
        }
        let raw = seed.at(physical).unwrap().read();
        if current.stamp == physical {
            assert_eq!(current.read(), raw);
        }
        queue.retain(|p| {
            if p.target != physical {
                return true;
            }
            let residual = p.value - raw;
            println!(
                "issued={} physical target={} settlement={} timing error={} value error={residual}",
                p.issued,
                p.target,
                physical,
                physical - p.target
            );
            assert_eq!(residual, 0);
            settled.push((p.issued, p.target));
            false
        });
    }
    assert_eq!(settled, [(0, 3), (0, 4), (0, 7), (2, 8), (6, 9)]);
    assert!(queue.is_empty());
}
#[test]
fn handoff_refuses_wrong_law_units_or_unmarked_phase() {
    let r = Run {
        clock: FINE,
        stamp: 2,
        state: [3, 5],
    };
    for (bad, reason) in [
        (Clock { tick: A, ..COARSE }, Refusal::DifferentUpdate),
        (
            Clock {
                output: 0,
                ..COARSE
            },
            Refusal::DifferentOutput,
        ),
        (
            Clock {
                phase: Some(1),
                ..COARSE
            },
            Refusal::OffGrid,
        ),
        (
            Clock {
                phase: None,
                ..COARSE
            },
            Refusal::UnknownPhase,
        ),
    ] {
        assert_eq!(r.transfer(bad).err(), Some(reason));
    }
    // Two unmarked tapes agree at both native indices. They place native zero at
    // physical 0 or 1. A common scalar target at physical 4 separates the clocks.
    let seed = [2, 3];
    let native_prefix = |epoch: usize| [epoch, epoch + 2].map(|t| advance(seed, A, t - epoch)[0]);
    assert_eq!(native_prefix(0), native_prefix(1));
    assert_ne!(advance(seed, A, 4)[0], advance(seed, A, 3)[0]);
}

#[test]
fn a_deleted_mark_is_one_moving_direction_not_four_independent_ranges() {
    let plastic = FrameStep::Plastic;
    let mut small = [37, 53, 65];
    let mut full: [[i64; 4]; 11] = std::array::from_fn(|i| [37, 53, 54 + i as i64, 65]);
    let law = [-1, -1, 0, 0, 1];
    for elapsed in 0..=12 {
        // Restart with only the current small clock, the date and the insertion site.
        let [a, b, c] = (0..elapsed).fold(small, |s, _| plastic.undo_vector(s).unwrap());
        let rows = [(a, 0), (b, 0), (0, 1), (c, 0)].map(|(base, coefficient)| LevelRead {
            baseline: base.into(),
            coefficient,
        });
        let mut lifted = LevelClock::from_window(&law, &rows).unwrap();
        for _ in 0..elapsed {
            lifted.step().unwrap();
        }
        for (h, actual) in (54..65).zip(&full) {
            let prediction = lifted.window().map(|row| row.at(h).unwrap());
            assert!(prediction.eq(actual.map(i128::from)));
        }
        if elapsed == 12 {
            let all = Residues::all(6).unwrap();
            for (row, slope) in lifted.window().zip([3, 3, 2, 4]) {
                assert_eq!(row.coefficient, i128::from(slope));
                assert!(all.affine(slope, 0).count() < 6);
            }
            for (h, &[x, y, z, _]) in (54..65).zip(&full) {
                assert_eq!(y - x, 77);
                let reading = x - z + 257;
                assert_eq!(all.observe(1, reading).unwrap().unique(), Some(h % 6));
                assert_eq!((y - x).pow(2) * reading, 77 * 77 * h);
            }
            assert_eq!(full[0].map(|x| x % 6), full[6].map(|x| x % 6));
            assert_ne!(full[0], full[6]);
            break;
        }
        small = plastic.vector(small).unwrap();
        for state in &mut full {
            let [a, b, c, d] = *state;
            *state = [b, c, d, a + b];
        }
    }
}

// A linear reading of two cubic rows. The weights need not be positive
// or normalized: the golden step can take a reader through infinity.
fn read_rows(SixRegister([a, b]): SixRegister, [s, t]: State) -> [i64; 3] {
    std::array::from_fn(|i| s * a[i] + t * b[i])
}

#[test]
fn the_same_six_slots_move_the_hidden_mark_or_its_reader() {
    // Clock order (a,b,c) is row order (a,c,b).
    let mut register = SixRegister([[37, 0, 53], [0, 1, 0]]);
    let plastic = FrameStep::Plastic;
    for elapsed in 0..=12 {
        for h in 54..74 {
            let direct = (0..elapsed).fold([37, 53, h], |s, _| plastic.vector(s).unwrap());
            let [a, c, b] = read_rows(register, [1, h]);
            assert_eq!([a, b, c], direct);
            let error = c - a - b;
            let [u, v] = apply(A, [a, b]);
            assert_eq!(plastic.vector(direct), Some([u, v + error, v]));
        }
        for lens in [[1, 0], [0, 1], [1, 3], [2, 1]] {
            assert_eq!(
                read_rows(register.golden_step().unwrap(), lens),
                read_rows(register, apply(A, lens))
            );
        }
        register = register.plastic_step().unwrap();
    }
}

#[test]
fn the_lost_product_term_is_also_the_next_measurement() {
    // Each column is independent for these probes. Count how many
    // distinct inputs are invisible, including at composite moduli.
    for m in (2..=12).chain([25]) {
        for h in 0..m {
            let delta = 1 + h - h * h;
            let mut hidden = 0;
            for a in 0..m {
                for b in 0..m {
                    let x = SixRegister([[a, 0, 0], [b, 0, 0]]);
                    let z = read_rows(x, [1, h])[0] % m;
                    let after = read_rows(x.golden_step().unwrap(), [1, h])[0] % m;
                    assert_eq!((after - h * z - delta * b).rem_euclid(m), 0);
                    hidden += i64::from((z, after) == (0, 0));
                }
            }
            let corrections = Residues::all(m).unwrap().affine(delta, 0).count();
            assert_eq!(hidden * corrections, m);
        }
    }
}

#[test]
fn a_mixed_unit_tumbles_without_losing_a_lattice_point() {
    // U = 1 + φρ. Build U and its inverse from the two native moves.
    // Independent check: the lens form s²+st−t² scales by ρ⁻².
    let combine = |x: SixRegister, y: SixRegister, sign: i64| {
        SixRegister(std::array::from_fn(|i| {
            std::array::from_fn(|j| x.0[i][j] + sign * y.0[i][j])
        }))
    };
    // h=3, δ=−5. Propagate just (z,w) modulo 25, not a lift of B.
    let update = |[z, w]: [[i64; 3]; 2]| {
        let add_rho = |base: [i64; 3], row: [i64; 3]| {
            let [a, b, c] = row;
            let next = [c, a + c, b];
            std::array::from_fn(|j| (base[j] + next[j]).rem_euclid(25))
        };
        [
            add_rho(z, std::array::from_fn(|i| 3 * z[i] + w[i])),
            add_rho(w, std::array::from_fn(|i| -5 * z[i] - 2 * w[i])),
        ]
    };
    let project = |x: SixRegister| {
        [
            read_rows(x, [1, 3]).map(|n| n.rem_euclid(25)),
            x.0[1].map(|n| (-5 * n).rem_euclid(25)),
        ]
    };
    let norm = |SixRegister(rows): SixRegister| {
        let [s, t] = rows.map(|row| Plastic(row.map(i128::from)));
        let sum = s.checked_add(t).unwrap();
        s.checked_mul(sum)
            .unwrap()
            .checked_sub(t.checked_mul(t).unwrap())
            .unwrap()
    };
    for slot in 0..6 {
        let mut x = SixRegister([[0; 3]; 2]);
        x.0[slot / 3][slot % 3] = 1;
        let start = x;
        let mut compressed = project(x);
        for _ in 0..12 {
            let y = combine(x, x.plastic_step().unwrap().golden_step().unwrap(), 1);
            compressed = update(compressed);
            assert_eq!(compressed, project(y));
            assert_eq!(
                norm(y).checked_mul_rho().unwrap().checked_mul_rho(),
                Some(norm(x))
            );
            x = y;
        }
        for _ in 0..12 {
            let y = combine(x, x.plastic_step().unwrap().undo_golden().unwrap(), -1);
            x = y.plastic_step().unwrap().plastic_step().unwrap();
        }
        assert_eq!(x, start);
    }
}

#[test]
fn two_29_step_averages_pass_just_one_of_six_readings() {
    fn half(x: SixRegister, step: fn(SixRegister) -> Option<SixRegister>, n: usize) -> SixRegister {
        let y = (0..n).fold(x, |u, _| step(u).unwrap());
        SixRegister(std::array::from_fn(|i| {
            std::array::from_fn(|j| (30 * (x.0[i][j] + y.0[i][j])).rem_euclid(59))
        }))
    }
    let project = |x, golden_ticks| {
        let plastic = half(x, SixRegister::plastic_step, 29);
        half(plastic, SixRegister::golden_step, golden_ticks)
    };
    let read = |x, h, r: i64| {
        let [a, b, c] = read_rows(x, [1, h]);
        (a + r * (b + r * c)).rem_euclid(59)
    };
    for i in 0..6 {
        let mut x = SixRegister([[0; 3]; 2]);
        x.0[i / 3][i % 3] = 1;
        let y = project(x, 29);
        assert_eq!(project(y, 29), y);
        for h in [26, 34] {
            for r in [4, 13, 42] {
                let expected = if (h, r) == (26, 4) { read(x, h, r) } else { 0 };
                assert_eq!(read(y, h, r), expected);
            }
        }
    }
    // One step short, even projecting twice changes the reading of unity.
    let one = SixRegister([[1, 0, 0], [0; 3]]);
    let short = project(one, 28);
    assert_ne!(read(short, 26, 4), read(project(short, 28), 26, 4));
}
