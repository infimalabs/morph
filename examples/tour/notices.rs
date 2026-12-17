//! Deliver completed verdicts together; never delay a failure or the final report.
use super::{Artifacts, CHECKS, Item, balance::Balance, trial, verdicts};
use std::fmt::{Arguments, Write};
use std::io::{self, Write as _};

// Instrument contract: one progress notification costs eight figure-verdict ticks.
// This is a stated price, not a measurement of human attention or OS overhead.
pub(super) const PRICE: u128 = 8;

#[derive(Default)]
pub(super) struct Notices {
    backlog: Backlog,
    weights: Vec<usize>,
    lines: String,
}

#[derive(Default)]
struct Backlog {
    debt: Balance,
    figures: usize,
}

impl Backlog {
    /// Already pending figures age one tick. The just-completed figures do not.
    fn arrive(&mut self, figures: usize) -> u128 {
        let stale = self.figures;
        self.debt.observe(stale as i128);
        self.figures += figures;
        stale as u128
    }
}

impl Notices {
    pub(super) fn verdict(
        &mut self,
        line: Arguments<'_>,
        figures: usize,
        urgent: bool,
    ) -> io::Result<()> {
        self.backlog.arrive(figures);
        self.weights.push(figures);
        writeln!(self.lines, "{line}").unwrap();
        if urgent || trial::Schedule::Priced.due(self.weights.len(), &self.backlog.debt, PRICE) {
            self.flush()?;
        }
        Ok(())
    }

    pub(super) fn flush(&mut self) -> io::Result<()> {
        if self.weights.is_empty() {
            return Ok(());
        }
        let mut out = io::stdout().lock();
        write!(out, "@notice {PRICE}")?;
        for weight in &self.weights {
            write!(out, " {weight}")?;
        }
        writeln!(out)?;
        out.write_all(self.lines.as_bytes())?;
        out.flush()?;
        self.backlog = Backlog::default();
        self.weights.clear();
        self.lines.clear();
        Ok(())
    }
}

/// Replay only reporting. Observe every real verdict once in the ordinary menu order.
pub(super) fn price_grid(items: &[Item]) -> Result<(), Box<dyn std::error::Error>> {
    let artifacts = Artifacts::new()?;
    let mut outcomes = Vec::with_capacity(items.len());
    for item in items {
        let check = CHECKS
            .iter()
            .find(|c| c.command == item.key)
            .ok_or("missing check")?;
        match verdicts(&artifacts, item, Some(check), &[]) {
            Ok((entries, mismatches, details)) => {
                if mismatches != 0 {
                    eprintln!("MISMATCH {}: {details}", item.label());
                }
                outcomes.push((entries, mismatches != 0));
            }
            Err(reason) => {
                eprintln!("{reason}");
                outcomes.push((0, true));
            }
        }
    }
    trial::compare(
        &[1, 8, 64],
        (1..=items.len()).filter_map(std::num::NonZeroUsize::new),
        "figure-verdict ticks",
        std::num::NonZeroU128::MIN,
        0,
        |price, schedule| {
            let mut last = 0;
            let (mut backlog, mut stale, mut sends) = (Backlog::default(), 0, 0);
            for (i, &(figures, urgent)) in outcomes.iter().enumerate() {
                stale += backlog.arrive(figures);
                let boundary = i + 1;
                if urgent
                    || boundary == outcomes.len()
                    || schedule.due(boundary - last, &backlog.debt, price.into())
                {
                    sends += 1;
                    last = boundary;
                    backlog = Backlog::default();
                }
            }
            trial::bill(stale, sends, price.into())
        },
    );
    if outcomes.iter().any(|&(_, failed)| failed) {
        return Err("tour did not reproduce every verdict".into());
    }
    Ok(())
}

pub(super) fn deliver(
    relay: &mut Option<Notices>,
    line: Arguments<'_>,
    figures: usize,
    urgent: bool,
) -> io::Result<()> {
    if let Some(relay) = relay {
        relay.verdict(line, figures, urgent)
    } else {
        println!("{line}");
        Ok(())
    }
}
