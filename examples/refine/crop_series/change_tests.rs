use super::*;

fn total(r: &Trial) -> usize {
    r.link.bill.bytes.iter().sum()
}

#[test]
fn crop_change_accounts_for_comparison_and_real_link_occupancy() -> Fallible<()> {
    let old = fixture();
    let mut new = old;
    new[N - 1] = 1;
    let run = |policy| trial([&old, &new], CHANGE, &workload(true), policy, false);
    let keep = run(Policy::Certify)?;
    let drop = run(Policy::Drop)?;
    let raw = run(Policy::Raw)?;
    for r in [&keep, &drop, &raw] {
        assert!(r.outcomes.iter().all(|o| o.answer == Some(false)));
    }
    assert_eq!((keep.change.compared, keep.change.carried), (N, AREA));
    assert_eq!((keep.change.lifted, keep.change.ready), (1, Some(14)));
    assert_eq!((keep.outcomes[1].at, drop.outcomes[1].at), (14, 16));
    // Two 137-byte summaries, each with two escaped sums and a terminator.
    // The map has only its top bit clear. Tile zero has no stuffed pixels.
    assert_eq!(keep.change.metadata, CERT + 1);
    assert_eq!(keep.link.bill.bytes, [280 + CERT + 1, 11, 75]);
    assert_eq!((keep.link.bill.turns, keep.link.free), (10, 14));
    assert_eq!((drop.link.bill.turns, drop.link.free), (12, 16));
    assert!(total(&keep) < total(&drop) && total(&keep) < total(&raw));
    Ok(())
}

#[test]
fn crop_change_hidden_swap_requires_new_bytes_and_raw_wins() -> Fallible<()> {
    let old = fixture();
    let mut new = old;
    new.swap(7 * W + SIDE, SIDE);
    assert_eq!(summary(&old, OLD), summary(&new, OLD));
    let run = |policy| trial([&old, &new], CHANGE, &workload(false), policy, false);
    let keep = run(Policy::Certify)?;
    let raw = run(Policy::Raw)?;
    let drop = run(Policy::Drop)?;
    assert_eq!((keep.change.lifted, keep.link.bill.frames), (0, [3, 2, 2]));
    assert_eq!(keep.outcomes[0].answer, Some(true));
    assert_eq!(keep.outcomes[1].answer, None);
    assert_eq!(keep.link.free, 17);
    for run in [&raw, &drop] {
        assert_eq!(run.outcomes[1].answer, Some(false));
        assert_eq!(run.outcomes[0].answer, Some(true));
    }
    assert!(total(&raw) < total(&drop) && total(&drop) < total(&keep));
    let mut relaxed = workload(false);
    relaxed[1].query.deadline = 17;
    let bought = trial([&old, &new], CHANGE, &relaxed, Policy::Certify, false)?;
    assert_eq!(bought.outcomes[1].answer, Some(false));
    Ok(())
}

#[test]
fn crop_change_keeps_the_original_expiry_and_query_grant() -> Fallible<()> {
    let image = fixture();
    let pair = [&image, &image];
    let run = |release, deadline, rights| {
        let mut tape = workload(false);
        tape[1].release = release;
        tape[1].query.deadline = deadline;
        tape[1].query.rights = rights;
        Ok::<_, Box<dyn Error>>(
            trial(pair, CHANGE, &tape, Policy::Certify, false)?
                .outcomes
                .remove(1),
        )
    };
    assert_eq!(run(10, 13, GRANT)?.stop, Stop::InFlight);
    assert_eq!(run(10, 14, GRANT)?.answer, Some(true));
    assert_eq!(run(14, 14, 0)?.stop, Stop::Denied);
    assert_eq!(run(15, 15, GRANT)?.answer, None);
    assert_eq!(run(15, 18, GRANT)?.at, 18);
    assert!(trial(pair, CHANGE - 1, &workload(false), Policy::Certify, false).is_err());
    Ok(())
}

#[test]
fn crop_change_requires_authorized_source_and_both_captures() -> Fallible<()> {
    let image = fixture();
    let body = certificate(&image, &image);
    let receive = |body: &[u8], authorized| -> Fallible<Option<bool>> {
        let mut link = Link::default();
        let mut old = View::new(source(&image, OLD), Arm::Cache, &mut link)?;
        let [first, mut next] = workload(false);
        let masks = first.query.rect.masks();
        let access = (GRANT, GRANT);
        staged(
            &mut old,
            &first,
            &masks,
            access,
            Arm::Cache,
            &mut link,
            false,
        )?;
        let saved = old.close(CHANGE)?;
        link.free = CHANGE;
        let mut new = View::new(source(&image, NEW), Arm::Cache, &mut link)?;
        publish(saved, &mut new, &mut link, body, authorized)?;
        next.query.deadline = 14;
        Ok(staged(
            &mut new,
            &next,
            &masks,
            access,
            Arm::Cache,
            &mut link,
            false,
        )?
        .answer)
    };
    assert_eq!(receive(&body, true)?, Some(true));
    assert_eq!(receive(&body, false)?, None);
    assert_eq!(receive(&body[..CERT - 1], true)?, None);
    for field in [1, 2, 2 + FIELD] {
        let mut wrong = body;
        wrong[field] ^= 1;
        assert_eq!(receive(&wrong, true)?, None);
    }
    Ok(())
}
