//! Shadow file quotas on a change script: the room each rule grants before a
//! revision, and the net growth it then fails to cover. Nothing changes a limit.
#[path = "file_headroom/history.rs"]
mod history;
#[path = "file_headroom/measured.rs"]
mod measured;
#[path = "file_headroom/repository.rs"]
mod repository;
use history::{File, Tree};
use std::{array, collections::BTreeMap};
const STICKY: usize = 6;
const POOL: usize = 7;
const RULES: usize = 8;
const NAMES: [&str; RULES] = [
    "equal", "size", "growth", "support", "permuted", "nested", "sticky", "pool",
];
const DIRS: [&str; 4] = ["src", "examples", "tests", "reserve"];
/// An exact rename, a size-preserving split, lasting and temporary growth in
/// `tests`, and a new path that only the reserve can serve.
const SCRIPT: &str = "@seed
:000000 100644 0 a0 A\tsrc/a.rs
:000000 100644 0 b0 A\tsrc/x/b.rs
:000000 100644 0 c0 A\tsrc/x/c.rs
:000000 100644 0 t0 A\ttests/a.rs
@rename
:100644 100644 a0 a0 R100\tsrc/a.rs\tsrc/core.rs
@split
:100644 100644 a0 a1 M\tsrc/core.rs
:000000 100644 0 p1 A\tsrc/part.rs
@grow
:100644 100644 t0 t1 M\ttests/a.rs
@birth
:000000 100644 0 n1 A\tsrc/new.rs
@trim
:100644 100644 t1 t2 M\ttests/a.rs";
const SIZES: [(&str, i64); 9] = [
    ("a0", 12000),
    ("a1", 4500),
    ("p1", 7500),
    ("b0", 4000),
    ("c0", 4000),
    ("t0", 20000),
    ("t1", 21000),
    ("t2", 20500),
    ("n1", 600),
];
fn group(f: &File) -> usize {
    DIRS.iter()
        .position(|d| Some(*d) == f.path.split('/').next())
        .unwrap()
}
fn size(t: &Tree, id: usize) -> i64 {
    t.get(&id).map_or(0, |f| f.bytes)
}
fn mass(t: &Tree) -> i64 {
    t.values().map(|f| f.bytes).sum()
}
// Cumulative integer ends spend every byte, including when the budget is smaller than the pool.
fn share(weights: &[i64], budget: i64) -> Vec<i64> {
    let total: i64 = weights.iter().sum();
    let mut sum = 0;
    let mut last = 0;
    weights
        .iter()
        .map(|&w| {
            sum += w;
            let end = (i128::from(budget) * i128::from(sum) / i128::from(total)) as i64;
            let n = end - last;
            last = end;
            n
        })
        .collect()
}
struct Leaf<'a> {
    id: usize,
    path: &'a str,
    sizes: [i64; 3],
}
fn nested(leaves: &[Leaf<'_>], depth: usize, cap: i64, out: &mut BTreeMap<usize, i64>) {
    if leaves.len() == 1 {
        out.insert(leaves[0].id, cap);
        return;
    }
    let groups: Vec<_> = leaves
        .chunk_by(|a, b| a.path.split('/').nth(depth) == b.path.split('/').nth(depth))
        .collect();
    let weights: Vec<_> = groups
        .iter()
        .map(|g| {
            1 + (0..3)
                .map(|i| g.iter().map(|l| l.sizes[i]).sum::<i64>())
                .min()
                .unwrap()
        })
        .collect();
    for (g, q) in groups.into_iter().zip(share(&weights, cap)) {
        nested(g, depth + 1, q, out);
    }
}
#[derive(Default, Debug, PartialEq)]
struct Grants {
    extra: BTreeMap<usize, i64>,
    reserve: i64,
    pool: i64,
}
fn headroom(now: &Tree) -> i64 {
    (mass(now) / 20).max(1024)
}

type Round = [Grants; RULES];

fn grants(now: &Tree, four: &Tree, sixteen: &Tree, cap: i64, previous: Option<&Round>) -> Round {
    let mut leaves: Vec<_> = now
        .iter()
        .map(|(&id, f)| Leaf {
            id,
            path: &f.path,
            sizes: [f.bytes, size(four, id), size(sixteen, id)],
        })
        .collect();
    // Compare components rather than whole path bytes: each directory must form a contiguous group.
    leaves.sort_unstable_by(|a, b| a.path.split('/').cmp(b.path.split('/')));
    let reserve = if now.is_empty() { cap } else { cap / 8 };
    array::from_fn(|rule| {
        let mut q = Grants {
            reserve,
            ..Grants::default()
        };
        let available = cap - reserve;
        match rule {
            POOL => q.pool = available,
            _ if leaves.is_empty() => (),
            STICKY => {
                let old = previous.map(|round| &round[rule]);
                sticky(&leaves, available, old, &mut q.extra);
            }
            5 => nested(&leaves, 0, available, &mut q.extra),
            _ => weighted(&leaves, available, rule, &mut q.extra),
        }
        q
    })
}

// Never decrease a surviving grant when there is room to keep it.
// When a cut is necessary no grant increases, minimizing absolute movement.
fn sticky(leaves: &[Leaf<'_>], cap: i64, old: Option<&Grants>, out: &mut BTreeMap<usize, i64>) {
    let mut kept: Vec<_> = leaves
        .iter()
        .map(|l| old.and_then(|q| q.extra.get(&l.id)).copied().unwrap_or(0))
        .collect();
    let sum: i64 = kept.iter().sum();
    if sum > cap {
        kept = share(&kept, cap);
    } else if sum < cap {
        let n = leaves.len() as i64;
        for (i, amount) in kept.iter_mut().enumerate() {
            let i = i as i64;
            *amount += (cap - sum) * (i + 1) / n - (cap - sum) * i / n;
        }
    }
    out.extend(leaves.iter().map(|l| l.id).zip(kept));
}

fn weighted(leaves: &[Leaf<'_>], available: i64, rule: usize, out: &mut BTreeMap<usize, i64>) {
    let mut weights: Vec<_> = leaves
        .iter()
        .map(|l| {
            1 + match rule {
                0 => 0,
                1 => l.sizes[0],
                2 => (l.sizes[0] - l.sizes[1]).max(0),
                3 | 4 => *l.sizes.iter().min().unwrap(),
                _ => unreachable!(),
            }
        })
        .collect();
    if rule == 4 {
        let mut bands = BTreeMap::<_, Vec<usize>>::new();
        for (i, l) in leaves.iter().enumerate() {
            bands
                .entry((
                    l.path.rsplit_once('/').unwrap().0,
                    l.sizes[0].checked_ilog2(),
                ))
                .or_default()
                .push(i);
        }
        for band in bands.values() {
            let first = weights[band[0]];
            for pair in band.windows(2) {
                weights[pair[0]] = weights[pair[1]]
            }
            weights[*band.last().unwrap()] = first;
        }
    }
    out.extend(leaves.iter().map(|l| l.id).zip(share(&weights, available)));
}
// Horizon stock is not line identity.
struct Need {
    id: usize,
    dir: usize,
    new: bool,
    bytes: i64,
    lasting: i64,
}
fn needs(parent: &Tree, child: &Tree, end: &Tree) -> Vec<Need> {
    let mut rows = Vec::new();
    for (&id, f) in child {
        let prior = size(parent, id);
        if f.bytes > prior {
            rows.push(Need {
                id,
                dir: group(f),
                new: !parent.contains_key(&id),
                bytes: f.bytes - prior,
                lasting: (size(end, id) - prior).clamp(0, f.bytes - prior),
            });
        }
    }
    rows
}

fn deduct_shrink(rows: &mut Vec<Need>, net: i64) {
    if net == 0 {
        rows.clear();
        return;
    }
    let increases: Vec<_> = rows.iter().map(|n| n.bytes).collect();
    for (n, b) in rows.iter_mut().zip(share(&increases, net)) {
        n.bytes = b;
        n.lasting = n.lasting.min(b);
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Bill {
    demand: i64,
    lasting: i64,
    durable_short: i64,
    temp_short: i64,
    unused: i64,
    moves: i64,
    requests: i64,
}
impl Bill {
    fn add(&mut self, b: Self) {
        self.demand += b.demand;
        self.lasting += b.lasting;
        self.durable_short += b.durable_short;
        self.temp_short += b.temp_short;
        self.unused += b.unused;
        self.moves += b.moves;
        self.requests += b.requests;
    }
    fn priced(self) -> i64 {
        64 * self.durable_short + 16 * self.temp_short + self.moves
    }
}
fn service(demand: &[Need], birth: bool, cap: i64) -> impl Iterator<Item = i64> {
    let weights: Vec<_> = demand
        .iter()
        .filter(|n| n.new == birth && n.bytes > 0)
        .map(|n| n.bytes)
        .collect();
    share(&weights, cap.min(weights.iter().sum())).into_iter()
}

fn bill(now: &Tree, old: &Tree, q: &Grants, prev: &Grants, demand: &[Need]) -> [Bill; 4] {
    let mut out = [Bill::default(); 4];
    out[3].unused = q.reserve + q.pool;
    out[3].moves = (q.reserve - prev.reserve).abs() + (q.pool - prev.pool).abs();
    for (&id, &v) in &q.extra {
        let s = &mut out[group(&now[&id])];
        s.unused += v;
        s.moves += (v - prev.extra.get(&id).copied().unwrap_or(0)).abs();
    }
    for (&id, &v) in &prev.extra {
        if !q.extra.contains_key(&id) {
            out[group(&old[&id])].moves += v;
        }
    }
    let mut reserve = service(demand, true, q.reserve);
    let mut pool = (q.pool > 0).then(|| service(demand, false, q.pool));
    for n in demand.iter().filter(|n| n.bytes > 0) {
        let (bucket, served) = if n.new {
            out[3].requests += 1;
            (3, reserve.next().unwrap())
        } else if let Some(shared) = &mut pool {
            out[3].requests += 1;
            (3, shared.next().unwrap())
        } else {
            (n.dir, n.bytes.min(q.extra[&n.id]))
        };
        out[bucket].unused -= served;
        let b = &mut out[n.dir];
        b.demand += n.bytes;
        b.lasting += n.lasting;
        let missing = n.bytes - served;
        let durable = (n.lasting - served).max(0);
        b.durable_short += durable;
        b.temp_short += missing - durable;
    }
    out
}
fn fixture() -> Vec<history::Frame> {
    let sizes = SIZES.iter().map(|&(oid, b)| (oid.to_owned(), b)).collect();
    history::decode(SCRIPT, &sizes)
}

fn totals(now: &Tree, old: &Tree, round: &Round, prior: &Round, demand: &[Need]) -> [Bill; RULES] {
    array::from_fn(|r| {
        let mut total = Bill::default();
        for b in bill(now, old, &round[r], &prior[r], demand) {
            total.add(b);
        }
        total
    })
}

fn replay(h: &[history::Frame]) -> impl Iterator<Item = (&str, [Bill; RULES])> {
    let end = &h.last().unwrap().files;
    let mut previous = None;
    h.windows(2).enumerate().map(move |(t, pair)| {
        let now = &pair[0].files;
        let child = &pair[1].files;
        let round = measured::prepare(&h[..=t], headroom(now), previous.as_ref());
        let old = &h[t.saturating_sub(1)].files;
        let mut demand = needs(now, child, end);
        deduct_shrink(&mut demand, (mass(child) - mass(now)).max(0));
        let bills = totals(
            now,
            old,
            &round,
            previous.as_ref().unwrap_or(&round),
            &demand,
        );
        previous = Some(round);
        (pair[1].label.as_str(), bills)
    })
}

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    if let Some(json) = args.next() {
        let usage = "usage: file_headroom [JSON_REPOSITORY BYTES_REPOSITORY]";
        let bytes = args.next().ok_or(usage)?;
        if args.next().is_some() {
            return Err(usage.into());
        }
        return measured::compare(json.as_ref(), bytes.as_ref());
    }
    let h = fixture();
    println!(
        "Bill16 = 64 per lasting byte short + 16 per temporary byte short + bytes of quota moved; initial grants are in place. Growth is measured through '{}'.",
        h.last().unwrap().label
    );
    println!("revision: net growth, lasting | bill16 {}", NAMES.join(" "));
    for (label, bills) in replay(&h) {
        println!(
            "{label}: {}, {} | {:?}",
            bills[0].demand,
            bills[0].lasting,
            bills.map(Bill::priced)
        );
    }
    Ok(())
}
#[cfg(test)]
#[path = "file_headroom/edits.rs"]
mod edits;
#[cfg(test)]
#[path = "file_headroom/tests.rs"]
mod tests;
