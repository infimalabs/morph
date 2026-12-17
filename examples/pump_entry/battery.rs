use super::mirror::{drive, swapped};
use morph::paid_read::price_read;

const MISTAKE: u64 = 4;

fn higher([forward, reciprocal]: [f64; 2]) -> usize {
    usize::from(reciprocal > forward)
}

#[derive(Clone, Copy)]
enum Record {
    Ports([f64; 2]),
    Product(f64),
}

impl Record {
    fn read(self, q: f64) -> i64 {
        let product = match self {
            Self::Ports(ports) => {
                let [x, z] = drive(ports, q).map(Option::unwrap);
                x * z
            }
            Self::Product(p) => p, // No ports left to drive; only a repeat is available.
        };
        (1000.0 * product).round() as i64
    }
}

struct Plan {
    buy: bool,
    twice_midpoint: i64,
    actions: [usize; 2],
}

// Public calibration: each position names the port that needs the slot.
// Integer error is added *after* rounding, with no distribution assumed.
fn price(centers: [i64; 2], error: u32, fee: u64) -> Plan {
    let twice_midpoint = centers[0] + centers[1];
    let separated = centers[0].abs_diff(centers[1]) > 2 * u64::from(error);
    let mut losses = [[0; 2]; 2];
    for (correct, center) in centers.into_iter().enumerate() {
        // With overlapping intervals the adversary can give the same reply in both worlds.
        let reply = usize::from(separated && 2 * center > twice_midpoint);
        losses[reply][1 - correct] += MISTAKE;
    }
    Plan {
        buy: price_read(&losses, 2, fee).unwrap().buy,
        twice_midpoint,
        actions: losses.map(|[forward, reciprocal]| usize::from(reciprocal < forward)),
    }
}

impl Plan {
    fn route(&self, read: impl FnOnce() -> i64) -> usize {
        if self.buy {
            self.actions[usize::from(2 * read() > self.twice_midpoint)]
        } else {
            0 // Equal priors and losses: route to the forward port on a tie.
        }
    }
}

fn calibrate(q: f64, keep_ports: bool) -> [i64; 2] {
    let mut centers = [0; 2];
    for ports in swapped() {
        centers[higher(ports)] = retain(ports, keep_ports).read(q);
    }
    centers
}

fn retain([x, z]: [f64; 2], keep_ports: bool) -> Record {
    if keep_ports {
        Record::Ports([x, z])
    } else {
        Record::Product(x * z)
    }
}

// Count issued reads and scored errors across the two live trials. Calibration
// above prices possible replies; it never supplies a trial's actual answer.
fn replay(q: f64, keep_ports: bool, error: u32, fee: u64) -> (u64, u64) {
    let centers = calibrate(q, keep_ports);
    let plan = price(centers, error, fee);
    let mut reads = 0;
    let mut mistakes = 0;
    for ports in swapped() {
        let correct = higher(ports);
        let record = retain(ports, keep_ports);
        let action = plan.route(|| {
            reads += 1;
            record.read(q)
        });
        mistakes += u64::from(action != correct);
    }
    (reads, mistakes)
}

pub(super) fn print() {
    let pairs = swapped();
    assert_eq!(pairs, [[1.5, 0.8], [0.8, 1.5]]);
    let centers = calibrate(1.0, true);
    assert_eq!(centers, [1020, 2256]);
    println!("Route one slot to the port that was higher. Both products were 6/5.");
    println!("Equal odds, wrong port costs 4. Without a read: one error in two, mean bill 2.");
    println!("Carry both ports, tick at +1: meter reads 1020 or 2256 (thousandths).");
    println!("Buy only for fee < 2 and error < 618 counts; at 618 both can report 1638.");
    println!("record / probe      error  fee  reads/2  errors/2  mean bill");
    for (label, q, keep, error, fee, expected) in [
        ("ports / +1", 1.0, true, 617, 1, (2, 0)),
        ("ports / +1", 1.0, true, 617, 2, (0, 1)),
        ("ports / +1", 1.0, true, 617, 3, (0, 1)),
        ("ports / +1", 1.0, true, 618, 1, (0, 1)),
        ("ports / neutral", 0.0, true, 0, 1, (0, 1)),
        ("product / repeat", 1.0, false, 0, 1, (0, 1)),
    ] {
        let (reads, errors) = replay(q, keep, error, fee);
        assert_eq!((reads, errors), expected);
        let bill = (reads * fee + errors * MISTAKE) / 2;
        println!("{label:19} {error:5}  {fee:3}  {reads:7}  {errors:8}  {bill:9}");
    }
    let saved_bits = pairs.map(higher);
    assert_eq!(saved_bits, [0, 1]);
    println!("Save the higher-port bit at collection: route both correctly, no later read.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_count_changes_whether_routing_is_guaranteed() {
        let centers = calibrate(1.0, true);
        // Exact round-to-nearest of each rational product from the encounter.
        let thousandths = |n, d| (2000_i64 * n + d) / (2 * d);
        assert_eq!(centers, [thousandths(10323, 10120), thousandths(88, 39)]);
        let p = price(centers, 617, 1);
        for (correct, center) in centers.into_iter().enumerate() {
            for shift in -617..=617 {
                assert_eq!(p.route(|| center + shift), correct);
            }
        }
        assert_eq!(centers[0] + 618, centers[1] - 618);
        for e in [618, 619] {
            assert_eq!(price(centers, e, 0).route(|| panic!("unhelpful read")), 0);
        }
    }

    #[test]
    fn replay_matches_literal_stop_actions_and_reply_policies() {
        // For overlap the allowed common reply is the adverse case.
        for (q, keep, error, replies) in [
            (1.0, true, 617, [0, 1]),
            (1.0, true, 618, [0, 0]),
            (0.0, true, 0, [0, 0]),
            (1.0, false, 0, [0, 0]),
        ] {
            let mistakes = |actions: [usize; 2]| {
                u64::from(actions[replies[0]] != 0) + u64::from(actions[replies[1]] != 1)
            };
            let stop = mistakes([0, 0]).min(mistakes([1, 1]));
            let informed = [[0, 0], [0, 1], [1, 0], [1, 1]]
                .into_iter()
                .map(mistakes)
                .min()
                .unwrap();
            for fee in 0..=3 {
                let expected = if informed * MISTAKE + 2 * fee < stop * MISTAKE {
                    (2, informed)
                } else {
                    (0, stop)
                };
                assert_eq!(replay(q, keep, error, fee), expected);
            }
        }
    }
}
