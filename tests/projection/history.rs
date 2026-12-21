pub(super) fn projection_read(root: &Path, owner: &Path, label: &str, words: &[String]) -> Value {
    let args = crate::trial::parse(words);
    let leaf = crate::cli::selected_matches(&args);
    let path = crate::cli::selected_contract(&args).unwrap().path;
    let store = artifacts(owner);
    crate::trial::compare(label, words, |lazy| {
        let journal = journal::JournalReader::open(root.join("authority.sqlite3")).unwrap();
        let run = if lazy {
            crate::room_command::answer_lazy
        } else {
            crate::room_command::answer
        };
        let sources = SourceOwners {
            artifacts: &store,
            tape: &root.join("tape"),
            git: &root.join("repo"),
        };
        match run(&journal, sources, leaf, path) {
            Outcome::Reply(reply) => serde_json::to_value(reply.body).unwrap(),
            Outcome::Refusal(e) => json!({"refusal":e.reason(),"detail": e}),
            Outcome::Fault(e) => panic!("history fault {e:?}"),
        }
    })
}

#[test]
fn projection_trial_history() {
    use crate::trial::{resume, set};
    let (root, bus, epoch, seats) = fixture("projection-history", 1);
    let dir = root.as_ref();
    let design = add_controller(
        &bus,
        epoch,
        "Reading a history",
        wire::TaskIntent::Design,
        None,
    );
    let base = vec!["room".to_owned(), "history".to_owned(), design.to_string()];
    let page = |label, words: &[String]| projection_read(dir, dir, label, words);
    assert!(publications(&page("empty", &base)).is_empty());
    let digest = retain(dir, &design.born().unwrap(), b"generated citation");
    let mut keys = Vec::new();
    const CONTRIBUTIONS: usize = 12;
    for i in 0..CONTRIBUTIONS {
        let kind = if i % 2 == 0 {
            RoomContributionKind::charge(1)
        } else {
            RoomContributionKind::Question
        };
        let text = format!("Entry {i}: \"α\" \\ \nWhat stays visible?");
        let body = contribution_body(
            &design,
            kind,
            &text,
            vec![RoomSource::Artifact {
                digest: digest.clone(),
            }],
        );
        keys.push(
            contributed(contribute(
                &bus,
                epoch,
                dir,
                Actor::Lane(seats[0].lane),
                body,
            ))
            .publication
            .to_string(),
        );
    }
    let mut full = base.clone();
    set(&mut full, "--max-bytes", crate::trial::FULL_BYTES);
    let all = page("full", &full);
    assert_eq!(publications(&all), keys);
    assert_eq!(all["contributions"].as_array().unwrap().len(), 2);
    let mut count = base.clone();
    set(&mut count, "--limit", 0);
    let counted = page("count", &count);
    let width = counted["page"]["omission"]["next_bytes"].as_u64().unwrap();
    let mut narrow = resume(&counted);
    set(&mut narrow, "--max-bytes", width - 1);
    let refused = page("byte stop", &narrow);
    assert!(publications(&refused).is_empty());
    let wider = resume(&refused);
    let first = page("byte stop", &wider);
    assert_eq!(publications(&first), keys[..1]);
    assert_eq!(first["page"]["omission"]["shown_bytes"], width);
    let mut tied = wider;
    set(&mut tied, "--limit", 1);
    assert_eq!(page("tie", &tied)["page"]["omission"]["exhausted"], "rows");
    let mut next = resume(&first);
    set(&mut next, "--max-bytes", crate::trial::FULL_BYTES);
    let tail = page("tail", &next);
    assert_eq!(publications(&tail), keys[1..]);
    let elsewhere = dir.join("another-store");
    let lost = projection_read(dir, &elsewhere, "unavailable", &next);
    assert_ne!(
        lost["page"]["rows"][0]["content"]["sources"],
        tail["page"]["rows"][0]["content"]["sources"]
    );
    assert_eq!(page("restored", &next), tail);
    set(&mut next, "--max-bytes", 1);
    let mut exported = resume(&page("byte stop", &next));
    set(
        &mut exported,
        "--export",
        dir.join("history.json").display(),
    );
    set(&mut exported, "--max-bytes", crate::trial::FULL_BYTES);
    assert_eq!(page("export", &exported)["rows"], tail["page"]["rows"]);
    let mut filtered = base.clone();
    filtered.push("--contributions".to_owned());
    set(&mut filtered, "--limit", 2);
    let mut rest = resume(&page("filtered", &filtered));
    let mut joined = keys[..2].to_vec();
    while joined.len() < keys.len() {
        let current = page("filtered", &rest);
        let part = publications(&current);
        assert!(!part.is_empty());
        joined.extend(part);
        if current["page"]["omission"].is_null() {
            break;
        }
        rest = resume(&current);
    }
    assert_eq!(joined, keys);
    set(&mut filtered, "--after", "invalid");
    assert_eq!(
        page("bad key", &filtered)["refusal"],
        "room::cursor-invalid"
    );
    clean(&root, bus);
}
