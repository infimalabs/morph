//! A one-handoff file host. An extent maps a run of record ranks to a byte slice in a file.
use morph::split::{GOLDEN, IntegerWeights};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

const N: usize = 96;
const INDEX: usize = 10;
const MAP: usize = 11;

// Exclusive rank end, logical owner, physical file, byte offset of first record.
type Extent = [u64; 4];

#[derive(Default, Debug)]
struct Bill {
    // Payload and metadata, respectively. Successful Rust file API requests, not device I/O.
    read: [usize; 2],
    written: [usize; 2],
    opens: usize,
    seeks: usize,
    reads: usize,
    writes: usize,
}
impl Bill {
    fn create(&mut self, dir: &Path, id: usize) -> io::Result<File> {
        let f = File::create(dir.join(id.to_string()))?;
        self.opens += 1;
        Ok(f)
    }
    fn put(&mut self, f: &mut File, bytes: &[u8], meta: bool) -> io::Result<()> {
        f.write_all(bytes)?;
        self.written[usize::from(meta)] += bytes.len();
        self.writes += 1;
        Ok(())
    }
    fn get(&mut self, dir: &Path, id: usize, offset: u64, len: usize) -> io::Result<Vec<u8>> {
        let mut f = File::open(dir.join(id.to_string()))?;
        self.opens += 1;
        if offset != 0 {
            f.seek(SeekFrom::Start(offset))?;
            self.seeks += 1;
        }
        let mut bytes = vec![0; len];
        f.read_exact(&mut bytes)?;
        self.read[usize::from(id >= INDEX)] += len;
        self.reads += 1;
        Ok(bytes)
    }
    fn words(&mut self, dir: &Path, id: usize, values: &[u64]) -> io::Result<()> {
        let bytes: Vec<_> = values.iter().flat_map(|n| n.to_le_bytes()).collect();
        let mut f = self.create(dir, id)?;
        self.put(&mut f, &bytes, true)
    }
    fn load(&mut self, dir: &Path, id: usize) -> io::Result<Vec<u64>> {
        let size = fs::metadata(dir.join(id.to_string()))?.len() as usize;
        let bytes = self.get(dir, id, 0, size)?;
        Ok(bytes
            .chunks_exact(8)
            .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
            .collect())
    }
    fn map(&mut self, dir: &Path) -> io::Result<Vec<Extent>> {
        Ok(self
            .load(dir, MAP)?
            .chunks_exact(4)
            .map(|row| row.try_into().unwrap())
            .collect())
    }
}

// The oracle's rank is the record ID in this frozen tape. Include it in the payload so a
// mistaken address cannot pass verification merely because two trace rows have equal text.
fn record(id: usize, line: &str, copies: usize) -> Vec<u8> {
    let mut bytes = (id as u64).to_le_bytes().to_vec();
    for _ in 0..copies {
        bytes.extend_from_slice(line.as_bytes());
    }
    bytes
}
fn rows() -> impl Iterator<Item = String> {
    (0..N).map(|rank| format!("{rank} {}", "record".repeat(1 + rank % 9)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Arm {
    Rebuild,
    Patch,
    Indirect,
}

fn start(dir: &Path, arm: Arm, cut: u64, copies: usize, bill: &mut Bill) -> io::Result<()> {
    let mut file = bill.create(dir, 0)?;
    let mut pos = vec![0u64];
    for (id, row) in rows().enumerate() {
        if id == cut as usize && arm != Arm::Indirect {
            file = bill.create(dir, 1)?;
        }
        let bytes = record(id, &row, copies);
        bill.put(&mut file, &bytes, false)?;
        pos.push(pos[id] + bytes.len() as u64);
    }
    let second = if arm == Arm::Indirect {
        [N as u64, 1, 0, pos[cut as usize]]
    } else {
        [N as u64, 1, 1, 0]
    };
    bill.words(dir, INDEX, &pos)?;
    bill.words(dir, MAP, &[[cut, 0, 0, 0], second].concat())
}

fn handoff(dir: &Path, arm: Arm, ends: &[u64], bill: &mut Bill) -> io::Result<()> {
    let old = bill.map(dir)?;
    if old.iter().map(|e| e[0]).eq(ends.iter().copied()) {
        return Ok(());
    }
    let pos = bill.load(dir, INDEX)?;
    let at = |rank: u64| pos[rank as usize];
    let mut next = Vec::<Extent>::new();
    let mut start = 0;
    for (owner, &end) in ends.iter().enumerate() {
        let id = owner + 2; // fresh shard; old files 0 and 1 remain until the map is replaced
        let mut fresh = None;
        let mut tail = 0;
        let mut old_start = 0;
        for &[old_end, old_owner, file, base] in &old {
            let (lo, hi) = (start.max(old_start), end.min(old_end));
            if lo < hi {
                let offset = base + (at(lo) - at(old_start));
                let len = at(hi) - at(lo);
                if arm == Arm::Rebuild || (arm == Arm::Patch && old_owner != owner as u64) {
                    if fresh.is_none() {
                        fresh = Some(bill.create(dir, id)?);
                    }
                    let bytes = bill.get(dir, file as usize, offset, len as usize)?;
                    bill.put(fresh.as_mut().unwrap(), &bytes, false)?;
                    next.push([hi, owner as u64, id as u64, tail]);
                    tail += len;
                } else {
                    next.push([hi, owner as u64, file, offset]);
                }
            }
            old_start = old_end;
        }
        start = end;
    }
    bill.words(dir, MAP, next.as_flattened())?;
    if arm == Arm::Rebuild {
        for id in [0, 1] {
            fs::remove_file(dir.join(id.to_string()))?;
        }
    }
    Ok(())
}

fn trial(dir: &Path, arm: Arm, old: u64, ends: &[u64], copies: usize) -> io::Result<()> {
    let mut startup = Bill::default();
    start(dir, arm, old, copies, &mut startup)?;
    let mut change = Bill::default();
    handoff(dir, arm, ends, &mut change)?;
    // No map, file handle, offsets or source payload carried into the verifier.
    let mut verify = Bill::default();
    let map = verify.map(dir)?;
    let pos = verify.load(dir, INDEX)?;
    let (mut moved, mut total) = (0, 0);
    for (id, row) in rows().enumerate() {
        let rank = id as u64;
        let owner = ends.iter().position(|&end| rank < end).unwrap();
        let cell = map.partition_point(|e| e[0] <= rank);
        let [_, found, file, base] = map[cell];
        assert_eq!(found, owner as u64);
        let first = if cell == 0 {
            0
        } else {
            map[cell - 1][0] as usize
        };
        let expected = record(id, &row, copies);
        let got = verify.get(
            dir,
            file as usize,
            base + (pos[id] - pos[first]),
            (pos[id + 1] - pos[id]) as usize,
        )?;
        assert_eq!(got, expected);
        total += got.len();
        if owner != usize::from(rank >= old) {
            moved += got.len();
        }
    }
    // Reopen B's saved final local address by its GLOBAL rank, not its stale local offset.
    let saved_b_offset = N as u64 - old - 1;
    let last_rank = old + saved_b_offset;
    assert_eq!(
        map[map.partition_point(|e| e[0] <= last_rank)][1],
        (ends.len() - 1) as u64
    );
    let rewritten = match arm {
        Arm::Rebuild if ends.len() == 3 => total,
        Arm::Patch => moved,
        _ => 0,
    };
    assert_eq!(startup.written[0], total);
    assert_eq!([change.read[0], change.written[0]], [rewritten; 2]);
    assert_eq!(verify.read[0], total);
    let index_bytes = 8 * (N + 1);
    let old_map_bytes = 2 * 32;
    assert_eq!(startup.written[1], index_bytes + old_map_bytes);
    let expected_meta = if ends.len() == 2 {
        [old_map_bytes, 0]
    } else {
        [old_map_bytes + index_bytes, 32 * map.len()]
    };
    assert_eq!([change.read[1], change.written[1]], expected_meta);
    let unchanged = rewritten.saturating_sub(moved);
    println!(
        "{arm:?} copies={copies} ends={ends:?} changed payload={moved} unchanged rewritten={unchanged}\n  startup {startup:?}\n  handoff {change:?}\n  reopen {verify:?}"
    );
    Ok(())
}

pub(super) fn run() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("morph-handoff-{}", std::process::id()));
    let old = IntegerWeights::of(&GOLDEN)
        .unwrap()
        .ends(N as u64)
        .next()
        .unwrap();
    let local = old
        + IntegerWeights::of(&[1, 1])
            .unwrap()
            .ends(N as u64 - old)
            .next()
            .unwrap();
    let fresh: Vec<_> = IntegerWeights::of(&[2, 2, 1])
        .unwrap()
        .ends(N as u64)
        .collect();
    for ends in [&[old, N as u64][..], &[old, local, N as u64], &fresh] {
        for copies in [1, 64] {
            for arm in [Arm::Rebuild, Arm::Patch, Arm::Indirect] {
                fs::create_dir(&dir)?; // never touch a pre-existing directory
                let result = trial(&dir, arm, old, ends, copies);
                let cleanup = fs::remove_dir_all(&dir);
                result?;
                cleanup?;
            }
        }
    }
    Ok(())
}
