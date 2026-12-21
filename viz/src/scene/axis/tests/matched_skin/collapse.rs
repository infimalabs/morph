//! Equal or different, never an absolute version or a preferred hemisphere.
//! See docs/math/bends.md, “What can two readers recover after going idle?”

use super::{PI, Sweep, close, squared};

const N: usize = 4;
type Pair = (usize, usize);
const PAIRS: [Pair; 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
const ALL: u8 = (1 << PAIRS.len()) - 1;

fn edges(mask: u8) -> impl Iterator<Item = (u8, Pair)> {
    PAIRS.into_iter().enumerate().filter_map(move |(i, pair)| {
        let bit = 1 << i;
        (mask & bit != 0).then_some((bit, pair))
    })
}

// The host attests to the same assignments over the interval, not merely
// matching names at its ends. A new assignment requires a new generation.
#[derive(Clone, Copy, PartialEq)]
struct Binding {
    members: [char; N],
    generation: u64,
}

struct Saved {
    binding: Binding,
    root: [usize; N],
    bits: u8,
}

#[derive(Debug, PartialEq)]
struct Conflict;

struct Relations {
    root: [usize; N],
    flipped: [bool; N],
}

impl Relations {
    fn empty() -> Self {
        Self {
            root: std::array::from_fn(|i| i),
            flipped: [false; N],
        }
    }

    fn different(&self, (a, b): Pair) -> Option<bool> {
        (self.root[a] == self.root[b]).then(|| self.flipped[a] ^ self.flipped[b])
    }

    // Consume the old view: a conflicting cycle must not leave a usable prefix.
    fn gather(mut self, mask: u8, mut read: impl FnMut(Pair) -> bool) -> Result<Self, Conflict> {
        for (_, (a, b)) in edges(mask) {
            let flip = read((a, b)) ^ self.flipped[a] ^ self.flipped[b];
            let old = self.root[b];
            if old == self.root[a] {
                if flip {
                    return Err(Conflict);
                }
                continue;
            }
            for i in 0..N {
                if self.root[i] == old {
                    self.root[i] = self.root[a];
                    self.flipped[i] ^= flip;
                }
            }
        }
        Ok(self)
    }

    fn followers(&self) -> impl Iterator<Item = usize> + '_ {
        (0..N).filter(|&i| self.root[i] != i)
    }

    fn save(&self, binding: Binding) -> Saved {
        let mut bits = 0;
        for (slot, i) in self.followers().enumerate() {
            bits |= u8::from(self.flipped[i]) << slot;
        }
        Saved {
            binding,
            root: self.root,
            bits,
        }
    }

    fn save_menu(&self, binding: Binding, menu: u8) -> Option<Saved> {
        let requested = edges(menu).try_fold(Self::empty(), |view, (bit, pair)| {
            let different = self.different(pair)?;
            Some(view.gather(bit, |_| different).unwrap())
        })?;
        Some(requested.save(binding))
    }

    // Unit-price reads. Breadth first on components, from a to b, or to
    // every component when the next request needs all pair answers.
    fn plan(&self, request: Option<Pair>, allowed: u8) -> Option<u8> {
        let start = self.root[request.map_or(0, |p| p.0)];
        let mut path = [None; N];
        path[start] = Some(0_u8);
        let mut tree = 0;
        let mut queue = [start; N];
        let mut tail = 1;
        for head in 0..N {
            if head == tail {
                break;
            }
            let root = queue[head];
            if request.is_some_and(|(_, b)| self.root[b] == root) {
                return path[root];
            }
            for (bit, (a, b)) in edges(allowed) {
                let (i, j) = (self.root[a], self.root[b]);
                let next = if root == i {
                    j
                } else if root == j {
                    i
                } else {
                    continue;
                };
                if path[next].is_none() {
                    path[next] = Some(path[root].unwrap() | bit);
                    tree |= bit;
                    queue[tail] = next;
                    tail += 1;
                }
            }
        }
        (request.is_none() && self.root.iter().all(|&r| path[r].is_some())).then_some(tree)
    }

    fn ask(
        self,
        pair: Pair,
        allowed: u8,
        budget: u32,
        read: impl FnMut(Pair) -> bool,
    ) -> Result<Option<bool>, Conflict> {
        match self.plan(Some(pair), allowed) {
            Some(mask) if mask.count_ones() <= budget => {
                Ok(self.gather(mask, read)?.different(pair))
            }
            _ => Ok(None),
        }
    }
}

impl Saved {
    fn restore(&self, current: Option<Binding>) -> Relations {
        if current != Some(self.binding) {
            return Relations::empty();
        }
        let mut flipped = [false; N];
        let mut bits = self.bits;
        for (i, side) in flipped.iter_mut().enumerate() {
            if self.root[i] != i {
                *side = bits & 1 != 0;
                bits >>= 1;
            }
        }
        Relations {
            root: self.root,
            flipped,
        }
    }
}

const PINS: Binding = Binding {
    members: ['a', 'b', 'c', 'd'],
    generation: 1,
};

// Independent oracle: list every binary assignment, not paths or components.
fn differences(world: u8) -> u8 {
    edges(ALL).fold(0, |mask, (bit, (a, b))| {
        mask | ((((world >> a) ^ (world >> b)) & 1) * bit)
    })
}

#[test]
fn all_comparison_graphs_recover_exactly_the_forced_answers() {
    for known in 0..=ALL {
        let mut encodings = 0_u16;
        let mut payload = 0;
        for report in (0..=ALL).filter(|x| x & !known == 0) {
            let read = |pair| {
                let index = PAIRS.iter().position(|&p| p == pair).unwrap();
                report & (1 << index) != 0
            };
            let view = Relations::empty().gather(known, read);
            let mut worlds = (0..1 << N).map(differences).filter(|d| d & known == report);
            let Some(first) = worlds.next() else {
                assert_eq!(view.err(), Some(Conflict));
                continue;
            };
            let saved = view.unwrap().save(PINS);
            let resumed = saved.restore(Some(PINS));
            payload = resumed.followers().count();
            assert!(saved.bits < 1 << payload);
            assert_eq!(encodings & (1 << saved.bits), 0);
            encodings |= 1 << saved.bits;
            assert_eq!(1 + worlds.clone().count(), 1 << (N - payload));
            for (bit, pair) in edges(ALL) {
                let forced = worlds.clone().all(|other| (first ^ other) & bit == 0);
                assert_eq!(resumed.different(pair), forced.then_some(first & bit != 0));
            }
        }
        assert_eq!(encodings.count_ones(), 1 << payload);
    }
}

#[test]
fn a_strict_comparison_menu_leaves_two_isolates() {
    let chain = 0b001001; // A–B and B–C
    let ac = 0b000010;
    let ad = 0b000100;
    let reports = |world| differences(world) & chain;
    assert_eq!(reports(0), reports(1 << 3));
    assert_ne!(differences(0) & ad, differences(1 << 3) & ad);

    let mut saved_values = 0_u8;
    for world in 0..1 << N {
        let report = reports(world);
        let read = |pair| edges(chain).any(|(bit, observed)| observed == pair && report & bit != 0);
        let observed = Relations::empty().gather(chain, read).unwrap();
        let saved = observed.save_menu(PINS, ac).unwrap();
        let resumed = saved.restore(Some(PINS));
        assert_eq!(resumed.followers().count(), 1);
        assert_eq!(
            resumed.different((0, 2)),
            Some(differences(world) & ac != 0)
        );
        for (_, unasked) in edges(ALL ^ ac) {
            assert_eq!(resumed.different(unasked), None);
        }
        assert!(observed.save_menu(PINS, ac | ad).is_none());
        saved_values |= 1 << saved.bits;
    }
    assert_eq!(saved_values, 0b11);
}

const DEPTH: u32 = 3;
const LEAVES: u8 = 1 << DEPTH;
const NODE_COUNT: u8 = LEAVES - 1;

fn reply(menu_bits: u8, node: u8) -> bool {
    menu_bits & (1 << node) != 0
}

fn compare_reference(world: u8, node: u8) -> bool {
    reply(world, node) != reply(world, NODE_COUNT)
}

fn save_all(world: u8) -> u8 {
    (0..NODE_COUNT).fold(0, |bits, node| {
        bits | (u8::from(compare_reference(world, node)) << node)
    })
}

fn save_path(world: u8) -> u8 {
    let mut node = 0;
    let mut bits = 0;
    for _ in 0..DEPTH {
        let answer = u8::from(compare_reference(world, node));
        bits = (bits << 1) | answer;
        node = 2 * node + 1 + answer;
    }
    bits
}

#[test]
fn a_fixed_tree_needs_only_reachable_required_outputs() {
    // Independent oracle: test every route against each full assignment,
    // without walking the tree or using the saved path.
    let routes = [[0, 1, 3], [0, 1, 4], [0, 2, 5], [0, 2, 6]];
    let mut paths = 0_u8;
    let mut left_paths = 0_u8;
    let mut final_answers = 0_u8;
    let mut menus = std::collections::BTreeSet::new();
    for world in u8::MIN..=u8::MAX {
        let labels: [bool; u8::BITS as usize] = std::array::from_fn(|i| world & (1 << i) != 0);
        let compare = |node: usize| labels[node] != labels[usize::from(NODE_COUNT)];
        let saved = save_all(world);
        for node in 0..NODE_COUNT {
            assert_eq!(reply(saved, node), compare(usize::from(node)));
        }
        menus.insert(saved);

        let agrees = |leaf| {
            let nodes = routes[usize::from(leaf / 2)];
            let required = [4, 2, 1].map(|mask| leaf & mask != 0);
            nodes.map(compare) == required
        };
        let mut reachable = (0..LEAVES).filter(|&leaf| agrees(leaf));
        let expected = reachable.next().unwrap();
        assert_eq!(reachable.next(), None);
        let resumed = save_path(world);
        assert_eq!(resumed, expected);
        paths |= 1 << resumed;
        if !compare(0) {
            left_paths |= 1 << resumed;
        }
        // Only the last reply decides whether to act or refuse.
        let final_answer = resumed & 1;
        assert_eq!(final_answer, expected & 1);
        final_answers |= 1 << final_answer;
    }
    assert_eq!(menus.len(), 128);
    assert_eq!(paths.count_ones(), 8);
    assert_eq!(left_paths.count_ones(), 4);
    assert_eq!(final_answers.count_ones(), 2);
    assert_eq!(save_path(0), save_path(1 << 2));
    assert_ne!(reply(save_all(0), 2), reply(save_all(1 << 2), 2));
}

#[test]
fn a_named_pair_can_need_fewer_reads_than_all_pairs() {
    // A flip invisible to all purchased comparisons defeats a proposed plan.
    let unresolved = |mask| {
        (0..1 << N)
            .map(differences)
            .filter(|d| d & mask == 0)
            .fold(0, |union, d| union | d)
    };
    let gaps: [_; 1 << PAIRS.len()] = std::array::from_fn(|mask| unresolved(mask as u8));
    for known in 0..=ALL {
        let view = Relations::empty().gather(known, |_| false).unwrap();
        for allowed in (0..=ALL).filter(|m| m & known == 0) {
            for (wanted, query) in edges(ALL).map(|(b, p)| (b, Some(p))).chain([(ALL, None)]) {
                let settles = |m: u8| m & !allowed == 0 && gaps[(known | m) as usize] & wanted == 0;
                let cheapest = (0..=ALL).filter(|&m| settles(m)).map(u8::count_ones).min();
                let plan = view.plan(query, allowed);
                assert!(plan.is_none_or(settles));
                assert_eq!(plan.map(u8::count_ones), cheapest);
            }
        }
    }
}

#[test]
fn idle_readers_need_continuity_not_just_the_same_names() {
    let pins = ["first", "second", "first", "second"];
    let compare = |(a, b): Pair| pins[a] != pins[b];
    let chain = (1 << 0) | (1 << 3); // ab, bc
    let prior = Relations::empty().gather(chain, compare).unwrap();
    assert_eq!(prior.different((0, 1)), Some(true));
    let saved = prior.save(PINS);
    let next = (0, 2);
    let carried = saved.restore(Some(PINS));
    assert_eq!(carried.different((0, 3)), None);
    let answer = carried.ask(next, 0, 0, |_| panic!("unexpected read"));
    assert_eq!(answer, Ok(Some(compare(next))));

    let mut changed = pins;
    changed[2] = "second";
    let requests = |versions: [&'static str; N], active: u8| {
        std::array::from_fn::<_, N, _>(|i| (active & (1 << i) != 0).then_some(versions[i]))
    };
    assert_eq!(requests(pins, 0), requests(changed, 0));
    let active = requests(changed, (1 << next.0) | (1 << next.1));
    assert_ne!(active[next.0], active[next.1]);
    assert_eq!(answer, Ok(Some(false))); // unsafe if reused blindly
    let mut reordered = PINS;
    reordered.members.swap(0, 1);
    let renewed = Binding {
        generation: 2,
        ..PINS
    };
    for evidence in [None, Some(reordered), Some(renewed)] {
        for (edges, budget) in [(0, 2), (chain, 1)] {
            let fresh = saved.restore(evidence);
            assert_eq!(
                fresh.ask(next, edges, budget, |_| panic!("no budget")),
                Ok(None)
            );
        }
        for (allowed, cost) in [(chain, 2), (ALL, 1)] {
            let mut reads = 0;
            let current = saved.restore(evidence).ask(next, allowed, cost, |(a, b)| {
                reads += 1;
                changed[a] != changed[b]
            });
            assert_eq!(current, Ok(Some(true)));
            assert_eq!(reads, cost);
        }
    }
}

// The observer receives two predictions, not coordinates or a normal.
// Entry zero means equal sides; entry one means opposite sides.
fn ranges(projected2: f64, h: f64, k: f64) -> [f64; 2] {
    [h - k, h + k].map(|z| projected2 + z * z)
}

fn predict(sweep: &Sweep, turns: f64, ranks: [f64; 2]) -> [f64; 2] {
    let [h, k] = ranks.map(|q| sweep.radius * sweep.width() * q);
    let [a, b] = [h, k].map(|z| (sweep.radius.powi(2) - z * z).sqrt());
    ranges(
        (a - b).powi(2) + 4. * a * b * (PI * turns).sin().powi(2),
        h,
        k,
    )
}

fn infer(predicted: [f64; 2], reading: f64, error: f64) -> Result<Option<bool>, Conflict> {
    match predicted.map(|d| (d - reading).abs() <= error) {
        [true, true] => Ok(None),
        [false, false] => Err(Conflict),
        [_, different] => Ok(Some(different)),
    }
}

#[test]
fn touching_error_intervals_do_not_identify_a_side() {
    // Dyadic lengths keep the boundary exact, separately from placement roundoff.
    let (h, k) = (0.5, 0.25);
    let pair = ranges(0.25, h, k);
    let middle = pair[0].midpoint(pair[1]);
    let limit = 2. * h * k;
    assert_eq!(infer(pair, middle, limit), Ok(None));
    assert_eq!(infer(pair, middle, limit.next_down()), Err(Conflict));
    for (i, value) in pair.into_iter().enumerate() {
        let shifted = value.midpoint(middle);
        assert_eq!(infer(pair, shifted, limit / 2.), Ok(Some(i == 1)));
    }
}

#[test]
fn only_relative_hemispheres_survive_as_range_evidence() {
    for t in [0., 0.125, 0.5, 1.] {
        let opening = Sweep::new(t, false);
        let closing = Sweep::new(1. - t, true);
        for turns in [0., 0.125, 0.5] {
            for ranks in [[0., 0.5], [0.25, 0.75], [0.5, 0.5]] {
                let predicted = predict(&opening, turns, ranks);
                let [h, k] = ranks.map(|q| q * opening.radius * opening.width());
                close(predicted[1] - predicted[0], 4. * h * k, 1e-14);
                for (i, side) in [1., -1.].into_iter().enumerate() {
                    for reflection in [1., -1.] {
                        let u = 0.125;
                        let v = (1. + reflection * ranks[0]) / 2.;
                        let w = (1. + reflection * side * ranks[1]) / 2.;
                        for sweep in [&opening, &closing] {
                            let d = squared(sweep.uniform(u, v), sweep.uniform(u + turns, w));
                            close(d, predicted[i], 1e-12);
                            let answer = (h * k != 0.).then_some(i == 1);
                            assert_eq!(infer(predicted, d, 1e-12), Ok(answer));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_saved_comparison_can_decide_spacing_before_a_new_one() {
    let before = Sweep::new(0.5, true);
    let closed = Sweep::new(1., true);
    let early = Sweep::new(1. / 16., false);
    let later = Sweep::new(0.25, false);
    let error = 0.002;
    let minimum2 = 0.001;
    let predictions = |s: &Sweep| predict(s, 0., [0.5; 2]);
    let pair = predictions(&early);
    let shared = pair[0].midpoint(pair[1]);
    assert_eq!(infer(pair, shared, error), Ok(None));
    assert_eq!(closed.uniform(0., 0.25), closed.uniform(0., 0.75));
    for v in [0.25, 0.75] {
        let observe = |s: &Sweep| squared(s.uniform(0., 0.25), s.uniform(0., v));
        let prior = infer(predictions(&before), observe(&before), error).unwrap();
        let record = Relations::empty()
            .gather(1, |_| prior.unwrap())
            .unwrap()
            .save(PINS);
        assert_eq!(
            infer(predictions(&closed), observe(&closed), error),
            Ok(None)
        );
        assert!((shared - observe(&early)).abs() <= error);
        let side = record.restore(Some(PINS)).different((0, 1)).unwrap();
        assert_eq!(
            pair[usize::from(side)] >= minimum2,
            observe(&early) >= minimum2
        );
        assert_eq!(observe(&early) >= minimum2, v == 0.75);
        assert_eq!(
            infer(predictions(&later), observe(&later), error),
            Ok(Some(side))
        );
    }
}
