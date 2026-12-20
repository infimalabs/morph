use crate::support::{Scratch, run};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const PIN: &str = "c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6";

fn part<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    text[text.find(start).unwrap()..].split_once(end).unwrap().0
}

fn hook(code: &mut String, anchor: &str, inserted: &str) {
    assert_eq!(code.matches(anchor).count(), 1, "{anchor}");
    *code = code.replace(anchor, &format!("{inserted}\n{anchor}"));
}

// Start both arms at the same post-gather boundary. This admits malformed
// routes and duplicate positions without creating a corrupt journal. Keep the
// pinned metadata checks, both selectors and the full reply assembly.
fn driver(unread: &str, board: &str) -> String {
    let fixture = part(board, "fn entry(task:", "fn envelope<");
    let owed = part(unread, "let sources = gathered.sources().map_err", "\n}");
    let mut prepare = part(
        unread,
        "let mut sources = gathered.sources()?",
        "let mut shown =",
    )
    .to_owned();
    hook(&mut prepare, "sources.retain(", "scan(sources.len());");
    let eager = part(
        unread,
        "for (index, room) in gathered.rooms.iter_mut()",
        "let selected = gathered.select",
    )
    .replace(
        "if candidates.items.iter()",
        "scan(1); if candidates.items.iter()",
    )
    .replace(
        "|item| item.seq == row.seq",
        "|item| { compare(); item.seq == row.seq }",
    )
    .replace(
        "for source in &mut sources {",
        "for source in &mut sources { scan(1);",
    );
    let finish = part(
        unread,
        "let selected = gathered.select",
        "Ok((ReplyPosition::Snapshot(cursor), body))",
    );
    format!(
        r#"
        use board::Entry;
        use wire::{{Phase, TaskHead, WorkflowHead, WorkflowStatus, body}};
        fn phase(s: &str) -> Phase {{ s.parse().unwrap() }}
        {fixture}
        fn owed_at(gathered: Gathered, lane: CanonicalUuid) -> Result<bool, String> {{
            let detail = |failure: Failure| failure.guard().to_string();
            {owed}
        }}
        fn project_page(mut gathered: Gathered, owners: SourceOwners<'_>, lane: CanonicalUuid,
                        plan: Plan) -> Result<(Option<Seq>, Unread), Failure> {{
            {prepare}
            let mut shown = BTreeMap::new();
            match plan {{
                Plan::Original | Plan::Volatile => {{ {eager} }}
                Plan::Ordered | Plan::Journal => {{
                    let mut items = candidates.items;
                    if plan == Plan::Ordered {{
                        ordered(&mut gathered, owners, &mut items, &mut shown);
                    }} else {{
                        journal_order(&mut gathered, owners, &mut items, &mut shown);
                    }}
                    // Zero remains a lower bound only. A known overflow ahead
                    // of any hole prevents the selector admitting that hole.
                    for source in &mut sources {{
                        scan(1);
                        if let Some((_, publication)) = shown.get(&source.seq) {{
                            source.bytes = items[items.binary_search_by_key(&publication.seq, |x| {{
                                compare(); x.seq
                            }}).unwrap()].bytes;
                        }}
                    }}
                }}
            }}
            projected_peak(shown.len());
            {finish}
            Ok((selected.continuation, body))
        }}
        "#
    )
}

fn install(root: &Path) {
    let src = root.join("spice/src");
    let rooms = src.join("room_command");
    let module = rooms.join("unread");
    fs::create_dir_all(module.join("trial")).unwrap();
    let unread = rooms.join("unread.rs");
    let mut code = fs::read_to_string(&unread).unwrap();
    let board = fs::read_to_string(root.join("board/src/graph/tests.rs")).unwrap();
    let mut trial = include_str!("trial.rs").to_owned();
    trial.push_str(&driver(&code, &board));
    fs::write(module.join("trial.rs"), trial).unwrap();
    fs::write(module.join("trial/bound.rs"), include_str!("bound.rs")).unwrap();
    fs::write(module.join("trial/cases.rs"), include_str!("cases.rs")).unwrap();
    hook(&mut code, "// A principal route reaches", "trial::scan(1);");
    hook(
        &mut code,
        "let attention = self",
        "trial::scan(sources.len());",
    );
    code.push_str("\npub(super) mod trial;\n");
    fs::write(unread, code).unwrap();

    let path = src.join("room_command.rs");
    let mut code = fs::read_to_string(&path).unwrap();
    hook(
        &mut code,
        "let (content, author) = match self.body",
        "unread::trial::project(self.seq);",
    );
    let anchor = "impl fmt::Display for Publication {";
    let start = code.find(anchor).unwrap();
    let at = start + code[start..].find("write!(").unwrap();
    code.insert_str(at, "unread::trial::render();");
    fs::write(path, code).unwrap();
    let path = rooms.join("git_source.rs");
    let mut code = fs::read_to_string(&path).unwrap();
    hook(
        &mut code,
        "gix::open_opts(",
        "super::unread::trial::opened();",
    );
    hook(
        &mut code,
        "Ok((id, line_count",
        "super::unread::trial::blob(blob.data.len());",
    );
    fs::write(path, code).unwrap();
    let path = rooms.join("sources.rs");
    let mut code = fs::read_to_string(&path).unwrap();
    hook(
        &mut code,
        "match self.check(&source, before)",
        "super::unread::trial::owner(self.design, before);",
    );
    fs::write(path, code).unwrap();
    // Construct real leave intervals through the pinned listening fold.
    let path = src.join("rooms.rs");
    let mut code = fs::read_to_string(&path).unwrap();
    code.push_str(r#"
        pub fn trial_gap(leave: Seq, rejoin: Seq) -> Vec<RoomLeaveInterval> {
            let mut fold = LaneFold::default();
            fold.derived_listening.push((RoomAttentionPoint { position: leave }, DerivedListeningEvent::Leave));
            fold.derived_listening.push((RoomAttentionPoint { position: rejoin }, DerivedListeningEvent::Restore));
            fold.take_leave_intervals()
        }
    "#);
    fs::write(path, code).unwrap();
}

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE at the trial pin and offline Spice dependencies"]
fn pinned_room_drain() {
    let root = env::temp_dir().join(format!("morph-inbox-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let scratch = Scratch(root);
    let dir = &scratch.0;
    run(Command::new("git")
        .arg("-C")
        .arg(env::var_os("MORPH_RUNNER_SOURCE").unwrap())
        .args(["--no-replace-objects", "--no-lazy-fetch", "archive", "-o"])
        .arg(dir.join("source.tar"))
        .arg(PIN));
    run(Command::new("tar")
        .current_dir(dir)
        .args(["xf", "source.tar"]));
    install(dir);
    let mut cargo = Command::new(env!("CARGO"));
    if let Some(path) = env::var_os("MORPH_RUNNER_VENDOR") {
        let vendor = PathBuf::from(path).canonicalize().unwrap();
        cargo
            .args(["--config", "source.crates-io.replace-with='consumer'"])
            .arg("--config")
            .arg(format!("source.consumer.directory={vendor:?}"));
    }
    let output = run(cargo
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .env("INBOX_SCRATCH", dir)
        .args([
            "test",
            "--locked",
            "--offline",
            "-q",
            "-p",
            "spice",
            "--bin",
            "spice",
            "room_command::unread::trial::cases::drain",
            "--",
            "--exact",
            "--nocapture",
        ]));
    assert!(output.contains("1 passed"), "{output}");
    print!("{output}");
}
