const BEFORE_ROWS: usize = 32;

#[test]
fn projection_trial_context() {
    use crate::trial::{compare, option, parse, resume, set};
    use std::fs;
    let scratch = Scratch::new();
    let dir = &scratch.0;
    fs::create_dir(dir.join(".git")).unwrap();
    fs::write(dir.join(wire::TRACKED_POLICY_FILE), "").unwrap();
    let lane = "36e018b8-d565-4703-bbaa-87eeebd81189";
    let root = Repository::discover(dir)
        .unwrap()
        .admit_state()
        .unwrap()
        .lane_tape(lane.parse().unwrap())
        .join("omp");
    fs::create_dir_all(&root).unwrap();
    let tape = tape::Tape::open(&root).unwrap();
    tape.tee(b"{").unwrap();
    let mut environment = live_environment(LIVE_SESSION);
    environment.cwd = Some(dir.clone());
    let request = |label: &str, words: &[String]| {
        let args = parse(words);
        let leaf = crate::cli::selected_matches(&args);
        compare(label, words, |lazy| {
            let run = if lazy { build_lazy } else { build };
            match run(leaf, &["session", "context"], &environment) {
                Ok(page) => serde_json::to_value(page).unwrap(),
                Err(e) => serde_json::json!({"refusal":e.reason(), "detail":format!("{e:?}")}),
            }
        })
    };
    let mut base: Vec<_> = [
        "session",
        "context",
        OTHER_SESSION,
        "--lane",
        lane,
        "--vendor",
        "omp",
        "--stream",
        wire::body::TASK_CREATION_CONTEXT_STREAM,
        "--source",
        &source(&tape).to_string(),
        "--member",
        "1",
        "--offset",
        "0",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let mut own = base.clone();
    own[2] = LIVE_SESSION.to_owned();
    assert_eq!(
        request("self", &own)["refusal"],
        "session::context-live-session-self"
    );
    assert_eq!(request("empty", &base)["rows"], serde_json::json!([]));
    let record = |i: usize| {
        format!(
            "{}\n",
            serde_json::json!({"type":"message", "message":{"role":"assistant", "content":[
        {"type":"thinking", "thinking":"hidden-sentinel"}, {"type":"text", "text":format!("visible-{i} \"β\" \\ \n")} ]}})
        )
    };
    let first = record(0);
    tape.tee(&first.as_bytes()[1..]).unwrap();
    let tiny = request("tiny", &base).to_string();
    assert!(tiny.contains("visible-0") && !tiny.contains("hidden-sentinel"));
    let before = (1..BEFORE_ROWS).map(record).collect::<String>();
    tape.tee(&before.as_bytes()[..5]).unwrap();
    tape.seal().unwrap();
    tape.tee(&before.as_bytes()[5..]).unwrap();
    set(&mut base, "--member", 2);
    set(&mut base, "--offset", before.len() - 5);
    tape.tee(b"hidden-sentinel\n").unwrap();
    let mut full = base.clone();
    set(&mut full, "--limit", BEFORE_ROWS + 1);
    set(&mut full, "--max-bytes", crate::trial::FULL_BYTES);
    let all = request("full", &full);
    assert_eq!(all["rows"].as_array().unwrap().len(), BEFORE_ROWS + 1);
    assert!(all.to_string().contains(WITHHELD_RECORD));
    assert!(!all.to_string().contains("hidden-sentinel"));
    let mut page = base.clone();
    set(&mut page, "--limit", 4);
    let next = resume(&request("first", &page));
    assert_eq!(option(&next, "--after"), Some("before-4"));
    let previous = request("deep", &next);
    tape.tee(
        format!(
            "{}{}unfinished",
            record(BEFORE_ROWS),
            record(BEFORE_ROWS + 1)
        )
        .as_bytes(),
    )
    .unwrap();
    let moved = request("deep", &next);
    assert_eq!(moved["rows"], previous["rows"]);
    assert_eq!(moved["rows"][0]["distance"], 4);
    check_resized(next, dir, &request);
    check_refusals(base, &tape, &page, &request);
}

fn check_resized(
    mut count: Vec<String>,
    dir: &std::path::Path,
    request: impl Fn(&str, &[String]) -> serde_json::Value,
) {
    use crate::trial::{option, resume, set};
    const CLIP_BYTES: usize = 19;
    set(&mut count, "--limit", 0);
    set(&mut count, "--max-text", CLIP_BYTES);
    let counted = request("count", &count);
    let width = counted["omission"]["next_bytes"].as_u64().unwrap();
    let mut limited = resume(&counted);
    set(&mut limited, "--max-bytes", width - 1);
    let widened = resume(&request("narrow", &limited));
    assert_eq!(
        option(&widened, "--max-bytes")
            .unwrap()
            .parse::<u64>()
            .unwrap(),
        width
    );
    let fit = request("exact", &widened);
    assert_eq!(fit["omission"]["shown_bytes"], width);
    let mut tied = widened.clone();
    set(&mut tied, "--limit", 1);
    assert_eq!(request("tie", &tied)["omission"]["exhausted"], "rows");
    let mut export = resume(&fit);
    set(&mut export, "--export", dir.join("context.json").display());
    set(&mut export, "--max-bytes", crate::trial::FULL_BYTES);
    let document = request("export", &export);
    assert!(document["rows"][0].to_string().contains("withheld_bytes"));
}

fn check_refusals(
    mut bad: Vec<String>,
    tape: &tape::Tape,
    page: &[String],
    request: impl Fn(&str, &[String]) -> serde_json::Value,
) {
    use crate::trial::set;
    set(&mut bad, "--after", "before-04");
    assert_eq!(
        request("invalid", &bad)["refusal"],
        "session::cursor-invalid"
    );
    tape.tee(b"\xff\n").unwrap();
    assert_eq!(
        request("unseen", &bad)["refusal"],
        "session::context-source-undecodable"
    );
    assert_eq!(
        request("unseen", page)["refusal"],
        "session::context-source-undecodable"
    );
    set(&mut bad, "--offset", 0);
    assert_eq!(
        request("split", &bad)["refusal"],
        "session::context-non-boundary"
    );
    set(&mut bad, "--offset", u64::MAX);
    assert_eq!(
        request("truncated", &bad)["refusal"],
        "session::context-source-truncated"
    );
    set(&mut bad, "--source", OTHER_SESSION);
    assert_eq!(
        request("replaced", &bad)["refusal"],
        "session::context-source-replaced"
    );
}
