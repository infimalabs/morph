//! Disposable, unpaced fixed-cap bursts. Hashes use Flux's real worker table.
use super::super::cpu_us;
use super::super::thread_host::{TABLE, build, work};
use std::{
    sync::{
        Barrier, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

pub(super) const DEADLINE: Duration = Duration::from_millis(6);
pub(super) const N: usize = 192;
pub(super) const PILOT: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Meter {
    Off,
    Count,
    Sample,
    Full,
}

impl Meter {
    fn times(self, id: usize) -> bool {
        self == Self::Full || (self == Self::Sample && id.is_multiple_of(8))
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Load {
    Light,
    Hash,
    Contended,
    Start,
    Queue,
    TooLate,
}

impl Load {
    pub(super) const ALL: [Self; 6] = [
        Self::Light,
        Self::Hash,
        Self::Contended,
        Self::Start,
        Self::Queue,
        Self::TooLate,
    ];
    pub(super) fn rounds(self, jitter: usize) -> usize {
        match self {
            Self::Hash | Self::Contended => 8 + jitter,
            _ => 2 + jitter,
        }
    }
}

fn job(table: &[u8], id: usize, rounds: usize) -> u64 {
    (0..rounds).fold(0u64, |hash, k| {
        hash.rotate_left(1) ^ work(table, (id + 257 * k) as u64)
    })
}

pub(super) fn oracle(table: &[u8], rounds: usize) -> [u64; N] {
    std::array::from_fn(|i| job(table, i, rounds))
}

pub(super) fn table() -> Vec<u8> {
    build(TABLE)
}

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Observation {
    pub elapsed: Duration,
    pub drain: Duration,
    pub hashing: Duration,
    pub sampled: usize,
    pub completed: usize,
    pub on_time: usize,
    pub digest: u64,
    pub cpu_us: Option<u64>,
}

pub(super) fn burst(
    load: Load,
    rounds: usize,
    meter: Meter,
    cap: usize,
    expected: &[u64],
    retire_one: bool,
) -> Observation {
    let n = expected.len();
    assert!(n >= cap && cap > 0 && n <= N);
    let locks: [Mutex<()>; 4] = std::array::from_fn(|_| Mutex::new(()));
    let next = AtomicUsize::new(cap);
    let (send, recv) = mpsc::channel();
    let mut received = [None; N];
    let mut out = Observation::default();
    let before_cpu = cpu_us();
    let start = Instant::now();
    if let Load::Queue | Load::TooLate = load {
        thread::sleep(Duration::from_millis(if matches!(load, Load::Queue) {
            3
        } else {
            10
        }));
    }
    // Only the retirement fixture waits here: the first seat must have
    // joined with its result before any survivor can run the rest.
    let barrier = &Barrier::new(cap);
    thread::scope(|scope| {
        let mut seats = Vec::with_capacity(cap);
        for seat in 0..cap {
            let send = send.clone();
            let next = &next;
            let lock = &locks[if matches!(load, Load::Contended) {
                0
            } else {
                seat
            }];
            seats.push(scope.spawn(move || {
                if retire_one && seat != 0 {
                    barrier.wait();
                }
                if matches!(load, Load::Start) {
                    thread::sleep(Duration::from_millis(3));
                }
                let table = build(TABLE);
                let mut hashing = Duration::ZERO;
                let mut sampled = 0;
                let mut id = seat;
                while id < n {
                    let hash = {
                        let _permit = lock.lock().unwrap();
                        let begin = meter.times(id).then(Instant::now);
                        let h = job(&table, id, rounds);
                        if let Some(begin) = begin {
                            hashing += begin.elapsed();
                            sampled += 1;
                        }
                        h
                    };
                    send.send((id, hash)).unwrap();
                    if retire_one && seat == 0 {
                        break;
                    }
                    id = next.fetch_add(1, Ordering::Relaxed);
                }
                (hashing, sampled)
            }));
        }
        drop(send);
        if retire_one {
            let (time, sampled) = seats.swap_remove(0).join().unwrap();
            assert_eq!(sampled, 1);
            out.hashing += time;
            out.sampled += sampled;
            barrier.wait();
        }
        // Identical client receipt timestamp in every arm, including Off.
        for (id, hash) in recv.iter().take(n) {
            out.elapsed = start.elapsed();
            out.on_time += usize::from(out.elapsed <= DEADLINE);
            assert!(received[id].replace(hash).is_none(), "duplicate completion");
            out.completed += 1;
        }
        for seat in seats {
            let (time, sampled) = seat.join().unwrap();
            out.hashing += time;
            out.sampled += sampled;
        }
    });
    out.drain = start.elapsed() - out.elapsed;
    out.cpu_us = before_cpu.zip(cpu_us()).and_then(|(a, b)| b.checked_sub(a));
    assert_eq!(out.completed, n);
    for (&got, &want) in received.iter().zip(expected) {
        assert_eq!(got, Some(want), "missing ID or wrong hash");
        out.digest ^= want;
    }
    assert_eq!(
        out.sampled,
        match meter {
            Meter::Full => n,
            Meter::Sample => n.div_ceil(8),
            _ => 0,
        }
    );
    out
}
