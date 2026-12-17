//! Frame each site's sample before shipment; silence is never a zero.
use super::*;

#[derive(Clone, Copy)]
enum Encoding {
    Dense,
    Sparse,
}

impl Encoding {
    // The length byte frames the message; both forms carry its site and tick.
    fn encode(self, site: usize, tick: usize, gap: i8) -> [u8; 4] {
        let len = if matches!(self, Self::Sparse) && gap == 0 {
            3
        } else {
            4
        };
        [len, site as u8, tick as u8, gap as u8]
    }

    fn receive(
        self,
        tick: usize,
        frames: impl IntoIterator<Item = impl AsRef<[u8]>>,
    ) -> Option<i32> {
        let mut sites = 0u16;
        let mut sum = 0;
        for frame in frames {
            let bytes = frame.as_ref();
            let (&len, body) = bytes.split_first()?;
            if usize::from(len) != bytes.len() {
                return None;
            }
            let (site, at, gap) = match *body {
                [site, at, gap] => (site, at, gap as i8),
                [site, at] if matches!(self, Self::Sparse) => (site, at, 0),
                _ => return None,
            };
            if usize::from(at) != tick {
                continue;
            }
            if usize::from(site) >= P || sites & (1 << site) != 0 {
                return None;
            }
            sites |= 1 << site;
            sum += i32::from(gap);
        }
        (sites == (1 << P) - 1).then_some(sum)
    }
}

struct Dispatcher {
    ring: [Option<i32>; SPAN],
    unknown: usize,
    sum: i32,
    limit: i32,
    alarm: Option<usize>,
}

impl Dispatcher {
    fn new(limit: i32) -> Self {
        Self {
            ring: [Some(0); SPAN],
            unknown: 0,
            sum: 0,
            limit,
            alarm: None,
        }
    }

    fn close(
        &mut self,
        encoding: Encoding,
        tick: usize,
        timely: impl IntoIterator<Item = impl AsRef<[u8]>>,
    ) -> Option<i32> {
        let value = encoding.receive(tick, timely);
        let old = std::mem::replace(&mut self.ring[tick % SPAN], value);
        self.unknown += usize::from(value.is_none());
        self.unknown -= usize::from(old.is_none());
        self.sum += value.unwrap_or(0) - old.unwrap_or(0);
        if self.unknown != 0 {
            return None;
        }
        let score = self.sum.abs();
        if tick >= START && self.alarm.is_none() && score > self.limit {
            self.alarm = Some(tick);
        }
        Some(score)
    }
}

fn frame_bytes(frame: &[u8; 4]) -> &[u8] {
    &frame[..usize::from(frame[0])]
}

fn response(panel: &Panel, alarm: Option<usize>) -> Effect {
    match alarm {
        Some(tick) => panel.replay(Policy::Alarm(tick)),
        None => Effect {
            bill: panel.cut,
            ..Effect::default()
        },
    }
}

#[derive(Default)]
struct Traffic {
    reads: usize,
    messages: usize,
    bytes: usize,
}

fn replay(panel: &Panel, encoding: Encoding, limit: i32, traffic: &mut Traffic) -> Option<usize> {
    let mut dispatcher = Dispatcher::new(limit);
    for tick in 0..T {
        let frames = std::array::from_fn::<_, P, _>(|site| {
            traffic.reads += 1;
            let frame = encoding.encode(site, tick, panel.samples[site][tick].ready_gap);
            traffic.messages += 1;
            traffic.bytes += usize::from(frame[0]);
            frame
        });
        let score = dispatcher.close(encoding, tick, frames.iter().map(frame_bytes));
        assert_eq!(score, Some(panel.score[tick][READY_GAP]));
    }
    dispatcher.alarm
}

pub(super) fn print(limit: i32, trials: usize) {
    println!(
        "Readiness transport: one length-framed site+tick message per site per tick; dense always sends the signed byte, sparse omits it for witnessed zero. Compare complete delivery on the replay's common tick schedule, closing each batch at its tick deadline. No aggregation at the sender boundary; missing coverage is unknown."
    );
    println!(
        "transport | panels alarms reads messages bytes transport-price | paid wait moves unserved"
    );
    for world in [Null, Slow, StaggerSlow] {
        let mut dense = Traffic::default();
        let mut sparse = Traffic::default();
        let mut service = Bill::default();
        let mut alarms = 0;
        for trial in 0..trials {
            let panel = Panel::new(trials + trial, world);
            let at = replay(&panel, Encoding::Dense, limit, &mut dense);
            assert_eq!(at, replay(&panel, Encoding::Sparse, limit, &mut sparse));
            // Identical notice ticks produce identical commands on this carried plant.
            alarms += usize::from(at.is_some());
            service.add(response(&panel, at).bill);
        }
        for (name, traffic) in [("dense", dense), ("sparse", sparse)] {
            println!(
                "{world:?} {name} | {trials} {alarms} {} {} {} {} | {} {} {} {}",
                traffic.reads,
                traffic.messages,
                traffic.bytes,
                traffic.messages + traffic.bytes,
                service.paid,
                service.wait,
                service.moves,
                service.left,
            );
        }
    }
    println!(
        "Transport price: at 1 per message and 1 per encoded byte, sparse saves one per witnessed zero and ties if none are zero; at zero byte price the bills tie. No local reads or messages avoided. Encoder CPU, network overhead beyond these frames and live latency are not priced."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_timely_complete_windows_authorize_worker_commands() {
        let panel = Panel::new(256, Slow);
        let deadline = 35;
        for encoding in [Encoding::Dense, Encoding::Sparse] {
            let frames = |tick, gap| {
                std::array::from_fn::<_, P, _>(|site| {
                    encoding.encode(site, tick, if site == 0 { gap } else { 0 })
                })
            };
            let quiet_dispatcher = || {
                let mut dispatcher = Dispatcher::new(0);
                for tick in 0..deadline {
                    assert_eq!(
                        dispatcher.close(encoding, tick, frames(tick, 0).iter().map(frame_bytes)),
                        Some(0)
                    );
                }
                assert_eq!(dispatcher.alarm, None);
                dispatcher
            };
            let mut timely = quiet_dispatcher();
            let batch = frames(deadline, 1);
            assert_eq!(
                timely.close(encoding, deadline, batch.iter().map(frame_bytes)),
                Some(1)
            );
            assert_eq!(timely.alarm, Some(deadline));
            assert!(
                response(&panel, timely.alarm)
                    .first
                    .is_some_and(|tick| tick > deadline)
            );

            // Lose the exception itself, or lose coverage while the exception arrives.
            for missing in [0, 1] {
                let mut late = quiet_dispatcher();
                let available = batch
                    .iter()
                    .enumerate()
                    .filter(|&(site, _)| site != missing)
                    .map(|(_, frame)| frame_bytes(frame));
                assert_eq!(late.close(encoding, deadline, available), None);
                for offset in 1..=SPAN {
                    let tick = deadline + offset;
                    let current = frames(tick, 0);
                    let overdue = (offset == 1).then(|| frame_bytes(&batch[missing]));
                    assert_eq!(
                        late.close(
                            encoding,
                            tick,
                            current.iter().map(frame_bytes).chain(overdue)
                        ),
                        (offset == SPAN).then_some(0)
                    );
                }
                assert_eq!(late.alarm, None);
                assert_eq!(response(&panel, late.alarm).first, None);
            }
        }
    }

    #[test]
    fn signed_exceptions_survive_and_truncation_is_not_zero() {
        let encoding = Encoding::Sparse;
        let complete = std::array::from_fn::<_, P, _>(|site| encoding.encode(site, 7, 0));
        let plus = encoding.encode(0, 7, 7);
        let minus = encoding.encode(1, 7, -9);
        let rest = complete[2..].iter().map(|f| &f[..3]);
        assert_eq!(
            encoding.receive(7, [&plus[..], &minus].into_iter().chain(rest.clone())),
            Some(-2)
        );
        assert_eq!(
            encoding.receive(7, [&plus[..3], &minus].into_iter().chain(rest)),
            None
        );
    }
}
