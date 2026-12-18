use super::*;
use std::collections::VecDeque;

#[derive(Clone, Copy)]
pub(super) struct Source<'a> {
    pub(super) image: &'a [u8; N],
    pub(super) stamp: u64,
    pub(super) grant: u64,
    pub(super) retained: u64,
    pub(super) stale: u64,
}

pub(super) const STAMP: u64 = 17;
const TTL: u64 = 8;
const ADDRESS: usize = HEADER + 4;

fn ticket(kind: u8, stamp: u64, rect: Rect) -> [u8; ADDRESS] {
    let mut request = [0; ADDRESS];
    header(kind, stamp, &mut request);
    request[HEADER..].copy_from_slice(&[rect.x as u8, rect.y as u8, rect.w as u8, rect.h as u8]);
    request
}

impl Source<'_> {
    pub(super) fn tile(self, i: usize) -> Vec<u8> {
        debug_assert!((self.grant & self.retained) & (1 << i) != 0);
        let epoch = self.stamp - u64::from(self.stale & (1 << i) != 0);
        tile_frame(self.image, epoch, i)
    }

    pub(super) fn raw(self, entry: &Entry, intersect: u64, link: &mut Link) -> Fallible<Outcome> {
        let Entry { release, query, .. } = *entry;
        let plain = |answer, at, stop| Ok(Outcome { answer, at, stop });
        if intersect & !(self.grant & query.rights) != 0 {
            return plain(None, release, Stop::Denied);
        }
        if intersect & !self.retained != 0 {
            return plain(None, release, Stop::NotRetained);
        }
        if link.free.max(release) >= query.deadline {
            return plain(None, query.deadline, Stop::LinkBusy);
        }
        let request = ticket(b'R', self.stamp, query.rect);
        let frame = link.send(release, Kind::Request, &request);
        let at = frame.arrival;
        let decoded = frame.read()?;
        if decoded != request {
            return Err("invalid crop request".into());
        }
        let epoch = self.stamp - u64::from(intersect & self.stale != 0);
        let reply = link.send(
            at,
            Kind::Reply,
            &replay::raw_crop(self.image, epoch, query.rect),
        );
        let at = reply.arrival;
        let bytes = reply.read()?;
        if at > query.deadline {
            return plain(None, query.deadline, Stop::InFlight);
        }
        if bytes.len() != ADDRESS + query.rect.w * query.rect.h
            || bytes[..ADDRESS] != ticket(b'C', self.stamp, query.rect)
        {
            return plain(None, at, Stop::Rejected);
        }
        let sum = bytes[ADDRESS..].iter().copied().map(u32::from).sum::<u32>();
        plain(Some(sum >= query.threshold), at, Stop::Answer)
    }
}

struct Flight {
    tile: usize,
    frame: Frame,
    owner: Option<usize>, // None means authorized prepublication
}

#[derive(Clone, Copy)]
struct Cached {
    pixels: [u8; AREA],
    expires: u64,
    owner: Option<usize>,
}

// A capture boundary retires the old archive and pending requests. Only
// admitted pixels and their original leases can cross it.
pub(super) struct Snapshot {
    pub(super) stamp: u64,
    cache: [Option<Cached>; TILES],
}

impl Snapshot {
    pub(super) fn payload_bytes(&self) -> usize {
        self.cache.iter().flatten().count() * AREA
    }
}

pub(super) struct View<'a> {
    pub(super) summary_at: u64,
    archive: Archive,
    source: Source<'a>,
    flights: VecDeque<Flight>,
    cache: [Option<Cached>; TILES],
}

impl<'a> View<'a> {
    pub(super) fn new(source: Source<'a>, arm: Arm, link: &mut Link) -> Fallible<Self> {
        let frame = link.send(0, Kind::Summary, &summary(source.image, source.stamp));
        let mut view = Self {
            summary_at: frame.arrival,
            archive: Archive::read(&frame.read()?, source.stamp)?,
            source,
            flights: VecDeque::new(),
            cache: [None; TILES],
        };
        if arm == Arm::Upfront {
            for tile in tiles(source.grant & source.retained) {
                view.send(tile, None, link.free, link);
            }
        }
        Ok(view)
    }

    pub(super) fn close(mut self, at: u64) -> Fallible<Snapshot> {
        self.receive(at, false)?;
        for slot in &mut self.cache {
            if slot.is_some_and(|item| item.expires <= at) {
                *slot = None;
            }
        }
        Ok(Snapshot {
            stamp: self.archive.stamp,
            cache: self.cache,
        })
    }

    pub(super) fn lift(&mut self, old: Snapshot, certified: u64, arrival: u64) -> usize {
        // The certified arm waits for both publications, even on refusal.
        self.summary_at = self.summary_at.max(arrival);
        let mut reused = 0;
        for i in tiles(certified & self.source.grant) {
            if let Some(item) = old.cache[i]
                && self.summary_at < item.expires
            {
                self.cache[i] = Some(item);
                reused += 1;
            }
        }
        reused
    }

    fn send(&mut self, tile: usize, owner: Option<usize>, at: u64, link: &mut Link) {
        let frame = link.send(at, Kind::Reply, &self.source.tile(tile));
        self.flights.push_back(Flight { tile, frame, owner });
    }

    pub(super) fn request(
        &mut self,
        tile: usize,
        owner: usize,
        at: u64,
        link: &mut Link,
    ) -> Fallible<u64> {
        let mut query = [0; REQUEST];
        header(b'Q', self.archive.stamp, &mut query);
        query[HEADER] = tile as u8;
        let sent = link.send(at, Kind::Request, &query);
        let at = sent.arrival;
        if sent.read()? != query {
            return Err("invalid tile request".into());
        }
        self.send(tile, Some(owner), at, link);
        Ok(link.free)
    }

    pub(super) fn receive(&mut self, now: u64, trace: bool) -> Fallible<()> {
        while self
            .flights
            .front()
            .is_some_and(|flight| flight.frame.arrival <= now)
        {
            let Flight { tile, frame, owner } = self.flights.pop_front().unwrap();
            let at = frame.arrival;
            let bytes = frame.read()?;
            let result = admit(&bytes, &self.archive, tile);
            if trace {
                println!(
                    "  reply owner={owner:?} tile={tile} arrival={at}: {:?}",
                    result.map(|_| "admitted")
                );
            }
            if let Ok(&pixels) = result {
                self.cache[tile] = Some(Cached {
                    pixels,
                    expires: at + TTL,
                    owner,
                });
            }
        }
        Ok(())
    }

    pub(super) fn earliest(&self, wanted: u64) -> Option<u64> {
        self.flights
            .iter()
            .find(|r| wanted & (1 << r.tile) != 0)
            .map(|r| r.frame.arrival)
    }

    pub(super) fn pieces(
        &self,
        masks: &[u64; TILES],
        rights: u64,
        now: u64,
        owner: usize,
        arm: Arm,
    ) -> [Bounds; TILES] {
        std::array::from_fn(|i| {
            let mask = masks[i];
            if rights & (1 << i) != 0
                && let Some(cached) = self.cache[i]
                && now < cached.expires
                && (arm != Arm::Forget || cached.owner == Some(owner))
            {
                let sum = project(&cached.pixels, mask);
                (sum, sum)
            } else {
                bounds(
                    u32::from(self.archive.sums[i]),
                    mask.count_ones(),
                    AREA as u32,
                    WHITE,
                )
            }
        })
    }
}
