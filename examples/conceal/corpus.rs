//! The cache is input, never an implicit download. Admit the frozen corpus before scoring.
use super::cache::{manifest::arctic, sha256::digest};
use std::{fmt::Write, fs, path::Path};

pub(super) const RATE: usize = 16_000;

#[derive(Clone, Copy, PartialEq)]
enum Phone {
    Pause,
    Voiced,
    Consonant,
    Other,
}

pub(super) struct Clip {
    pub utt: usize,
    pub samples: Vec<i16>,
    phones: Vec<(usize, Phone)>, // exclusive end in PCM samples
}

impl Clip {
    pub(super) fn group(&self, first: usize, end: usize) -> usize {
        let mut left = 0;
        let mut prev = Phone::Pause;
        let mut continuation = false;
        for &(right, phone) in &self.phones {
            if left >= end {
                break;
            }
            if phone == Phone::Consonant && first <= left && prev != Phone::Pause {
                return 1;
            }
            continuation |= phone == Phone::Voiced && left + RATE / 200 <= first && end <= right;
            left = right;
            prev = phone;
        }
        if continuation { 0 } else { 2 }
    }
}

fn labels(bytes: &[u8]) -> Result<Vec<(usize, Phone)>, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    text.lines()
        .map(str::trim)
        .filter(|&l| !l.is_empty() && l != "#")
        .map(|l| {
            let mut fields = l.split_ascii_whitespace();
            let time = fields
                .next()
                .and_then(|s| s.parse::<f64>().ok())
                .ok_or("invalid label time")?;
            let phone = match fields.nth(1).ok_or("missing phone")? {
                "pau" => Phone::Pause,
                "aa" | "ae" | "ah" | "ao" | "aw" | "ax" | "ay" | "eh" | "er" | "ey" | "ih"
                | "iy" | "ow" | "oy" | "uh" | "uw" | "l" | "m" | "n" | "ng" | "r" | "w" | "y" => {
                    Phone::Voiced
                }
                "b" | "ch" | "d" | "dh" | "f" | "g" | "hh" | "jh" | "k" | "p" | "s" | "sh"
                | "t" | "th" | "v" | "z" | "zh" => Phone::Consonant,
                _ => Phone::Other,
            };
            Ok(((time * RATE as f64).round_ties_even() as usize, phone))
        })
        .collect()
}

fn samples(wav: &[u8]) -> Result<Vec<i16>, &'static str> {
    if wav.get(..4) != Some(b"RIFF") || wav.get(8..12) != Some(b"WAVE") {
        return Err("not RIFF/WAVE");
    }
    let mut chunks = &wav[12..];
    let mut pcm = false;
    while chunks.len() >= 8 {
        let n = u32::from_le_bytes(chunks[4..8].try_into().unwrap()) as usize;
        let data = chunks[8..].get(..n).ok_or("truncated WAV chunk")?;
        match &chunks[..4] {
            b"fmt " => {
                pcm = data.len() >= 16
                    && data[..4] == [1, 0, 1, 0]
                    && data[4..8] == (RATE as u32).to_le_bytes()
                    && data[14..16] == [16, 0];
                if !pcm {
                    return Err("expected mono 16 kHz signed 16-bit PCM");
                }
            }
            b"data" if pcm && n.is_multiple_of(2) => {
                return Ok(data
                    .chunks_exact(2)
                    .map(|b| i16::from_le_bytes([b[0], b[1]]))
                    .collect());
            }
            _ => {}
        }
        chunks = chunks[8 + n..]
            .get(n % 2..)
            .ok_or("missing WAV chunk padding")?;
    }
    Err("missing PCM data")
}

fn quote(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "'\\''"))
}

pub(super) fn load(cache: &Path, expected: &str) -> Result<Vec<Clip>, String> {
    let mut files = Vec::new();
    let mut missing = String::new();
    for (utt, pair) in arctic() {
        let [wave, labels] = pair.map(|object| {
            let path = cache.join(object.file);
            if !path
                .try_exists()
                .map_err(|e| format!("{}: {e}", path.display()))?
            {
                writeln!(
                    missing,
                    "curl --fail --location --output {} '{}'",
                    quote(&path),
                    object.url
                )
                .unwrap();
            }
            Ok::<_, String>(path)
        });
        files.push((utt, [wave?, labels?]));
    }
    if !missing.is_empty() {
        return Err(format!(
            "incomplete corpus; fetch the missing files explicitly:\nmkdir -p -- {}\n{missing}",
            quote(cache)
        ));
    }
    let mut digests = Vec::with_capacity(files.len() * 64);
    let mut clips = Vec::with_capacity(files.len());
    for (utt, [wav, lab]) in files {
        let read = |path: &Path| fs::read(path).map_err(|e| format!("{}: {e}", path.display()));
        let wave = read(&wav)?;
        let labels_bytes = read(&lab)?;
        digests.extend_from_slice(&digest(&wave));
        digests.extend_from_slice(&digest(&labels_bytes));
        clips.push(Clip {
            utt,
            samples: samples(&wave).map_err(|e| format!("{}: {e}", wav.display()))?,
            phones: labels(&labels_bytes).map_err(|e| format!("{}: {e}", lab.display()))?,
        });
    }
    let mut actual = String::with_capacity(64);
    for b in digest(&digests) {
        write!(actual, "{b:02x}").unwrap();
    }
    if actual != expected {
        return Err(format!(
            "corpus digest mismatch: expected {expected}, got {actual}"
        ));
    }
    Ok(clips)
}
