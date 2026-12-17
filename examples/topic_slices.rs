//! Replay a host's ordered `seat: arrival ...` map against `id<TAB>title`
//! records on stdin. Each seat holds its direct members, not its descendants.
//! CORE.RECIPE.NAVIGATE: use frozen host records and their seat map, not a
//! live database. Build separate [`Partition`]s for titles and title bytes.
//! Save the source/map identity and unit alongside each `(cell, offset)`.
//! Check those tags before calling [`Partition::rank`] to restore an address.
use std::error::Error;
use std::io::{self, BufRead};

use morph::partition::Partition;

#[path = "topic_slices/saved.rs"]
mod saved;
use saved::{Address, Snapshot, Unit};

#[path = "topic_slices/seek.rs"]
mod seek;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected seat map path")?;
    let map = std::fs::read_to_string(path)?;
    let arrivals = io::stdin().lock().lines().collect::<io::Result<Vec<_>>>()?;
    let mut paths = Vec::new();
    let mut records = Vec::new();
    let mut seat_ends = Vec::new();
    let mut title_ends = Vec::new();
    let mut bytes = 0_u64;
    for line in map.lines() {
        let (seat, members) = line.split_once(':').ok_or("expected seat: members")?;
        paths.push(seat);
        for member in members.split_whitespace() {
            let position = member.parse::<usize>()?;
            let source = arrivals.get(position).ok_or("missing source record")?;
            let (id, title) = source.split_once('\t').ok_or("expected id<TAB>title")?;
            records.push((id, title));
            bytes = bytes
                .checked_add(title.len() as u64)
                .ok_or("title bytes overflow")?;
            title_ends.push(bytes);
        }
        seat_ends.push(records.len() as u64);
    }
    let seats = Partition::from_ends(&seat_ends).unwrap(); // measured in titles
    let text = Partition::from_ends(&title_ends).unwrap(); // measured in bytes
    let budget = text.total() / 2;
    let fit = text.prefix_len(budget);
    let used = |n: usize| n.checked_sub(1).map_or(0, |last| title_ends[last]);
    let half = records.len() / 2;
    println!(
        "{} retained titles, {} direct seats, {bytes} title bytes",
        seats.total(),
        paths.len()
    );
    println!("half by count: {half} titles, {} bytes", used(half));
    println!(
        "half-byte budget {budget}: {fit} whole titles, {} bytes",
        used(fit)
    );

    if let Some((record, local)) = text.locate(budget) {
        let (seat, member) = seats.locate(record as u64).unwrap();
        println!(
            "byte {budget}: seat {}, {} + {local} title bytes",
            paths[seat], records[record].0
        );
        let (source, _) = arrivals
            .last()
            .unwrap()
            .split_once('\t')
            .ok_or("missing source id")?;
        let snapshot = Snapshot::new(source, &map);
        let title = Address::new(snapshot, Unit::Title, seat, member);
        let byte = Address::new(snapshot, Unit::Byte, record, local);
        assert_eq!(
            title.replay(snapshot, Unit::Title, seats),
            Some(record as u64)
        );
        assert_eq!(byte.replay(snapshot, Unit::Byte, text), Some(budget));
        assert_eq!(title.replay(snapshot, Unit::Byte, text), None);
        assert_eq!(
            byte.replay(Snapshot::new(source, ""), Unit::Byte, text),
            None
        );
        assert_eq!(
            byte.replay(Snapshot::new("other revision", &map), Unit::Byte, text),
            None
        );

        // Control: subtract original widths in order, without consulting an index.
        let mut remaining = budget;
        let direct = records.iter().enumerate().find_map(|(index, &(_, title))| {
            if remaining < title.len() as u64 {
                return Some((index, remaining));
            }
            remaining -= title.len() as u64;
            None
        });
        assert_eq!(direct, Some((fit, local)));
    }
    if std::env::args_os().nth(2).as_deref() == Some(std::ffi::OsStr::new("--time-seeks")) {
        let widths: Vec<_> = records
            .iter()
            .map(|(_, title)| title.len() as u64)
            .collect();
        seek::run(&widths);
    }
    Ok(())
}
