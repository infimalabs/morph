use morph_control::plan::{Error, Table};
use morph_control::{Offer, Room, Window};

type Bytes = usize;
const ITEMS: usize = 5;
const ROWS: usize = 1 << ITEMS;
type Choices = Table<ITEMS, ROWS>;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Item {
    pub bytes: Bytes,
    /// Measured or declared avoided loss. No reading cannot authorize eviction.
    pub saved: Option<u64>,
    pub movement: u64,
    pub protected: bool,
    /// Same domain means allocations or recovery work cannot be counted twice.
    pub domains: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Pick {
    pub keep: usize,
    pub rows: usize,
    pub table_bytes: usize,
}

impl Item {
    fn fixed(self) -> bool {
        self.protected || self.saved.is_none()
    }
}

pub(crate) fn priced(items: &[Item], cap: Bytes, base: Bytes) -> Result<Pick, Error> {
    let mut active = base;
    let mut keep = 0;
    let mut table: Option<Choices> = None;
    let mut domains = 0;
    for (i, &item) in items.iter().enumerate() {
        if i >= ITEMS {
            return Err(Error::TableFull);
        }
        if item.domains & domains != 0 {
            return Err(Error::Overlap);
        }
        domains |= item.domains;
        if item.fixed() {
            keep |= 1 << i;
            active = active.checked_add(item.bytes).ok_or(Error::Overflow)?;
            continue;
        }
        let no = Offer {
            starts: 0,
            demand: 0,
            saving: 0,
            transition: item.movement,
        };
        let yes = Offer {
            starts: item.bytes,
            demand: 0,
            saving: item.saved.unwrap(),
            transition: 0,
        };
        // Retaining wins an exact tie, then earlier stable identities win.
        let leaf = Choices::leaf(i, item.domains, &[Some(yes), Some(no)])?;
        table = Some(match table {
            Some(plan) => plan.join(&leaf)?,
            None => leaf,
        });
    }
    if active > cap {
        return Err(Error::Overcommitted(active - cap));
    }
    let Some(table) = table else {
        return Ok(Pick {
            keep,
            rows: 0,
            table_bytes: 0,
        });
    };
    let plan = table.select(Window {
        ceiling: cap,
        active,
        room: Room::Fresh(0),
        progress: false,
    })?;
    for (i, selected) in plan.plan.selected.iter().enumerate() {
        if *selected == Some(0) {
            keep |= 1 << i;
        }
    }
    // Inline table footprint per retained node, not a claim about the stack peak.
    Ok(Pick {
        keep,
        rows: table.plans().len(),
        table_bytes: size_of::<Choices>(),
    })
}

// Independent complete subset scoring. Its tie key reads membership in identity
// order, rather than deriving feasibility or ordering from `Table`.
pub(crate) fn exhaustive(items: &[Item], cap: Bytes, base: Bytes) -> Option<usize> {
    (0..1 << items.len())
        .filter_map(|kept| {
            let mut bytes = base;
            let mut bill = 0_u64;
            let mut omitted = 0;
            for (i, &item) in items.iter().enumerate() {
                omitted <<= 1;
                if kept & (1 << i) != 0 {
                    bytes += item.bytes;
                } else if item.fixed() {
                    return None;
                } else {
                    bill += item.saved.unwrap() + item.movement;
                    omitted |= 1;
                }
            }
            (bytes <= cap).then_some(((bill, omitted), kept))
        })
        .min()
        .map(|(_, kept)| kept)
}
