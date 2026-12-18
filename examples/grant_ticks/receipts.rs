//! Offline audit of one sealed batch, not a second authority to pay.
use super::{Credit, Error, Share, command};
use std::io::Read;

type Result<T, E = Box<dyn Error>> = std::result::Result<T, E>;

// Out-of-band agreement: a version names one immutable, verified ordered tape.
struct Tape {
    version: u64,
    shares: Vec<Share>,
}

#[derive(Debug, Eq, PartialEq)]
struct Batch {
    id: u64,
    amounts: Vec<[u64; 2]>,
    closing: Credit,
}

struct Sealed {
    compact: Vec<u8>,
    literal: Vec<u8>,
    tape: Vec<u8>,
}

fn put<const N: usize>(dest: &mut Vec<u8>, fields: [u64; N]) {
    dest.extend(fields.into_iter().flat_map(u64::to_le_bytes));
}

// The only issuing path. Form both representations from the same bookings.
fn seal(id: u64, version: u64, opening: Credit, commands: &[(u64, [u64; 2])]) -> Result<Sealed> {
    let n = commands.len() as u64;
    let mut compact = Vec::new();
    let mut literal = Vec::new();
    let mut tape = Vec::new();
    put(&mut compact, [id, n, version, opening.bits()]);
    put(&mut literal, [id, n]);
    put(&mut tape, [version, n]);
    let mut credit = opening;
    for &(units, [a, b]) in commands {
        let share = Share::of(a, b).ok_or("two zero weights have no share")?;
        let (first, next) = credit.grant(units, share);
        credit = next;
        put(&mut literal, [first, units - first]);
        put(&mut compact, [units]);
        put(&mut tape, [a, b]);
    }
    put(&mut compact, [credit.bits()]);
    put(&mut literal, [credit.bits()]);
    Ok(Sealed {
        compact,
        literal,
        tape,
    })
}

fn word(source: &mut impl Read) -> Result<u64> {
    let mut bytes = [0; 8];
    source.read_exact(&mut bytes)?;
    Ok(u64::from_le_bytes(bytes))
}

fn end(source: &mut impl Read) -> Result<()> {
    if source.read(&mut [0])? != 0 {
        return Err("trailing batch bytes".into());
    }
    Ok(())
}

impl Tape {
    fn fetch(mut source: impl Read) -> Result<Self> {
        let version = word(&mut source)?;
        let mut shares = Vec::new();
        for _ in 0..word(&mut source)? {
            let share =
                Share::of(word(&mut source)?, word(&mut source)?).ok_or("invalid share tape")?;
            shares.push(share);
        }
        end(&mut source)?;
        Ok(Self { version, shares })
    }
}

// The caller selects the channel: a literal report needs no share tape.
fn receive(mut source: impl Read, tape: Option<&Tape>) -> Result<Batch> {
    let id = word(&mut source)?;
    let count = word(&mut source)?;
    let mut amounts = Vec::new();
    let expected = if let Some(tape) = tape {
        if word(&mut source)? != tape.version || count != tape.shares.len() as u64 {
            return Err("wrong share tape".into());
        }
        let mut scratch = Credit::from_bits(word(&mut source)?);
        for &share in &tape.shares {
            let units = word(&mut source)?;
            let (first, next) = scratch.grant(units, share);
            scratch = next;
            amounts.push([first, units - first]);
        }
        Some(scratch)
    } else {
        for _ in 0..count {
            amounts.push([word(&mut source)?, word(&mut source)?]);
        }
        None
    };
    let closing = Credit::from_bits(word(&mut source)?);
    end(&mut source)?;
    if expected.is_some_and(|credit| credit != closing) {
        return Err("closing credit mismatch".into());
    }
    Ok(Batch {
        id,
        amounts,
        closing,
    })
}

// One immutable (batch, ordinal) namespace. Never append a retransmission.
fn record(saved: &mut Option<Batch>, batch: Batch) -> Result<bool> {
    if let Some(previous) = saved {
        if previous != &batch {
            return Err("not the same sealed batch".into());
        }
        return Ok(false);
    }
    *saved = Some(batch);
    Ok(true)
}

pub(super) fn run(mut args: impl Iterator<Item = String>) -> Result<()> {
    let usage = "usage: grant_ticks --receipts BATCH VERSION UNITS@A:B ...";
    let id = args.next().ok_or(usage)?.parse()?;
    let version = args.next().ok_or(usage)?.parse()?;
    let commands = args.map(|arg| command(&arg)).collect::<Result<Vec<_>>>()?;
    if commands.is_empty() {
        return Err(usage.into());
    }
    let sealed = seal(id, version, Credit::EVEN, &commands)?;
    let tape = Tape::fetch(sealed.tape.as_slice())?;
    let mut saved = None;
    let report = || receive(sealed.compact.as_slice(), Some(&tape));
    assert!(record(&mut saved, report()?)?);
    assert!(!record(&mut saved, report()?)?);
    let batch = saved.unwrap();
    assert_eq!(batch, receive(sealed.literal.as_slice(), None)?);
    for (i, [a, b]) in batch.amounts.iter().enumerate() {
        println!("batch {} ordinal {i}: A={a} B={b}", batch.id);
    }
    println!("closing={} duplicate ignored", batch.closing.bits());
    println!(
        "compact {} bytes, {} scratch grants; tape {} bytes, {} weight conversions on fetch; literal {} bytes, no grants",
        sealed.compact.len(),
        batch.amounts.len(),
        sealed.tape.len(),
        tape.shares.len(),
        sealed.literal.len()
    );
    println!(
        "compact {:02x?}\ntape {:02x?}\nliteral {:02x?}",
        sealed.compact, sealed.tape, sealed.literal
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipts_preserve_zero_ordinals_and_split_delivery() {
        let opening = Credit::from_bits(u64::MAX);
        for weights in [[[1, 1]; 4], [[1, 2], [1, 0], [0, 1], [2, 1]]] {
            let units = [7, 0, 1, u64::MAX];
            let commands = std::array::from_fn::<_, 4, _>(|i| (units[i], weights[i]));
            let sealed = seal(9, 3, opening, &commands).unwrap();
            let tape = Tape::fetch(sealed.tape.as_slice()).unwrap();
            let mut credit = opening;
            let mut expected = Vec::new();
            for (amount, [a, b]) in commands {
                let (paid, next) = credit.grant(amount, Share::of(a, b).unwrap());
                expected.push([paid, amount - paid]);
                credit = next;
            }
            let mut saved = None;
            for (wire, shares) in [(&sealed.compact, Some(&tape)), (&sealed.literal, None)] {
                for cut in 0..=wire.len() {
                    let (head, tail) = wire.split_at(cut);
                    let batch = receive(head.chain(tail), shares).unwrap();
                    let first = saved.is_none();
                    assert_eq!(record(&mut saved, batch).unwrap(), first);
                    if !tail.is_empty() {
                        assert!(receive(head, shares).is_err());
                    }
                }
            }
            assert_eq!(
                saved,
                Some(Batch {
                    id: 9,
                    amounts: expected,
                    closing: credit
                })
            );
            assert_eq!(
                (
                    sealed.compact.len(),
                    sealed.tape.len(),
                    sealed.literal.len()
                ),
                (72, 80, 88)
            );
        }
    }

    #[test]
    fn receipts_require_the_ordered_tape_not_just_the_closing_word() {
        let first = seal(7, 1, Credit::EVEN, &[(1, [1, 3]), (1, [3, 1])]).unwrap();
        let second = seal(7, 2, Credit::EVEN, &[(1, [3, 1]), (1, [1, 3])]).unwrap();
        let a = Tape::fetch(first.tape.as_slice()).unwrap();
        let b = Tape::fetch(second.tape.as_slice()).unwrap();
        assert!(receive(first.compact.as_slice(), Some(&b)).is_err());
        let x = receive(first.compact.as_slice(), Some(&a)).unwrap();
        let y = receive(second.compact.as_slice(), Some(&b)).unwrap();
        assert_eq!((x.closing, y.closing), (Credit::EVEN, Credit::EVEN));
        assert_eq!(x.amounts, [[0, 1], [1, 0]]);
        assert_eq!(y.amounts, [[1, 0], [0, 1]]);
        assert!(record(&mut Some(x), y).is_err());
    }
}
