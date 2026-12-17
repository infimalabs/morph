//! Compare two keys for the same SQLite range workload. Requires the `sqlite3` CLI.
use morph::partition::Partition;
use std::error::Error;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::hint::black_box;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const TOTAL: u32 = 1 << 24;
const MASK: u32 = TOTAL - 1;

struct Codec {
    child_shift: [i32; 511],
    parent_shift: [i32; 511],
    first: [i32; 256],
    block_of: Vec<u16>,
    pair: Vec<u16>,
    ends: Vec<u64>,
    parent_start: [u32; 257],
}

fn shifts(golden: bool) -> [i32; 511] {
    std::array::from_fn(|i| {
        let d = i as i32 - 255;
        let b = 2 * d.abs();
        let k = (1..b)
            .step_by(2)
            .take_while(|&a| {
                if golden {
                    a * a - 3 * a * b + b * b > 0
                } else {
                    (b - a).pow(3) - a * a * b > 0
                }
            })
            .count() as i32;
        d.signum() * k
    })
}

impl Codec {
    fn new() -> Self {
        let child_shift = shifts(true);
        let parent_shift = shifts(false);
        let mut first = [0; 256];
        let mut size = [0u64; 256];
        for d in -255i32..=255 {
            let s = child_shift[(d + 255) as usize];
            for mean in (0.max(-d) + s)..=(255.min(255 - d) + s) {
                let mean = mean as usize;
                if size[mean] == 0 {
                    first[mean] = d;
                } else {
                    assert_eq!(d, first[mean] + size[mean] as i32);
                }
                size[mean] += 1;
            }
        }
        let mut block_of = vec![0; 65536];
        let mut pair = Vec::with_capacity(65536);
        let mut ends = Vec::with_capacity(65536);
        let mut parent_start = [0; 257];
        let mut end = 0;
        for (t, start) in parent_start.iter_mut().take(256).enumerate() {
            *start = end as u32;
            for d in -255i32..=255 {
                let c = t as i32 - parent_shift[(d + 255) as usize];
                let m = c + d;
                if let (Ok(m), Ok(c)) = (u8::try_from(m), u8::try_from(c)) {
                    let word = u16::from_be_bytes([m, c]);
                    block_of[word as usize] = pair.len() as u16;
                    pair.push(word);
                    end += size[m as usize];
                    ends.push(end);
                }
            }
        }
        assert_eq!(pair.len(), 65536);
        assert_eq!(end, u64::from(TOTAL));
        parent_start[256] = TOTAL;
        Self {
            child_shift,
            parent_shift,
            first,
            block_of,
            pair,
            ends,
            parent_start,
        }
    }

    fn parts(&self, raw: u32) -> (i32, usize, usize) {
        let [_, a, b, c] = raw.to_be_bytes();
        let d = i32::from(a) - i32::from(b);
        let m = i32::from(b) + self.child_shift[(d + 255) as usize];
        (d, m as usize, c as usize)
    }

    fn pack(&self, raw: u32, blocks: Partition<'_>) -> u32 {
        let (d, m, c) = self.parts(raw);
        let block = self.block_of[(m << 8) | c];
        blocks
            .rank((block as usize, (d - self.first[m]) as u64))
            .unwrap() as u32
    }

    fn unpack(&self, key: u32, blocks: Partition<'_>) -> Option<u32> {
        let (block, offset) = blocks.locate(u64::from(key))?;
        let [m, c] = self.pair[block].to_be_bytes();
        let d = self.first[m as usize] + offset as i32;
        let b = i32::from(m) - self.child_shift[(d + 255) as usize];
        Some(u32::from_be_bytes([0, (b + d) as u8, b as u8, c]))
    }

    fn summary(&self, raw: u32) -> usize {
        let (_, m, c) = self.parts(raw);
        (c as i32 + self.parent_shift[(m as i32 - c as i32 + 255) as usize]) as usize
    }

    fn check_boundaries(&self, blocks: Partition<'_>) {
        for block in 0..self.pair.len() {
            let r = blocks.range(block).unwrap();
            for key in [r.start as u32, r.end as u32 - 1] {
                let raw = self.unpack(key, blocks).unwrap();
                assert_eq!(self.pack(raw, blocks), key);
                let t = self.summary(raw);
                assert!((self.parent_start[t]..self.parent_start[t + 1]).contains(&key));
            }
        }
        for t in 0..256 {
            for key in [self.parent_start[t], self.parent_start[t + 1] - 1] {
                assert_eq!(self.summary(self.unpack(key, blocks).unwrap()), t);
            }
        }
        assert_eq!(self.unpack(TOTAL, blocks), None);
        assert_eq!(self.pack(0x7f81dc, blocks), 14_136_748);
        assert_eq!(self.pack(0xb4b4b4, blocks), 14_173_053);
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> io::Result<Self> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("morph-packed-{}-{stamp}", std::process::id()));
        fs::create_dir(&dir)?;
        Ok(Self(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sql(db: &Path, script: &str) -> Result<String, Box<dyn Error>> {
    let script_path = db.with_extension("sql");
    fs::write(&script_path, script)?;
    let out = Command::new("sqlite3")
        .args([
            "-init",
            "/dev/null",
            "-batch",
            "-bail",
            "-noheader",
            "-list",
        ])
        .arg(db)
        .stdin(File::open(script_path)?)
        .output()?;
    if !out.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&out.stderr).into_owned()).into());
    }
    Ok(String::from_utf8(out.stdout)?)
}

fn fixture(skewed: bool) -> Vec<u32> {
    let mut rows: Vec<_> = (0u32..8192)
        .map(|i| {
            let word = i.wrapping_mul(529_229).wrapping_add(17) & MASK;
            if skewed {
                0xb4b400 | (word >> 16)
            } else {
                word
            }
        })
        .collect();
    for i in 0..16 {
        rows.push(rows[i * 73]);
    }
    rows.extend([0, MASK, 0x7f81dc, 0xb4b4b4]);
    rows
}

fn run_layout(
    db: &Path,
    codec: &Codec,
    blocks: Partition<'_>,
    rows: &[u32],
    packed: bool,
) -> Result<u64, Box<dyn Error>> {
    let key = |raw| {
        if packed {
            codec.pack(raw, blocks)
        } else {
            ((codec.summary(raw) as u32) << 24) | raw
        }
    };
    let decode = |k| {
        if packed {
            codec.unpack(k, blocks).unwrap()
        } else {
            k & MASK
        }
    };
    let fence = |t| {
        if packed {
            u64::from(codec.parent_start[t])
        } else {
            (t as u64) << 24
        }
    };
    let start = Instant::now();
    let keys: Vec<_> = rows.iter().map(|&raw| key(black_box(raw))).collect();
    let encode_us = start.elapsed().as_micros();
    let (mut script, bytes, insert_us) = build_layout(db, &keys)?;
    let plans = verify_layout(db, codec, rows, &mut script, &key, &decode, &fence)?;

    // Materialize and consume the same four summary ranges 32 times. The clock
    // includes the CLI boundary and decoding; it is not single-seek latency.
    script.clear();
    for _ in 0..32 {
        for t in [0, 128, 180, 255] {
            writeln!(
                script,
                "SELECT k FROM samples WHERE k>={} AND k<{} ORDER BY k,id;",
                fence(t),
                fence(t + 1)
            )?;
        }
    }
    let start = Instant::now();
    let result = sql(db, &script)?;
    let checksum = result.lines().try_fold(0u64, |acc, s| {
        s.parse::<u32>().map(|k| acc + u64::from(decode(k)))
    })?;
    let read_us = start.elapsed().as_micros();
    let expected: u64 = rows
        .iter()
        .filter(|&&raw| [0, 128, 180, 255].contains(&codec.summary(raw)))
        .map(|&raw| u64::from(raw))
        .sum();
    assert_eq!(checksum, 32 * expected);
    println!(
        "{:<9} {bytes:>7} bytes, encode {encode_us:>4} us, insert batch {insert_us:>6} us, read batch {read_us:>6} us",
        if packed { "packed" } else { "clustered" }
    );
    print!("{plans}");
    Ok(bytes)
}

fn build_layout(db: &Path, keys: &[u32]) -> Result<(String, u64, u128), Box<dyn Error>> {
    let mut script = String::from(
        "PRAGMA page_size=4096; PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL;\n\
         CREATE TABLE samples(k INTEGER NOT NULL, id INTEGER NOT NULL, PRIMARY KEY(k,id)) WITHOUT ROWID;\n\
         BEGIN;\n",
    );
    for (id, k) in keys.iter().enumerate() {
        writeln!(script, "INSERT INTO samples VALUES({k},{id});")?;
    }
    script.push_str(
        "COMMIT;\nSELECT page_count*page_size FROM pragma_page_count(),pragma_page_size();\n",
    );
    let start = Instant::now();
    let build = sql(db, &script)?;
    let insert_us = start.elapsed().as_micros();
    let bytes: u64 = build.lines().last().unwrap().parse()?;
    assert_eq!(bytes, fs::metadata(db)?.len());
    Ok((script, bytes, insert_us))
}

fn verify_layout(
    db: &Path,
    codec: &Codec,
    rows: &[u32],
    script: &mut String,
    key: &impl Fn(u32) -> u32,
    decode: &impl Fn(u32) -> u32,
    fence: &impl Fn(usize) -> u64,
) -> Result<String, Box<dyn Error>> {
    // Fetch all buckets in their natural index order, including empty buckets.
    // Compare their decoded rows in the caller's common (mean, raw, id) order.
    script.clear();
    for t in 0..256 {
        writeln!(
            script,
            "SELECT {t},k,id FROM samples WHERE k>={} AND k<{} ORDER BY k,id;",
            fence(t),
            fence(t + 1)
        )?;
    }
    let output = sql(db, script)?;
    let mut hits = Vec::with_capacity(rows.len());
    let mut previous = None;
    for line in output.lines() {
        let mut f = line.split('|');
        let t: usize = f.next().unwrap().parse()?;
        let k: u32 = f.next().unwrap().parse()?;
        let id: usize = f.next().unwrap().parse()?;
        assert!(previous.is_none_or(|p| p < (t, k, id)));
        previous = Some((t, k, id));
        hits.push((t, decode(k), id));
    }
    hits.sort_unstable();
    let mut expected: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(id, &raw)| (codec.summary(raw), raw, id))
        .collect();
    expected.sort_unstable();
    assert_eq!(hits, expected);

    let exact = key(rows[0]);
    let condition = format!("k>={} AND k<{}", fence(180), fence(181));
    let plans = sql(
        db,
        &format!(
            "EXPLAIN QUERY PLAN SELECT k,id FROM samples WHERE {condition} ORDER BY k,id;\nEXPLAIN QUERY PLAN SELECT id FROM samples WHERE k={exact} ORDER BY id;\n"
        ),
    )?;
    assert_eq!(plans.matches("USING PRIMARY KEY").count(), 2);
    assert!(!plans.contains("TEMP B-TREE"));
    let exact_rows = sql(
        db,
        &format!("SELECT id FROM samples WHERE k={exact} ORDER BY id;"),
    )?;
    let got: Vec<usize> = exact_rows
        .lines()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let expected: Vec<_> = rows
        .iter()
        .enumerate()
        .filter_map(|(i, &raw)| (raw == rows[0]).then_some(i))
        .collect();
    assert_eq!(got, expected);
    assert!(got.len() >= 2);
    Ok(plans)
}

fn main() -> Result<(), Box<dyn Error>> {
    let dir = Scratch::new()?;
    let start = Instant::now();
    let codec = Codec::new();
    let setup_us = start.elapsed().as_micros();
    let blocks = Partition::from_ends(&codec.ends).unwrap();
    codec.check_boundaries(blocks);
    let heap = (codec.block_of.capacity() + codec.pair.capacity()) * size_of::<u16>()
        + codec.ends.capacity() * size_of::<u64>();
    println!(
        "common shift tables: {} bytes; packed caller extra: {} bytes; setup {setup_us} us",
        size_of_val(&codec.child_shift) + size_of_val(&codec.parent_shift),
        heap + size_of_val(&codec)
            - size_of_val(&codec.child_shift)
            - size_of_val(&codec.parent_shift)
    );
    for (name, skewed) in [("balanced", false), ("skewed", true)] {
        let rows = fixture(skewed);
        println!("{name}: {} records", rows.len());
        let ordinary = run_layout(&dir.0.join("ordinary.db"), &codec, blocks, &rows, false)?;
        let packed = run_layout(&dir.0.join("packed.db"), &codec, blocks, &rows, true)?;
        println!(
            "packed disk difference: {} bytes",
            ordinary as i64 - packed as i64
        );
        fs::remove_file(dir.0.join("ordinary.db"))?;
        fs::remove_file(dir.0.join("packed.db"))?;
    }
    Ok(())
}
