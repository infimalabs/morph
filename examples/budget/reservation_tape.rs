use super::{Block, Schedule, Tape};
use crate::serial::{END, ESC};

const MAX_BLOCKS: usize = 64;
const MAX_BULK: usize = 4096;

pub(super) fn demo(first: usize) -> Tape {
    // Seventeen locks beyond preview need a third byte. Eight visible
    // locks cost one more byte if sent anyway.
    const HIDDEN: usize = 17;
    const BLOCKS: usize = HIDDEN + u8::BITS as usize;
    const PERIOD: usize = 32;
    let blocks = (0..BLOCKS)
        .map(|i| Block {
            issue: if i == 0 { first } else { PERIOD * (i + 1) },
            distance: if i < HIDDEN { 2 } else { 1 },
        })
        .collect();
    Tape {
        public: Schedule {
            epoch: 17,
            preview: 1,
            chunk: 6,
            allowance: 512,
            blocks,
        },
        locks: (0..BLOCKS).map(|i| i >= HIDDEN).collect(),
        bulk: [END, ESC].repeat(6),
    }
}

pub(super) fn parse(input: &str) -> Result<Tape, &'static str> {
    let mut rows = input
        .lines()
        .map(|s| s.split('#').next().unwrap().trim())
        .filter(|s| !s.is_empty());
    let mut fields = rows.next().unwrap_or_default().split_whitespace();
    let [Some(epoch), Some(preview), Some(chunk), Some(budget), None] =
        std::array::from_fn(|_| fields.next())
    else {
        return Err("expected EPOCH PREVIEW CHUNK BUDGET");
    };
    let mut public = Schedule {
        epoch: epoch.parse().map_err(|_| "invalid epoch")?,
        preview: preview.parse().map_err(|_| "invalid preview")?,
        chunk: chunk.parse().map_err(|_| "invalid chunk")?,
        allowance: budget.parse().map_err(|_| "invalid budget")?,
        blocks: Vec::new(),
    };
    let mut bulk = Vec::new();
    for octet in rows.next().ok_or("missing bulk bytes")?.split_whitespace() {
        if bulk.len() == MAX_BULK {
            return Err("at most 4096 bulk bytes");
        }
        bulk.push(u8::from_str_radix(octet, 16).map_err(|_| "expected hexadecimal bulk bytes")?);
    }
    let mut locks = Vec::new();
    for row in rows {
        let mut words = row.split_whitespace();
        let [Some(at), Some(gap), Some(lock), None] = std::array::from_fn(|_| words.next()) else {
            return Err("expected ISSUE DISTANCE A|B");
        };
        let issue = usize::from(at.parse::<u16>().map_err(|_| "invalid issue tick")?);
        let distance = usize::from(gap.parse::<u8>().map_err(|_| "invalid lock distance")?);
        if distance == 0
            || public
                .blocks
                .last()
                .is_some_and(|b| b.issue + b.distance >= issue)
        {
            return Err("blocks must be disjoint with positive lock distance");
        }
        if locks.len() == MAX_BLOCKS {
            return Err("at most 64 blocks");
        }
        public.blocks.push(Block { issue, distance });
        locks.push(match lock {
            "A" => true,
            "B" => false,
            _ => return Err("unknown lock"),
        });
    }
    if locks.is_empty() {
        return Err("need a block");
    }
    Ok(Tape {
        public,
        locks,
        bulk,
    })
}
