//! Restart immediately after a scalar golden overwrite, not at an arbitrary plastic tick.
fn replay(
    [u, v]: [i64; 2],
    schedule: &str,
    mut emit: impl FnMut(i64, Option<[i64; 2]>),
) -> Result<(), &'static str> {
    if !schedule.bytes().all(|op| matches!(op, b'G' | b'P')) {
        return Err("schedule must contain only G and P");
    }
    let mut state = [u, v, u.checked_add(v).ok_or("golden checkpoint overflow")?];
    emit(state[2], Some([u, v]));
    for op in schedule.bytes() {
        let [a, b, c] = state;
        let (left, right, checkpoint) = if op == b'G' {
            (b, c, Some([b, c]))
        } else {
            (a, b, None)
        };
        let next = left.checked_add(right).ok_or("signed word overflow")?;
        emit(next, checkpoint);
        state = [b, c, next];
    }
    Ok(())
}

pub(super) fn input(mut args: impl Iterator<Item = String>) -> Result<(), &'static str> {
    let usage = "expected signed i64 U V and a G/P schedule after the marked golden tick";
    let mut word = || args.next().and_then(|s| s.parse::<i64>().ok()).ok_or(usage);
    let pair = [word()?, word()?];
    let schedule = args.next().ok_or(usage)?;
    if args.next().is_some() {
        return Err(usage);
    }
    replay(pair, &schedule, |next, checkpoint| match checkpoint {
        Some([u, v]) => println!("G: {next}; restart pair {u} {v}"),
        None => println!("P: {next}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkpoint_replays_every_word_after_overwrite() {
        for schedule in ["G", "PG", "PPG", "PPGPGGGPPPG"] {
            let mut triplet = [177, -3, 8];
            let mut reference = Vec::new();
            for op in std::iter::once(b'G').chain(schedule.bytes()) {
                let [a, b, c] = triplet;
                let next = if op == b'P' { a + b } else { b + c };
                triplet = [b, c, next];
                reference.push((next, (op == b'G').then_some([b, c])));
            }
            let mut samples = Vec::new();
            replay([-3, 8], schedule, |x, cp| samples.push((x, cp))).unwrap();
            assert_eq!(samples, reference);
        }
        let mut checkpoints = Vec::new();
        replay([-3, 8], "PGPGPG", |_, cp| checkpoints.extend(cp)).unwrap();
        assert_eq!(checkpoints, [[-3, 8], [5, 5], [10, 10], [20, 20]]);
    }

    #[test]
    fn checkpoint_needs_the_mark_and_known_next_command() {
        let next = |[a, b, c]: [i64; 3], golden| if golden { b + c } else { a + b };
        let (s, t) = ([0, -3, 8], [1, -3, 8]);
        assert_eq!(next(s, true), next(t, true));
        assert_ne!(next(s, false), next(t, false));
        let last = |schedule| {
            let mut value = 0;
            replay([-3, 8], schedule, |x, _| value = x).unwrap();
            value
        };
        assert_ne!(last("G"), last("P"));
        assert!(replay([i64::MAX, 1], "", |_, _| {}).is_err());
        assert!(replay([0, i64::MAX], "G", |_, _| {}).is_err());
    }
}
