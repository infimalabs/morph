//! Logical byte stores for the offline archive replay, not a durable file format.

const STREAMS: usize = 2;
const RECENT: usize = 2;
const HOT: u8 = 0x80;
const INDEX: usize = 4;
const COLD_HEADER: usize = 3;
const IMAGE_HEADER: usize = 2;
const COPY_SCRATCH: usize = 1;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Bill {
    pub(super) read: usize,
    pub(super) cold_read: usize,
    pub(super) copied: usize,
    pub(super) written: usize,
    pub(super) requests: usize,
    pub(super) misses: usize,
}

impl Bill {
    fn read_cold(&mut self, bytes: usize) {
        self.read += bytes;
        self.cold_read += bytes;
    }

    fn copy(&mut self, bytes: usize) {
        self.copied += bytes;
        self.written += bytes;
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Policy {
    FloorsAndPool,
    PinnedLru,
    LargestFirst,
    Direct,
}

pub(super) const POLICIES: [Policy; 4] = [
    Policy::FloorsAndPool,
    Policy::PinnedLru,
    Policy::LargestFirst,
    Policy::Direct,
];

// One encoded row: cold offset, payload length, stream with resident bit,
// last reference (the common intake tick before the query trace begins).
struct Slot {
    row: [u8; INDEX],
    hot: Vec<u8>,
}

impl Slot {
    fn stream(&self) -> usize {
        usize::from(self.row[2] & !HOT)
    }

    fn len(&self) -> usize {
        usize::from(self.row[1])
    }
}

pub(super) struct Saved {
    header: [u8; IMAGE_HEADER], // generation, hot limit
    slots: Vec<Slot>,
}

pub(super) struct Reader {
    image: Saved,
    pub(super) bill: Bill,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Request {
    pub(super) id: u8,
    pub(super) generation: u8,
    pub(super) due: u8,
    pub(super) limit: usize,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Reply<'a> {
    pub(super) id: u8,
    pub(super) generation: u8,
    pub(super) bytes: &'a [u8],
    pub(super) cold: bool,
}

impl Reader {
    pub(super) fn open(cap: u8) -> Self {
        Self {
            image: Saved {
                header: [0, cap],
                slots: Vec::new(),
            },
            bill: Bill {
                written: IMAGE_HEADER,
                ..Bill::default()
            },
        }
    }

    pub(super) fn save(self) -> Saved {
        self.image
    }

    pub(super) fn restart(image: Saved) -> Self {
        Self {
            image,
            bill: Bill::default(),
        }
    }

    pub(super) fn generation(&self) -> u8 {
        self.image.header[0]
    }

    pub(super) fn used(&self) -> usize {
        IMAGE_HEADER
            + self.image.slots.len() * INDEX
            + self
                .image
                .slots
                .iter()
                .map(|slot| slot.hot.len())
                .sum::<usize>()
    }

    // The only bounded-run cursor is the ordinal; markers have no payload.
    pub(super) fn admit(
        &mut self,
        cold: &mut Vec<u8>,
        stream: u8,
        bytes: &[u8],
    ) -> Result<usize, usize> {
        let peak =
            self.used() + INDEX + bytes.len() + usize::from(!bytes.is_empty()) * COPY_SCRATCH;
        if peak > usize::from(self.image.header[1]) {
            return Err(peak);
        }
        let id = u8::try_from(self.image.slots.len()).unwrap();
        let offset = u8::try_from(cold.len()).unwrap();
        let len = u8::try_from(bytes.len()).unwrap();
        cold.extend([id, stream, len]);
        cold.extend_from_slice(bytes);
        self.bill.written += COLD_HEADER;
        self.bill.copy(bytes.len());

        // Stream the previously appended payload into its final hot slot.
        // Charge a one-byte transfer cell, not a spare record-sized buffer.
        self.bill.read_cold(bytes.len());
        let mut hot = Vec::with_capacity(bytes.len());
        for &byte in &cold[usize::from(offset) + COLD_HEADER..] {
            hot.push(byte);
        }
        self.bill.copy(hot.len());
        self.bill.written += INDEX;
        let tag = stream | if hot.is_empty() { 0 } else { HOT };
        self.image.slots.push(Slot {
            row: [offset, len, tag, id],
            hot,
        });
        Ok(peak)
    }

    fn floors(&self) -> usize {
        let mut left = [RECENT; STREAMS];
        let mut mask = 0;
        for (id, slot) in self.image.slots.iter().enumerate().rev() {
            let k = &mut left[slot.stream()];
            if slot.len() != 0 && *k != 0 {
                *k -= 1;
                mask |= 1 << id;
            }
        }
        mask
    }

    pub(super) fn set_cap(&mut self, cap: u8, policy: Policy) -> Result<(), usize> {
        // Read the encoded rows to find the floors, then sum by stream.
        self.bill.read += 2 * self.image.slots.len() * INDEX;
        let pinned = self.floors();
        let slots = &mut self.image.slots;
        let metadata = IMAGE_HEADER + slots.len() * INDEX;
        let mut minimum = metadata;
        let mut spare = [0; STREAMS];
        for (id, slot) in slots.iter().enumerate() {
            if pinned & (1 << id) != 0 {
                assert_eq!(slot.hot.len(), slot.len());
                minimum += slot.len();
            } else {
                spare[slot.stream()] += slot.hot.len();
            }
        }
        if minimum > usize::from(cap) {
            return Err(minimum);
        }
        if matches!(policy, Policy::Direct) && spare != [0; STREAMS] {
            self.bill.read += slots.len() * INDEX;
            for (id, slot) in slots.iter_mut().enumerate() {
                if pinned & (1 << id) == 0 && slot.row[2] & HOT != 0 {
                    slot.hot = Vec::new();
                    slot.row[2] &= !HOT;
                    self.bill.written += 1;
                }
            }
            spare = [0; STREAMS];
        }
        while minimum + spare.iter().sum::<usize>() > usize::from(cap) {
            // Only already-resident optional slots are candidates. No cold prefetch.
            self.bill.read += slots.len() * INDEX;
            let (id, victim) = slots
                .iter_mut()
                .enumerate()
                .filter(|(id, slot)| pinned & (1 << id) == 0 && slot.row[2] & HOT != 0)
                .max_by_key(|(id, slot)| {
                    let priority = match policy {
                        Policy::FloorsAndPool => spare[slot.stream()],
                        Policy::LargestFirst => slot.len(),
                        _ => 0,
                    };
                    (
                        priority,
                        std::cmp::Reverse(slot.row[3]),
                        std::cmp::Reverse(*id),
                    )
                })
                .unwrap();
            debug_assert_eq!(pinned & (1 << id), 0);
            spare[victim.stream()] -= victim.len();
            victim.hot = Vec::new();
            victim.row[2] &= !HOT;
            self.bill.written += 1;
        }
        self.image.header = [self.generation() + 1, cap];
        self.bill.written += IMAGE_HEADER;
        Ok(())
    }

    fn address(&mut self, id: u8) -> Option<&Slot> {
        let slot = self.image.slots.get(usize::from(id))?;
        self.bill.read += INDEX;
        (slot.len() != 0).then_some(slot)
    }

    pub(super) fn lookup<'a>(&'a mut self, cold: &'a [u8], request: Request) -> Option<Reply<'a>> {
        self.bill.requests += 1;
        let row = self.address(request.id)?.row;
        let length = usize::from(row[1]);
        if row[2] & HOT != 0 {
            if length > request.limit {
                return None;
            }
            self.bill.read += length;
            let bytes = &self.image.slots[usize::from(request.id)].hot;
            return Some(Reply {
                id: request.id,
                generation: request.generation,
                bytes,
                cold: false,
            });
        }
        self.fetch(cold, request, row)
    }

    // A cold reply does not borrow the hot image. It may arrive after a cap change.
    pub(super) fn begin_cold<'a>(&mut self, cold: &'a [u8], request: Request) -> Option<Reply<'a>> {
        self.bill.requests += 1;
        let row = self.address(request.id)?.row;
        assert_eq!(row[2] & HOT, 0);
        self.fetch(cold, request, row)
    }

    fn fetch<'a>(
        &mut self,
        cold: &'a [u8],
        request: Request,
        row: [u8; INDEX],
    ) -> Option<Reply<'a>> {
        let start = usize::from(row[0]);
        let length = usize::from(row[1]);
        if COLD_HEADER + length > request.limit {
            return None;
        }
        let record = cold.get(start..start + COLD_HEADER + length)?;
        self.bill.read_cold(COLD_HEADER);
        if record[..COLD_HEADER] != [request.id, row[2] & !HOT, row[1]] {
            return None;
        }
        self.bill.read_cold(length);
        Some(Reply {
            id: record[0],
            generation: request.generation,
            bytes: &record[COLD_HEADER..],
            cold: true,
        })
    }
}
