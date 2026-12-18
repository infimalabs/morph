use super::*;

fn check(runs: &[Run]) -> Vec<u8> {
    let n = runs.iter().map(|r| r.ticks).sum();
    let mut tape = vec![0; n];
    Divider::new().fill(runs, &mut tape);

    // Round cumulative integer entitlements, not successive credit words.
    let (mut outer, mut inner, mut product) = (0, 0, 0);
    let mut at = 0;
    for r in runs {
        let start = at;
        let mut counts = [0; 3];
        for _ in 0..r.ticks {
            let before = (outer + 2) / 4;
            outer += r.outer;
            let arrival = (outer + 2) / 4 - before;
            let first = (inner + 2) / 4;
            inner += arrival * r.inner;
            let a = (inner + 2) / 4 - first;
            product += r.outer * r.inner;
            let id = if arrival == 0 { 2 } else { (1 - a) as usize };
            assert_eq!(tape[at], 1 << id);
            counts[id] += 1;
            at += 1;
        }
        assert_eq!(read(&tape[start..at]).unwrap().on, counts);
    }
    let a = read(&tape).unwrap().on[0] as i64;
    let [local, root, _] = errors(runs, &tape);
    assert_eq!(local, 4 * a - inner as i64);
    assert_eq!(root, 16 * a - product as i64);

    let mut actual = vec![0; n];
    for split in 0..n {
        let mut clock = Divider::new();
        clock.fill(runs, &mut actual[..split]);
        let mut restored = Divider {
            run: clock.run,
            within: clock.within,
            parent: Credit::from_bits(clock.parent.bits()),
            child: Credit::from_bits(clock.child.bits()),
        };
        restored.fill(runs, &mut actual[split..]);
        assert_eq!(actual[split], tape[split]);
        assert_eq!(actual, tape);
    }
    tape
}

#[test]
fn pulse_entitlements_and_resume_at_every_tick() {
    for outer in 0..=4 {
        for inner in 0..=4 {
            let first = Run {
                ticks: 3,
                outer,
                inner,
            };
            let second = Run {
                ticks: 6,
                outer: 4 - outer,
                inner: 4 - inner,
            };
            check(&[first, second]);
        }
    }
    let half = Run::parse("1:2:2").unwrap();
    let runs = [half; 4];
    assert_eq!(check(&runs), [1, 4, 2, 4]);
    let mut reset = [0; 4];
    restart(&runs, &mut reset);
    assert_eq!(reset, [1; 4]);
    let full = [Run::parse("8:4:4").unwrap()];
    let mut simple = [0; 8];
    flat(&full, &mut simple);
    assert_eq!(check(&full), simple);
}

#[test]
fn pulse_retuning_can_hide_a_whole_dark_channel() {
    for phase in [0, 1] {
        let runs: [_; 8] = std::array::from_fn(|t| Run {
            ticks: 1,
            outer: 2,
            inner: 4 * ((t as u64 + phase) % 2),
        });
        let tape = check(&runs);
        let excess = if phase == 0 { -32 } else { 32 };
        assert_eq!(errors(&runs, &tape), [0, excess, excess]);
        let mut simple = [0; 8];
        flat(&runs, &mut simple);
        assert_eq!(read(&simple).unwrap().on, [2, 2, 4]);
        assert_eq!(errors(&runs, &simple)[1], 0);
        if phase == 0 {
            assert_eq!(read(&tape).unwrap().dark, [8, 1, 1]);
            assert_eq!(read(&tape[1..5]).unwrap().on, [0, 2, 2]);
        }
    }
}

#[test]
fn pulse_totals_do_not_determine_window_or_gap() {
    let even = [1, 2, 1, 2];
    let burst = [1, 1, 2, 2];
    let a = read(&even).unwrap();
    let b = read(&burst).unwrap();
    assert_eq!(a.on, b.on);
    assert_eq!(a.dark, [1, 1, 4]);
    assert_eq!(b.dark, [2, 2, 4]);
    assert_ne!(read(&even[..2]).unwrap().on, read(&burst[..2]).unwrap().on);
    for mask in [0, 3, 5, 6, 7, 8] {
        assert!(read(&[mask]).is_err());
    }
}
