// Bit i is the original site i; no change of coordinates between rules.
fn step(row: u32, n: u32) -> u32 {
    let mut next = 0;
    for site in 0..n {
        if row & (1 << site) != 0 {
            let ahead = (site + 1) % n;
            let destination = if row & (1 << ahead) == 0 { ahead } else { site };
            next |= 1 << destination;
        }
    }
    next
}

fn rotate(row: u32, n: u32, right: u32) -> u32 {
    (row << right | row >> (n - right)) & ((1 << n) - 1)
}

#[test]
fn traffic_shift_certificate_is_exact_until_the_next_change() {
    for n in 1..=10 {
        let mask = (1_u32 << n) - 1;
        for initial in 0..=mask {
            let cars = initial.count_ones();
            let vacancies = n - cars;
            let limit = cars.min(vacancies).saturating_sub(1);
            let right = if cars <= vacancies { 1 } else { n - 1 };
            let minority_block = if cars <= vacancies {
                initial
            } else {
                initial ^ mask
            };
            let starts_in_one_block = minority_block == (1 << cars.min(vacancies)) - 1;
            let mut row = initial;
            let mut certified_at = None;
            for t in 0..=limit + n {
                let next = step(row, n);
                assert_eq!(next.count_ones(), cars);
                let right_ok = row == mask || row & rotate(row, n, 1) == 0;
                let empty = row ^ mask;
                let left_ok = empty == mask || empty & rotate(empty, n, 1) == 0;
                assert_eq!(next == rotate(row, n, 1), right_ok);
                assert_eq!(next == rotate(row, n, n - 1), left_ok);
                if cars == vacancies {
                    assert_eq!(right_ok, left_ok);
                }
                let certified = if cars <= vacancies { right_ok } else { left_ok };
                if certified {
                    let (at, start) = *certified_at.get_or_insert((t, row));
                    assert_eq!(row, rotate(start, n, (right * (t - at)) % n));
                } else {
                    assert!(t < limit);
                    assert!(certified_at.is_none());
                }
                if starts_in_one_block && t == limit {
                    assert_eq!(certified_at.map(|(at, _)| at), Some(limit));
                }
                row = next;
            }
        }
    }

    // Disjoint single-car inputs add, but their trajectories do not.
    assert_eq!(step(0b0001, 4) | step(0b0010, 4), 0b0110);
    assert_eq!(step(0b0011, 4), 0b0101);
}

// Look upstream from the trailing car until a gap can absorb the jam.
fn delayed_cars(pulled: u32, n: u32, trailing: u32) -> u32 {
    let mut delayed = 1 << trailing;
    let mut previous = 0;
    for distance in 1..n {
        let car = 1 << ((trailing + n - distance) % n);
        if pulled & car != 0 {
            if distance - previous > 2 {
                return delayed;
            }
            previous = distance;
            delayed |= car;
        }
    }
    unreachable!("the gap after the pulled car grew")
}

fn check_pull(row: u32, n: u32, trailing: u32) -> u32 {
    let pulled = row ^ (1 << ((trailing + 1) % n)) ^ (1 << ((trailing + 2) % n));
    let delayed = delayed_cars(pulled, n, trailing);
    let repair = delayed.count_ones();
    assert!(repair < row.count_ones());
    let mut direct = pulled;
    for _ in 0..repair {
        let next = step(direct, n);
        assert_ne!(next, rotate(direct, n, 1));
        direct = next;
    }
    let handoff = rotate(pulled ^ delayed, n, repair) | rotate(delayed, n, repair - 1);
    assert_eq!(direct, handoff);
    for t in 1..=n {
        direct = step(direct, n);
        assert_eq!(direct, rotate(handoff, n, t % n));
    }
    repair
}

#[test]
fn traffic_shift_resumes_at_the_first_usable_gap() {
    for n in 4..=10 {
        for row in 0..(1 << n) {
            if row & rotate(row, n, 1) != 0 {
                continue;
            }
            for site in 0..n {
                let pair = (1 << site) | (1 << ((site + 2) % n));
                if row & pair == pair {
                    check_pull(row, n, site);
                }
            }
        }
    }
}

#[test]
fn traffic_shift_matches_density_and_local_view_but_not_delay() {
    let a = 0b0_1001_0101_0101_u32;
    let b = 0b0_1010_1001_0101_u32;
    let n = 13;
    let window = 0b1_1000_0001_1111; // Sites -2 through 4.
    assert_eq!(a & window, b & window);
    assert_eq!((a.count_ones(), b.count_ones()), (6, 6));
    for (row, delay) in [(a, 2), (b, 4)] {
        assert_eq!(check_pull(row, n, 0), delay);
        let pulled = row ^ 0b110;
        let contact = 0b110;
        assert_eq!(rotate(pulled, n, 1) & contact, contact);
        assert_eq!(step(pulled, n) & contact, 0b100);
    }
}
