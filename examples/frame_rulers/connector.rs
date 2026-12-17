//! Calibrate a held linear map from scalar traces. Exponents are (golden, plastic).
use crate::exact::{Q, int};
use morph::experimental::frame::SixRegister;
use std::array::from_fn;

const ONE: SixRegister = SixRegister([[1, 0, 0], [0; 3]]);

fn basis(i: usize) -> SixRegister {
    let mut x = [[0; 3]; 2];
    x[i / 3][i % 3] = 1;
    SixRegister(x)
}

fn shift(mut x: SixRegister, [g, p]: [i32; 2]) -> SixRegister {
    for _ in 0..g.abs() {
        x = if g < 0 {
            x.undo_golden()
        } else {
            x.golden_step()
        }
        .unwrap();
    }
    for _ in 0..p.abs() {
        x = if p < 0 {
            x.undo_plastic()
        } else {
            x.plastic_step()
        }
        .unwrap();
    }
    x
}

#[derive(Clone, Copy)]
struct Probe {
    input: [i32; 2],
    reader: [i32; 2],
}

// For each factor, first use all matched powers, then hold the input at one
// and advance just the reader. Keep the 21 fully matched pairs as a prefix.
fn plan() -> [Probe; 36] {
    let powers = |i: usize, matched: usize| {
        if i < matched {
            (i as i32, -(i as i32))
        } else {
            (0, (i - matched + 1) as i32)
        }
    };
    from_fn(|i| {
        let (g, p) = match i {
            0..21 => (i / 7, i % 7),
            21..28 => (3, i - 21),
            _ => ((i - 28) / 2, 7 + i % 2),
        };
        let (a, c) = powers(g, 3);
        let (b, d) = powers(p, 7);
        Probe {
            input: [a, b],
            reader: [c, d],
        }
    })
}

impl Probe {
    fn parse(s: &str) -> Result<Self, &'static str> {
        let mut powers = s.split(',');
        let err = "expected four powers a,b,c,d in -6..=6";
        let mut power = || {
            powers
                .next()
                .and_then(|v| v.parse().ok())
                .filter(|v| (-6..=6).contains(v))
                .ok_or(err)
        };
        let input = [power()?, power()?];
        let reader = [power()?, power()?];
        if powers.next().is_some() {
            return Err(err);
        }
        Ok(Self { input, reader })
    }

    fn read(self, map: impl FnOnce(SixRegister) -> SixRegister) -> i128 {
        shift(map(shift(ONE, self.input)), self.reader).total_trace()
    }

    // Coefficients of Tr(v T(u)) on the row-major entries of T.
    fn row(self) -> [i128; 36] {
        let u = shift(ONE, self.input).0;
        let trace: [_; 6] = from_fn(|i| shift(basis(i), self.reader).total_trace());
        from_fn(|i| trace[i / 6] * i128::from(u.as_flattened()[i % 6]))
    }
}

// Each pivot stores a normalized equation on the 36 map entries and its answer.
// Stop at the first missing pivot: this question still needs an observation.
type Equation = ([Q; 36], Q);
struct Calibration([Option<Equation>; 36]);
const OVERFLOW: &str = "exact reduction exceeded i128";

#[derive(Debug, PartialEq)]
enum Advice<'a> {
    Known(Q),
    Read { key: &'a str, scale: Q, offset: Q },
    NoSingleRead,
}

impl Calibration {
    fn reduce(&self, row: &mut [Q; 36]) -> Result<(Option<usize>, Q), crate::exact::Arithmetic> {
        let mut known = int(0);
        for (c, pivot) in self.0.iter().enumerate() {
            let factor = row[c];
            if factor == int(0) {
                continue;
            }
            let Some((weights, answer)) = pivot else {
                return Ok((Some(c), known));
            };
            for (x, y) in row[c..].iter_mut().zip(&weights[c..]) {
                *x = x.try_sub(factor.try_mul(*y)?)?;
            }
            known = known.try_add(factor.try_mul(*answer)?)?;
        }
        Ok((None, known))
    }

    fn record(&mut self, probe: Probe, y: i64) -> Result<(), &'static str> {
        let mut row = probe.row().map(int);
        let (missing, known) = self.reduce(&mut row).map_err(|_| OVERFLOW)?;
        let y = int(i128::from(y));
        if let Some(c) = missing {
            let d = row[c];
            for x in &mut row[c..] {
                *x = x.try_div(d).map_err(|_| OVERFLOW)?;
            }
            let residual = y.try_sub(known).map_err(|_| OVERFLOW)?;
            self.0[c] = Some((row, residual.try_div(d).map_err(|_| OVERFLOW)?));
        } else if known != y {
            return Err("inconsistent readings for one linear map");
        }
        Ok(())
    }

    fn answer(&self, weights: [i128; 36]) -> Result<Option<Q>, &'static str> {
        let (missing, known) = self.reduce(&mut weights.map(int)).map_err(|_| OVERFLOW)?;
        Ok(missing.is_none().then_some(known))
    }

    // After subtracting the held readings, a single new row must span the
    // question modulo those readings. Its first missing pivot fixes the scale.
    fn advise<'a>(&self, target: Probe, offers: &'a str) -> Result<Advice<'a>, &'static str> {
        let mut question = target.row().map(int);
        let (missing, known) = self.reduce(&mut question).map_err(|_| OVERFLOW)?;
        let mut advice = Advice::NoSingleRead;
        for key in offers.split('|') {
            let probe = Probe::parse(key)?;
            let Some(c) = missing else { continue };
            if advice != Advice::NoSingleRead {
                continue;
            }
            let mut row = probe.row().map(int);
            let (pivot, base) = self.reduce(&mut row).map_err(|_| OVERFLOW)?;
            if pivot != Some(c) {
                continue;
            }
            let scale = question[c].try_div(row[c]).map_err(|_| OVERFLOW)?;
            for (x, q) in row[c..].iter_mut().zip(&question[c..]) {
                let scaled = scale.try_mul(*x).map_err(|_| OVERFLOW)?;
                *x = q.try_sub(scaled).map_err(|_| OVERFLOW)?;
            }
            // Later pivots can still cancel the difference.
            let (left, rest) = self.reduce(&mut row).map_err(|_| OVERFLOW)?;
            if left.is_none() {
                let offset = scale
                    .try_mul(base)
                    .and_then(|y| known.try_sub(y))
                    .and_then(|x| x.try_add(rest))
                    .map_err(|_| OVERFLOW)?;
                advice = Advice::Read { key, scale, offset };
            }
        }
        Ok(missing.map_or(Advice::Known(known), |_| advice))
    }
}

fn print_value(x: Q) {
    let (n, d) = x.parts();
    print!("{n}");
    if d != 1 {
        print!("/{d}");
    }
}

// The identity and multiplication by 2φ both have total trace six at unity.
fn twice_golden(x: SixRegister) -> SixRegister {
    SixRegister(x.golden_step().unwrap().0.map(|r| r.map(|n| n * 2)))
}

pub(super) fn input(args: impl ExactSizeIterator<Item = String>) -> Result<(), &'static str> {
    if args.len() == 0 {
        println!("Does T pass its input through or multiply by 2φ?");
        println!("Reads 1–21 undo the input steps: both give 6.");
        println!("Read 22 keeps input 1 and steps only the reader by φ: 3 versus 18.");
        println!("Send φ^a ρ^b through T, multiply by φ^c ρ^d, then take the total trace.");
        println!("read\ta,b,c,d \tT(x)=x\tT(x)=2φx");
        for (i, p) in plan().into_iter().enumerate() {
            let [a, b] = p.input;
            let [c, d] = p.reader;
            let same = p.read(std::convert::identity);
            let other = p.read(twice_golden);
            println!("{}\t{a},{b},{c},{d} \t{same}\t{other}", i + 1);
        }
        println!("Append a,b,c,d=N per reading, then 'a,b,c,d=?' to ask a question.");
        println!("Append |a,b,c,d per available setting inside the quotes to budget one read.");
        return Ok(());
    }
    let mut held = Calibration([None; 36]);
    for arg in args {
        let (key, value) = arg
            .split_once('=')
            .ok_or("expected a,b,c,d=N or a,b,c,d=?")?;
        let p = Probe::parse(key)?;
        if value.starts_with('?') {
            let reply = if value == "?" {
                held.answer(p.row())?.map(Advice::Known)
            } else {
                let offers = value.strip_prefix("?|").ok_or("expected ?|a,b,c,d")?;
                Some(held.advise(p, offers)?)
            };
            print!("{key}=");
            match reply {
                Some(Advice::Known(x)) => print_value(x),
                Some(Advice::Read { key, scale, offset }) => {
                    print!("unknown; read {key}=N; answer = (");
                    print_value(scale);
                    print!(") * N + (");
                    print_value(offset);
                    print!(")");
                }
                Some(Advice::NoSingleRead) => print!("unknown; no single offer suffices"),
                None => print!("unknown"),
            }
            println!();
        } else {
            held.record(p, value.parse().map_err(|_| "expected i64 or ?")?)?;
        }
    }
    let rank = held.0.iter().flatten().count();
    let free = 36 - rank;
    println!("Independent readings: {rank}; free coefficients: {free}");
    if rank == 36 {
        println!("T (columns are images of 1, ρ, ρ², φ, φρ, φρ²):");
        for k in 0..36 {
            let value = held.answer(from_fn(|i| i128::from(i == k)))?.unwrap();
            print_value(value);
            print!("{}", if k % 6 == 5 { "\n" } else { " " });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exact::rank;

    #[test]
    fn undo_hides_a_gain_that_changes_the_next_decision() {
        let probes = plan();
        for p in &probes[..21] {
            assert_eq!(p.read(std::convert::identity), 6);
            assert_eq!(p.read(twice_golden), 6);
        }
        assert_eq!(probes[21].read(std::convert::identity), 3);
        assert_eq!(probes[21].read(twice_golden), 18);
    }

    #[test]
    fn recover_each_channel_from_actual_stepped_readings() {
        for k in 0..36 {
            let mut held = Calibration([None; 36]);
            for p in plan() {
                let y = p.read(|x| {
                    let mut out = [[0; 3]; 2];
                    out.as_flattened_mut()[k / 6] = x.0.as_flattened()[k % 6];
                    SixRegister(out)
                });
                held.record(p, i64::try_from(y).unwrap()).unwrap();
            }
            for j in 0..36 {
                let entry = held.answer(from_fn(|i| i128::from(i == j))).unwrap();
                assert_eq!(entry, Some(int(i128::from(j == k))));
            }
        }
    }

    #[test]
    fn keep_partial_answers_when_a_new_question_needs_one_more_reading() {
        let [home, next, double] =
            ["0,0,0,0", "0,0,1,0", "0,0,2,0"].map(|v| Probe::parse(v).unwrap());
        let mut held = Calibration([None; 36]);
        held.record(home, 6).unwrap();
        assert_eq!(held.answer(next.row()).unwrap(), None);
        held.record(double, 6).unwrap();
        assert_eq!(held.answer(next.row()).unwrap(), Some(int(0)));
        assert!(held.record(next, 1).is_err());
        held.record(next, 0).unwrap();
        assert_eq!(held.0.iter().flatten().count(), 2);
    }

    #[test]
    fn one_read_must_settle_the_question_not_just_increase_rank() {
        let [home, next, triple] =
            ["0,0,0,0", "0,0,1,0", "0,0,3,0"].map(|v| Probe::parse(v).unwrap());
        let mut held = Calibration([None; 36]);
        // Together these two suffice, but neither on its own.
        assert_eq!(
            held.advise(next, "0,0,0,0|0,0,3,0").unwrap(),
            Advice::NoSingleRead
        );
        held.record(home, 6).unwrap();
        let menu = "0,0,0,0|0,0,0,1|0,0,3,0|0,0,2,0";
        let Advice::Read { key, scale, offset } = held.advise(next, menu).unwrap() else {
            panic!("one golden reading should suffice");
        };
        assert_eq!(key, "0,0,3,0");
        let maps: [fn(SixRegister) -> SixRegister; 2] = [std::convert::identity, twice_golden];
        for map in maps {
            assert_eq!(int(next.read(map)), scale * int(triple.read(map)) + offset);
        }
        assert_eq!(held.answer(next.row()).unwrap(), None);
        assert!(held.advise(next, "0,0,2,0|bad").is_err());
        held.record(triple, 12).unwrap();
        assert_eq!(held.advise(next, menu).unwrap(), Advice::Known(int(3)));
        assert_eq!(held.0.iter().flatten().count(), 2);
    }

    #[test]
    fn a_later_pivot_can_make_an_offer_sufficient() {
        let [home, next, triple] =
            ["0,0,0,0", "0,0,0,1", "0,0,0,3"].map(|v| Probe::parse(v).unwrap());
        let mut held = Calibration([None; 36]);
        // Tr(ρ) = 0, so this pivot comes after the leading 6 shared by
        // the home and triple rows. Their difference is the held reading.
        held.record(next, 9).unwrap();
        let Advice::Read { scale, offset, .. } = held.advise(triple, "0,0,0,0").unwrap() else {
            panic!("the two plastic readings determine the third");
        };
        assert_eq!(scale, int(1));
        assert_eq!(offset, int(9));
        held.record(home, 6).unwrap();
        assert_eq!(held.answer(triple.row()).unwrap(), Some(int(15)));
    }

    #[test]
    fn both_shift_laws_recombine_on_either_side_away_from_unity() {
        for axis in 0..4 {
            let probe = |offset| {
                let mut powers = [-2, 2, 1, -3];
                powers[axis] += offset;
                let [a, b, c, d] = powers;
                Probe {
                    input: [a, b],
                    reader: [c, d],
                }
            };
            let mut held = Calibration([None; 36]);
            held.record(probe(0), 5).unwrap();
            held.record(probe(1), -8).unwrap();
            let next = probe(2 + axis as i32 % 2);
            assert_eq!(held.answer(next.row()).unwrap(), Some(int(-3)));
        }
    }

    #[test]
    fn moving_both_sides_of_a_map_with_a_known_symmetry() {
        for (gold, plastic, matched, full) in [
            (false, false, 21, 36),
            (true, false, 7, 18),
            (false, true, 3, 12),
            (true, true, 1, 6),
        ] {
            // Choose the free images of the basis over the commuting subfield.
            // The corresponding input powers pass through to the reader.
            let mut rows = plan().map(|p| {
                let [a, b] = p.input;
                let [c, d] = p.reader;
                Probe {
                    input: [if gold { 0 } else { a }, if plastic { 0 } else { b }],
                    reader: [
                        if gold { c + a } else { c },
                        if plastic { d + b } else { d },
                    ],
                }
                .row()
            });
            assert_eq!(rank(&mut rows[..21]), matched);
            assert_eq!(rank(&mut rows), full);
        }
    }
}
