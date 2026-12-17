//! Signed impulses into registered ports. Only measured words settle hypotheses.
use morph::experimental::rank::{Certificate, certify, infer, next_word};

// Each trial calibrates e1, cancels it, then issues two independent commands.
const EDGE: usize = 4;
const PROBE: usize = 8;
const N: usize = PROBE + 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Corrupt,
    Transient,
    Dormant,
    Coupled,
    Shifted,
    Hidden,
}
use Case::*;
const CASES: [Case; 6] = [Corrupt, Transient, Dormant, Coupled, Shifted, Hidden];

#[derive(Clone, Copy, Debug)]
enum Probe {
    Positive,
    Negative,
    Sham,
    Withheld,
}
impl Probe {
    fn dose(self) -> i64 {
        match self {
            Self::Positive => 1,
            Self::Negative => -1,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy)]
struct Plant {
    state: [i64; 5],
}
impl Plant {
    fn new() -> Self {
        Self {
            state: [0, 0, 0, 0, 1],
        }
    }
    fn read(&mut self, case: Case, tick: usize, probe: Probe) -> i64 {
        let [x, y, z, _, hidden] = self.state;
        let post = tick >= EDGE;
        let coupled = post && matches!(case, Coupled | Shifted);
        let pole = if post && case == Shifted { 2 } else { -1 };
        self.state = [
            x,
            pole * y + i64::from(coupled) * x,
            0,
            z,
            hidden * if post && case == Hidden { 4 } else { 3 },
        ];
        self.state[0] += match tick {
            0 => 1,
            3 => -1,
            PROBE => probe.dose(),
            _ => 0,
        };
        let mut bad_read = 0;
        if tick == EDGE {
            match case {
                Corrupt => bad_read = 1,
                Transient => self.state[2] += 1,
                _ => self.state[1] += 1,
            }
        }
        self.state[..4].iter().sum::<i64>() + bad_read
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    candidates: u8,
    forecast: Option<i64>,
    observed: i64,
}
fn replay(case: Case, probe: Probe) -> [Row; N] {
    let mut actual = Plant::new();
    let mut models = [Plant::new(); CASES.len()];
    let mut candidates = (1 << CASES.len()) - 1;
    std::array::from_fn(|t| {
        let mut values = [0; CASES.len()];
        let mut unanimous = true;
        let mut first = None;
        for (j, model) in models.iter_mut().enumerate() {
            if candidates & (1 << j) == 0 {
                continue;
            }
            values[j] = model.read(CASES[j], t, probe);
            unanimous &= *first.get_or_insert(values[j]) == values[j];
        }
        let forecast = first.filter(|_| unanimous);
        let observed = actual.read(case, t, probe);
        for (j, value) in values.iter().enumerate() {
            if *value != observed {
                candidates &= !(1 << j);
            }
        }
        Row {
            candidates,
            forecast,
            observed,
        }
    })
}

fn names(mask: u8) -> impl Iterator<Item = Case> {
    CASES
        .into_iter()
        .enumerate()
        .filter_map(move |(j, c)| (mask & (1 << j) != 0).then_some(c))
}

pub(super) fn run() {
    println!(
        "Impulse port: one registered edge command at tick {EDGE}, e1 challenge at {PROBE}; after each command read H=(1,1,1,1,0). char(A)=(E-1)(E-p)E²(E-h); old p=-1,h=3. Old e1 reach=span(e1), observable rows span e1*..e4*, e5 invisible. Reference H A^k e1=[1,1,1,...], law E-1, rank 1. Candidate IDs name compatible registered plants, not hidden truth."
    );
    for case in CASES {
        let sham = replay(case, Probe::Sham);
        for probe in [
            Probe::Positive,
            Probe::Negative,
            Probe::Sham,
            Probe::Withheld,
        ] {
            let rows = replay(case, probe);
            let targets = &rows[PROBE..];
            let refused = targets.iter().filter(|r| r.forecast.is_none()).count();
            let loss: i64 = targets
                .iter()
                .filter_map(|r| r.forecast.map(|v| (v - r.observed).abs()))
                .sum();
            let settled = rows.iter().position(|r| r.candidates.count_ones() == 1);
            println!(
                "Impulse {case:?}/{probe:?}: after first={:?} final={:?}, unique after receipt={settled:?}, issued/refused={}/{refused} issued-L1={loss}; reads={N} challenge contacts={} disruption={}",
                names(rows[EDGE].candidates).collect::<Vec<_>>(),
                names(rows[N - 1].candidates).collect::<Vec<_>>(),
                targets.len() - refused,
                usize::from(!matches!(probe, Probe::Withheld)),
                probe.dose().abs()
            );
            if probe.dose() == 0 {
                continue;
            }
            // Diagnostic only: a second, independently run sham is NOT a reader input.
            let kernel: [i64; N - PROBE] =
                std::array::from_fn(|k| rows[PROBE + k].observed - sham[PROBE + k].observed);
            let law = infer(&kernel[..4], 2)
                .expect("registered e1 port has at most two poles")
                .law;
            let d = law.len() - 1;
            let minor = certify(&kernel[..2 * d - 1], 0).expect("small exact signed minor");
            assert!(matches!(minor, Certificate::AtLeast { order, .. } if order==d));
            let errors = (4..kernel.len())
                .filter(|&k| next_word(&law, &kernel[..k]) != Some(kernel[k]))
                .count();
            println!(
                "  paired signed response={kernel:?}; minimal visible law (oldest first)={law:?}, Hankel rank={d}, held-out misses={errors}/4; diagnostic also uses the sham's {N} reads"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_stride_two_kernel_hides_the_coupling_even_after_a_real_probe() {
        let kernel = |case, probe| {
            let driven = replay(case, probe);
            let sham = replay(case, Probe::Sham);
            std::array::from_fn::<_, 8, _>(|i| {
                driven[PROBE + i].observed - sham[PROBE + i].observed
            })
        };
        for probe in [Probe::Positive, Probe::Negative] {
            let base = kernel(Dormant, probe);
            let changed = kernel(Coupled, probe);
            assert!(base.iter().step_by(2).eq(changed.iter().step_by(2)));
            assert_ne!(base[1], changed[1]);
            assert_eq!(changed[2..], changed[..6]);
            assert_eq!(
                kernel(Shifted, probe)[..4],
                [1, 2, 4, 8].map(|v| v * probe.dose())
            );
        }
    }
    #[test]
    fn only_an_independent_signed_challenge_exposes_the_coupling() {
        for probe in [
            Probe::Positive,
            Probe::Negative,
            Probe::Sham,
            Probe::Withheld,
        ] {
            let a = replay(Dormant, probe);
            let b = replay(Coupled, probe);
            assert_eq!(a[..=PROBE], b[..=PROBE]);
            if probe.dose() == 0 {
                assert_eq!(a, b);
            } else {
                assert_eq!(a[PROBE + 1].forecast, None);
                assert_eq!(b[PROBE + 1].observed - a[PROBE + 1].observed, probe.dose());
                assert_eq!(
                    names(b[PROBE + 1].candidates).collect::<Vec<_>>(),
                    [Coupled]
                );
            }
        }
    }
    #[test]
    fn equal_excursions_at_onset_do_not_identify_a_plant() {
        let a = replay(Dormant, Probe::Positive);
        for case in CASES {
            assert_eq!(a[..=EDGE], replay(case, Probe::Positive)[..=EDGE]);
        }
        assert_eq!(a, replay(Hidden, Probe::Positive));
        let transient = replay(Transient, Probe::Positive);
        let corrupt = replay(Corrupt, Probe::Positive);
        assert_eq!(transient[EDGE + 1].observed, 1);
        assert_eq!(corrupt[EDGE + 1].observed, 0);
        assert_eq!(transient[EDGE + 2].observed, 0);
        assert_eq!(a[EDGE + 2].observed, 1);
        assert_eq!(replay(Shifted, Probe::Positive)[EDGE + 1].observed, 2);
    }
}
