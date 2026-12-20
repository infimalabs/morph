use morph_control::retention::{Entry, Refusal, Selection, Slot, prepare};

pub(crate) const SEARCH: usize = 4096;

#[derive(Debug)]
pub(crate) struct Pick {
    pub keep: Kept,
    slots: usize,
    work: usize,
}

#[derive(Debug)]
pub(crate) enum Kept {
    All,
    Flags(Vec<bool>),
}

impl Kept {
    pub(crate) fn at(&self, index: usize) -> bool {
        match self {
            Self::All => true,
            Self::Flags(flags) => flags[index],
        }
    }
}

impl Pick {
    pub(crate) fn report(&self, label: &str, entries: usize) {
        let (scans, flags) = match &self.keep {
            Kept::All => (1, 0),
            Kept::Flags(flags) => (3 + usize::from(self.slots != 0), flags.len()),
        };
        println!(
            "{label}: entries {entries}, planner scans {scans}, scratch {} bytes, work {}",
            self.slots * size_of::<Slot>() + flags * size_of::<bool>(),
            self.work
        );
    }
}

pub(crate) fn priced(
    items: &[Entry],
    cap: usize,
    base: usize,
    budget: usize,
) -> Result<Pick, Refusal> {
    let prepared = prepare(items, cap, base)?;
    let (slots, flags) = prepared.storage();
    // An all-fit directory needs no planning allocation.
    let mut scratch = vec![Slot::default(); slots];
    let mut output = vec![false; flags];
    let (keep, work) = match prepared.solve(&mut scratch, &mut output, budget)? {
        Selection::All => (Kept::All, 0),
        Selection::Chosen { work, .. } => (Kept::Flags(output), work),
    };
    Ok(Pick { keep, slots, work })
}
