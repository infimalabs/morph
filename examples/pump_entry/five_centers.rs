//! All five centers report the same tick on different inputs, at one instant.
//! A tick is identified by its full action; reports need not be permutations.

const INF: u8 = 4;
const LABELS: [u8; 5] = [0, 1, 2, 3, INF];
type Tick = [u8; 5];

// Bits are coefficients of 1 and w, with w² = w+1.
fn mul(a: u8, b: u8) -> u8 {
    let product = (a * (b & 1)) ^ ((a * (b >> 1)) << 1);
    if product & 4 == 0 {
        product
    } else {
        product ^ 7
    }
}

fn projectivities() -> Vec<Tick> {
    let mut group = Vec::with_capacity(60);
    for word in 1..256_u16 {
        let [a, b, c, d] = std::array::from_fn(|i| ((word >> (2 * i)) & 3) as u8);
        // Choose one representative per scalar class.
        if [a, b, c, d].into_iter().find(|&v| v != 0) != Some(1) || mul(a, d) == mul(b, c) {
            continue;
        }
        group.push(LABELS.map(|z| {
            let (u, v) = if z == INF {
                (a, c)
            } else {
                (mul(a, z) ^ b, mul(c, z) ^ d)
            };
            if v == 0 { INF } else { mul(u, mul(v, v)) } // v⁻¹ = v²
        }));
    }
    group
}

fn odd(tick: Tick) -> bool {
    let mut odd = false;
    for (i, &left) in tick.iter().enumerate() {
        for &right in &tick[i + 1..] {
            odd ^= left > right;
        }
    }
    odd
}

// Return each admissible tick and, for a substitution, its label and repair.
// A prefix models observers reporting only the first four labeled inputs.
fn decode<'a>(
    group: &'a [Tick],
    reports: &'a [u8],
) -> impl Iterator<Item = (Tick, Option<(usize, u8)>)> + 'a {
    group.iter().filter_map(move |&tick| {
        let mut changes = reports
            .iter()
            .zip(tick)
            .enumerate()
            .filter_map(|(i, (&seen, right))| (seen != right).then_some((i, right)));
        let first = changes.next();
        changes.next().is_none().then_some((tick, first))
    })
}

// [z,w] in the representatives (z,1) and (1,0); subtraction is XOR.
fn bracket(z: u8, w: u8) -> u8 {
    if z == INF || w == INF {
        u8::from(z != w)
    } else {
        z ^ w
    }
}

fn ratio([a, b, c, d]: [u8; 4]) -> u8 {
    let denominator = mul(bracket(a, d), bracket(b, c));
    mul(
        mul(bracket(a, c), bracket(b, d)),
        mul(denominator, denominator),
    )
}

// Test the input quartet (∞,0,1,w), whose ratio is w. A semilinear
// permutation conjugates w to w² precisely when it uses Frobenius.
fn conjugates(tick: Tick) -> bool {
    ratio([tick[4], tick[0], tick[1], tick[2]]) != 2
}

type Repair = (Tick, Option<(usize, u8)>);

// At most one substitution. Return the possible repair in each orientation.
fn checksum(reports: Tick) -> [Option<Repair>; 2] {
    let mut repairs = [None; 2];
    let Some(missing) = LABELS.into_iter().find(|v| !reports.contains(v)) else {
        repairs[conjugates(reports) as usize] = Some((reports, None));
        return repairs;
    };
    for (i, &v) in reports.iter().enumerate() {
        if let Some(j) = reports[..i].iter().position(|&other| other == v) {
            let mut trial = reports;
            trial[i] = missing;
            let orientation = conjugates(trial);
            repairs[orientation as usize] = Some((trial, Some((i, missing))));
            trial.swap(i, j);
            repairs[!orientation as usize] = Some((trial, Some((j, missing))));
            break;
        }
    }
    repairs
}

#[test]
fn five_centers_recover_one_substitution_only_in_the_known_coset() {
    let even = projectivities();
    let square = LABELS.map(|z| if z == INF { INF } else { mul(z, z) });
    let mut both = even.clone();
    both.extend(even.iter().map(|tick| square.map(|z| tick[z as usize])));
    for &tick in &both {
        let mut sorted = tick;
        sorted.sort_unstable();
        assert_eq!(sorted, LABELS);
    }
    assert!(even.iter().all(|&tick| !odd(tick)));
    both.sort_unstable();
    both.dedup();
    assert_eq!((even.len(), both.len()), (60, 120));

    // Every clean permutation has a unique explanation even in the larger group.
    for &tick in &both {
        let orientation = odd(tick);
        let mut expected = [None; 2];
        expected[orientation as usize] = Some((tick, None));
        assert_eq!(checksum(tick), expected);
        assert!(decode(&both, &tick).eq([(tick, None)]));
        for (bad, right) in tick.into_iter().enumerate() {
            for wrong in LABELS.into_iter().filter(|&v| v != right) {
                let mut reports = tick;
                reports[bad] = wrong;
                let original = (tick, Some((bad, right)));
                if !orientation {
                    assert!(decode(&even, &reports).eq([original]));
                }

                // Repairing the OTHER copy of the duplicate instead swaps two outputs.
                let other = tick.iter().position(|&v| v == wrong).unwrap();
                let mut rival = tick;
                rival.swap(bad, other);
                assert_ne!(odd(rival), orientation);
                let alternative = (rival, Some((other, right)));
                let repairs = checksum(reports);
                assert_eq!(repairs[orientation as usize], Some(original));
                assert_eq!(repairs[!orientation as usize], Some(alternative));
                let mut expected = [original, alternative];
                expected.sort_unstable();
                assert!(decode(&both, &reports).eq(expected));
            }
        }
    }
}

#[test]
fn distinct_quartets_have_two_conjugate_ratios_and_no_harmonic_value() {
    let mut counts = [0; 4];
    for a in LABELS {
        for b in LABELS.into_iter().filter(|&x| x != a) {
            for c in LABELS.into_iter().filter(|x| ![a, b].contains(x)) {
                for d in LABELS.into_iter().filter(|x| ![a, b, c].contains(x)) {
                    counts[ratio([a, b, c, d]) as usize] += 1;
                }
            }
        }
    }
    assert_eq!(counts, [0, 0, 60, 60]);
}

#[test]
fn four_labels_cannot_always_locate_the_bad_report() {
    let group = projectivities();
    // Without the fifth label, z and w z/(z+w²) disagree only at w and w².
    let receipts = [0, 1, 2, INF];
    let fits = || decode(&group, &receipts);
    assert!(fits().any(|fit| fit == (LABELS, Some((3, 3)))));
    assert!(fits().any(|fit| fit == ([0, 1, 3, INF, 2], Some((2, 3)))));
}
