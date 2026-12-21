use super::advice::{Bill, Decision, Offer, POLICIES, Policy, Queue, Search};
use super::model::{COUNT, Host, ORDERS, Patch, Size, historical_sizes, two_rulers};

const BASE: i32 = 1486;
const CEILING: i32 = 1500;
const PULSE_END: u32 = 4;
const TICK_LIMIT: u32 = 10;

#[derive(Debug, Eq, PartialEq)]
struct Frame {
    tested: Option<(usize, bool)>,
    ready: Vec<usize>,
    bytes: String,
}

fn pulse(temporary: bool, tick: u32) -> bool {
    temporary && (1..PULSE_END).contains(&tick)
}

fn replay(
    order: [usize; COUNT],
    policy: Policy,
    temporary: bool,
    search: Search,
) -> (Vec<Frame>, Bill) {
    let (file, patches, cap) = historical_sizes();
    let mut host = Host::new(file, cap);
    let mut queue = Queue::new(&order);
    let mut bill = Bill::default();
    let mut frames = Vec::new();
    for tick in 0..TICK_LIMIT {
        let trim = pulse(temporary, tick);
        let mut tested = None;
        if tick > 0 {
            bill.switches += u32::from(trim != pulse(temporary, tick - 1));
            let offer = Offer {
                host: &host,
                patches: &patches,
                tick,
                observation: 0,
                trim,
                policy,
                search,
            };
            match queue.decide(offer, COUNT, &mut bill) {
                Decision::Try(id) => {
                    bill.checks += 1;
                    let ok = host.commit(id, &patches[id]).is_ok();
                    queue.finish(id, ok);
                    bill.failed += u32::from(!ok);
                    tested = Some((id, ok));
                }
                Decision::Park | Decision::WaitForPreparation => bill.waits += 1,
                other => panic!("unexpected {other:?}"),
            }
        }
        if !queue.complete() {
            queue.prepare(
                &patches,
                host.size.0,
                if trim { BASE } else { CEILING },
                policy == Policy::Reserve,
                &mut bill,
            );
        }
        frames.push(Frame {
            tested,
            ready: queue.ready.clone(),
            bytes: host.file.bytes(),
        });
        if queue.complete() {
            bill.ticks = tick;
            return (frames, bill);
        }
    }
    panic!("fixture exceeds its clock")
}

// The direct oracle neither sums forecast deltas to decide a fit nor uses the
// queue's section lookup. Its postimage and line test work on the flattened text.
fn place(text: &str, patch: &Patch) -> String {
    assert_eq!(text.matches(&patch.before).count(), 1);
    text.replacen(&patch.before, &patch.after, 1)
}

fn size(text: &str) -> Size {
    Size(
        text.bytes().filter(|&byte| byte == b'\n').count() as i32,
        text.len() as i32,
    )
}

fn oracle(order: [usize; COUNT], policy: Policy, temporary: bool) -> Vec<Frame> {
    let (file, patches, cap) = historical_sizes();
    let mut bytes = file.bytes();
    let mut todo = order.to_vec();
    let mut ready: Vec<usize> = Vec::new();
    let mut frames = Vec::new();
    for tick in 0..TICK_LIMIT {
        let trim = pulse(temporary, tick);
        let mut examined = ready.clone();
        if trim && policy == Policy::TrimFirst {
            examined.sort_by_key(|&id| patches[id].after.len() > patches[id].before.len());
        }
        let next = examined
            .into_iter()
            .map(|id| (id, place(&bytes, &patches[id])))
            .find(|(_, text)| {
                matches!(policy, Policy::Fifo | Policy::Reserve)
                    || size(text).excess(cap) == Size::default()
            });
        let tested = next.map(|(id, text)| {
            ready.retain(|&slot| slot != id);
            let ok = size(&text).excess(cap) == Size::default();
            if ok {
                bytes = text;
            } else {
                ready.push(id);
            }
            (id, ok)
        });
        for id in todo.clone() {
            let reserved = patches[id].delta.0 > 0 && policy == Policy::Reserve;
            if reserved {
                // Tentatively compose the pending increases, never the reductions.
                let mut outstanding = place(&bytes, &patches[id]);
                for &slot in &ready {
                    if patches[slot].delta.0 > 0 {
                        outstanding = place(&outstanding, &patches[slot]);
                    }
                }
                if size(&outstanding).0 > if trim { BASE } else { CEILING } {
                    continue;
                }
            }
            ready.push(id);
            todo.retain(|&slot| slot != id);
        }
        frames.push(Frame {
            tested,
            ready: ready.clone(),
            bytes: bytes.clone(),
        });
        if ready.is_empty() && todo.is_empty() {
            return frames;
        }
    }
    panic!("oracle exceeds its clock")
}

fn compact(bill: &Bill) -> [i32; 5] {
    [
        bill.ticks as i32,
        bill.checks as i32,
        bill.failed as i32,
        bill.probes as i32,
        bill.exposure,
    ]
}

fn exhaust(start: &str, patches: &[Patch; COUNT], cap: Size, given: u8) -> Vec<[usize; COUNT]> {
    ORDERS
        .into_iter()
        .filter(|order| {
            let mut bytes = start.to_owned();
            let mut done = given;
            for &id in order {
                if patches[id].needs & !done != 0 {
                    return false;
                }
                bytes = place(&bytes, &patches[id]);
                if size(&bytes).excess(cap) != Size::default() {
                    return false;
                }
                done |= 1 << id;
            }
            true
        })
        .collect()
}

#[test]
fn six_priorities_match_measured_frames_and_section_eight_counts() {
    // Elapsed, final checks (including misses), misses, probes, line-ticks.
    let expected = [
        [[20, 20, 2, 0, 84], [20, 20, 2, 0, 240]],
        [[18, 18, 0, 20, 70], [18, 18, 0, 20, 198]],
        [[18, 18, 0, 20, 70], [18, 18, 0, 18, 150]],
        [[18, 18, 0, 28, 0], [30, 18, 0, 42, 49]],
    ];
    let (file, patches, cap) = historical_sizes();
    let initial = file.bytes();
    let final_bytes = patches
        .iter()
        .fold(initial.clone(), |bytes, patch| place(&bytes, patch));
    let legal = exhaust(&initial, &patches, cap, 0);
    assert_eq!(legal, [[0, 1, 2], [1, 0, 2], [1, 2, 0], [2, 1, 0]]);
    for (index, policy) in POLICIES.into_iter().enumerate() {
        for temporary in [false, true] {
            let mut sum = Bill::default();
            for order in ORDERS {
                let (frames, bill) = replay(order, policy, temporary, Search::Morph);
                let (direct_frames, direct_bill) = replay(order, policy, temporary, Search::Direct);
                assert_eq!((&frames, &bill), (&direct_frames, &direct_bill));
                assert_eq!(frames, oracle(order, policy, temporary));
                assert_eq!(frames.last().unwrap().bytes, final_bytes);
                let accepted: Vec<_> = frames
                    .iter()
                    .filter_map(|f| f.tested)
                    .filter_map(|(id, ok)| ok.then_some(id))
                    .collect();
                assert!(legal.contains(&accepted.try_into().unwrap()));
                sum.plus_assign(&bill);
            }
            assert_eq!(compact(&sum), expected[index][usize::from(temporary)]);
            assert_eq!(sum.prepared, 18);
            if policy == Policy::Reserve {
                assert_eq!(sum.waits, if temporary { 12 } else { 0 });
            }
            if policy == Policy::TrimFirst && temporary {
                assert_eq!(sum.signs, 36);
            }
            println!("{policy:?}, pulse={temporary}: {sum:?}");
        }
    }
    println!(
        "setup: {} generated section pre/post pairs; no source acquisition",
        patches.len()
    );
}

#[test]
fn a_fitting_next_edit_can_destroy_an_existing_suffix() {
    let (file, patches, cap) = two_rulers();
    let initial = file.bytes();
    assert_eq!(cap.minus(size(&initial)), Size(1, 10));
    assert_eq!(
        patches.each_ref().map(|patch| patch.delta),
        [Size(1, 10), Size(1, -20), Size(-1, 20)]
    );
    assert_eq!(exhaust(&initial, &patches, cap, 0), [[1, 2, 0]]);
    let mut host = Host::new(file, cap);
    let mut queue = Queue::new(&ORDERS[0]);
    let mut bill = Bill::default();
    queue.prepare(&patches, host.size.0, cap.0, false, &mut bill);
    let decide = |q: &mut Queue, h: &Host, budget, bill: &mut Bill| {
        q.decide(
            Offer {
                host: h,
                patches: &patches,
                tick: 1,
                observation: 0,
                trim: false,
                policy: Policy::FirstFit,
                search: Search::Morph,
            },
            budget,
            bill,
        )
    };
    assert_eq!(
        decide(&mut queue, &host, 0, &mut bill),
        Decision::InspectMore
    );
    assert_eq!(decide(&mut queue, &host, 1, &mut bill), Decision::Try(0));
    host.commit(0, &patches[0]).unwrap();
    queue.finish(0, true);
    assert_eq!(decide(&mut queue, &host, COUNT, &mut bill), Decision::Park);
    let stranded = host.file.bytes();
    assert_eq!(size(&place(&stranded, &patches[1])).excess(cap), Size(1, 0));
    assert_eq!(
        size(&place(&stranded, &patches[2])).excess(cap),
        Size(0, 20)
    );
    assert_eq!(queue.ready, [1, 2]);
    assert!(
        exhaust(&initial, &patches, cap, 0)
            .iter()
            .all(|order| order[0] != 0)
    );
}
