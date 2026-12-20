use super::accounting::{Answer, Book, Direct, Event, GRID, Live, Row, SLOTS, Terms};
use morph::credit::{OpenReservation, ReservationError, ReservationHeader, TicketParts};
use std::{
    fs, io,
    num::NonZeroU64,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

#[derive(Clone, Copy)]
pub(super) struct Binding<const M: usize> {
    pub name: &'static str,
    pub account: u64,
    pub roster: [u64; M],
    pub unit: u64,
}

pub(super) struct Image<const M: usize> {
    pub header: ReservationHeader,
    pub owed: [i64; M],
    pub slots: [Option<Row<M>>; SLOTS],
}

impl<const M: usize> Image<M> {
    pub fn from(book: &Live<M>) -> Self {
        let mut open = book.book.open();
        Self {
            header: book.book.header(),
            owed: book.owed,
            slots: std::array::from_fn(|_| {
                open.next().unwrap().map(|row| Row {
                    sequence: row.sequence,
                    recipient: row.recipient,
                    reserved: row.reserved,
                    widths: row.widths.try_into().unwrap(),
                })
            }),
        }
    }

    pub fn restore(&self) -> Result<Live<M>, ReservationError> {
        let rows = self.slots.each_ref().map(|slot| {
            slot.as_ref().map(|row| OpenReservation {
                sequence: row.sequence,
                recipient: row.recipient,
                reserved: row.reserved,
                widths: &row.widths,
            })
        });
        let book = Book::restore(self.header, rows, [[0; M]; SLOTS])?;
        Ok(Live {
            book,
            owed: self.owed,
        })
    }

    pub fn direct(&self) -> Direct<M> {
        Direct {
            header: self.header,
            owed: self.owed,
            slots: self.slots,
        }
    }

    pub fn encode(&self, binding: Binding<M>, generation: u64) -> Vec<u8> {
        let mut out = Vec::new();
        words(
            &mut out,
            [
                generation,
                self.header.account,
                self.header.denominator.get(),
                self.header.recipients as u64,
                self.header.slots as u64,
                self.header.next,
                binding.unit,
            ],
        );
        words(&mut out, binding.roster);
        words(&mut out, self.owed.map(|n| n as u64));
        for slot in self.slots {
            words(&mut out, [u64::from(slot.is_some())]);
            if let Some(row) = slot {
                words(&mut out, [row.sequence, row.recipient as u64, row.reserved]);
                words(&mut out, row.widths);
            }
        }
        out
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    Format,
    Binding,
    Generation,
    UnapprovedImage,
    Shape,
}

pub(super) fn decode<const M: usize>(
    bytes: &[u8],
    binding: Binding<M>,
    approved: u64,
) -> Result<Image<M>, Refusal> {
    let mut data = Reader(bytes);
    if data.word()? != approved {
        return Err(Refusal::Generation);
    }
    let header = ReservationHeader {
        account: data.word()?,
        denominator: data.denominator()?,
        recipients: data.index()?,
        slots: data.index()?,
        next: data.word()?,
    };
    if header.account != binding.account
        || header.denominator != GRID
        || data.word()? != binding.unit
        || data.grid::<M>()? != binding.roster
    {
        return Err(Refusal::Binding);
    }
    let owed = data.grid::<M>()?.map(|n| n as i64);
    let mut slots = [None; SLOTS];
    for slot in &mut slots {
        *slot = match data.word()? {
            0 => None,
            1 => Some(Row {
                sequence: data.word()?,
                recipient: data.index()?,
                reserved: data.word()?,
                widths: data.grid()?,
            }),
            _ => return Err(Refusal::Format),
        };
    }
    if !data.0.is_empty() {
        return Err(Refusal::Format);
    }
    Ok(Image {
        header,
        owed,
        slots,
    })
}

pub(super) fn checked<const M: usize>(
    bytes: &[u8],
    binding: Binding<M>,
    generation: u64,
) -> Result<Live<M>, Refusal> {
    decode(bytes, binding, generation)?
        .restore()
        .map_err(|_| Refusal::Shape)
}

fn words(out: &mut Vec<u8>, items: impl IntoIterator<Item = u64>) {
    for n in items {
        out.extend_from_slice(&n.to_le_bytes());
    }
}

fn receipt(out: &mut Vec<u8>, parts: TicketParts) {
    words(
        out,
        [
            parts.account,
            parts.denominator.get(),
            parts.sequence,
            parts.slot as u64,
            parts.recipient as u64,
        ],
    );
}

pub(super) fn command<const M: usize>(out: &mut Vec<u8>, event: Event<M>) {
    match event {
        Event::Start(t) => {
            words(out, [0, t.reserve]);
            words(out, t.widths);
            words(out, t.ready.map(u64::from));
        }
        Event::Bill(parts, cost) => {
            words(out, [1, cost]);
            receipt(out, parts);
        }
    }
}

pub(super) fn report(out: &mut Vec<u8>, answer: Answer, owed: &[i64], next: u64) {
    use ReservationError::*;
    match answer {
        Err(error) => words(
            out,
            [match error {
                Terms => 2,
                Full => 3,
                Sequence => 4,
                Ticket => 5,
                Overflow => 6,
            }],
        ),
        Ok(None) => words(out, [0]),
        Ok(Some(parts)) => {
            words(out, [1]);
            receipt(out, parts);
        }
    }
    words(out, owed.iter().map(|&n| n as u64));
    words(out, [next]);
}

pub(super) struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn word(&mut self) -> Result<u64, Refusal> {
        Ok(u64::from_le_bytes(
            self.take(size_of::<u64>())?.try_into().unwrap(),
        ))
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8], Refusal> {
        let (head, tail) = self.0.split_at_checked(n).ok_or(Refusal::Format)?;
        self.0 = tail;
        Ok(head)
    }

    fn index(&mut self) -> Result<usize, Refusal> {
        self.word()?.try_into().map_err(|_| Refusal::Format)
    }

    fn denominator(&mut self) -> Result<NonZeroU64, Refusal> {
        NonZeroU64::new(self.word()?).ok_or(Refusal::Format)
    }

    fn grid<const M: usize>(&mut self) -> Result<[u64; M], Refusal> {
        let mut grid = [0; M];
        for n in &mut grid {
            *n = self.word()?;
        }
        Ok(grid)
    }

    pub fn frame(&mut self) -> Result<&'a [u8], Refusal> {
        let size = self.index()?;
        self.take(size)
    }

    pub fn event<const M: usize>(&mut self) -> Result<Event<M>, Refusal> {
        let tag = self.word()?;
        let cost = self.word()?;
        match tag {
            0 => {
                let widths = self.grid()?;
                let ready = self.grid::<M>()?;
                if ready.into_iter().any(|r| r > 1) {
                    return Err(Refusal::Format);
                }
                Ok(Event::Start(Terms {
                    widths,
                    ready: ready.map(|r| r == 1),
                    reserve: cost,
                }))
            }
            1 => Ok(Event::Bill(
                TicketParts {
                    account: self.word()?,
                    denominator: self.denominator()?,
                    sequence: self.word()?,
                    slot: self.index()?,
                    recipient: self.index()?,
                },
                cost,
            )),
            _ => Err(Refusal::Format),
        }
    }
}

pub(super) fn request<const M: usize>(image: &[u8], events: &[Event<M>]) -> Vec<u8> {
    let mut bytes = Vec::new();
    words(&mut bytes, [image.len() as u64]);
    bytes.extend_from_slice(image);
    for &event in events {
        command(&mut bytes, event);
    }
    bytes
}

/// Disposable single-writer fixture. `current` is the approved image;
/// partial `pending` writes have no authority. This is not a production journal.
pub(super) struct Store(PathBuf);

impl Store {
    pub fn new() -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "morph-turns-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }

    pub fn stage(&self, bytes: &[u8]) -> io::Result<()> {
        fs::write(self.0.join("pending"), bytes)
    }

    pub fn commit(&self, bytes: &[u8]) -> io::Result<()> {
        self.stage(bytes)?;
        fs::rename(self.0.join("pending"), self.current())
    }

    pub fn current(&self) -> PathBuf {
        self.0.join("current")
    }

    pub fn read(&self) -> io::Result<Vec<u8>> {
        fs::read(self.current())
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
