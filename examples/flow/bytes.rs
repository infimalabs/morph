use super::{Credit, Share, grant};
use std::collections::VecDeque;
use std::error::Error;

pub(super) fn compare(input: &[u8]) -> Result<(), Box<dyn Error>> {
    let lines = || input.split_inclusive(|b| *b == b'\n');
    let n = lines().count();
    if n == 0 {
        return Err("need a nonempty file".into());
    }
    let longest = lines().map(<[u8]>::len).max().unwrap();
    let capacity = (input.len() / n / 2).max(1); // whole bytes per tick, at most mean line length
    let units = capacity * n;
    let line_rate = Share::of(units as u64, (input.len() - units) as u64).unwrap();
    println!(
        "file: {n} lines, {} bytes, longest {longest}; receiver {capacity} bytes/tick",
        input.len()
    );
    for by_byte in [false, true] {
        let mut source = lines().peekable();
        let mut queue: VecDeque<&[u8]> = VecDeque::new();
        let mut c = Credit::EVEN;
        let (mut sent, mut received, mut tick, mut before, mut after) = (0, 0, 0, 0, 0);
        while received < input.len() {
            tick += 1;
            let mut tokens = if by_byte {
                usize::MAX
            } else {
                grant(&mut c, 1, line_rate) as usize
            };
            while tokens != 0
                && let Some(&line) = source.peek()
            {
                if by_byte && sent + line.len() > tick * capacity {
                    break;
                }
                sent += line.len();
                queue.push_back(source.next().unwrap());
                tokens -= 1;
            }
            before = before.max(sent - received);
            let mut left = capacity;
            while left != 0
                && let Some(line) = queue.front_mut()
            {
                let take = left.min(line.len());
                let (chunk, rest) = line.split_at(take);
                assert_eq!(chunk, &input[received..received + take]);
                received += take;
                left -= take;
                *line = rest;
                if rest.is_empty() {
                    queue.pop_front();
                }
            }
            after = after.max(sent - received);
            if by_byte {
                assert!(sent - received < longest);
            }
        }
        let label = if by_byte { "byte-paced" } else { "line-paced" };
        println!(
            "{label}: peak bytes before/after {before}/{after}, all {received} bytes verified in order by tick {tick}"
        );
    }
    Ok(())
}
