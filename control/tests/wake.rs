//! Extract this one decision and its resolver from the immutable consumer pin.

mod support;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use support::{Scratch, run, source};

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let (_, body) = text.split_once(start).unwrap();
    body.split_once(end).unwrap().0
}

fn pinned(lifecycle: &str, phase: &str) -> String {
    let constants = between(
        lifecycle,
        "const NORMAL_READY",
        "/// Closed automatic wake arms",
    );
    let types = between(
        lifecycle,
        "/// Closed automatic wake arms",
        "enum Attempted",
    );
    let types = format!("/// Closed automatic wake arms{types}")
        .replace("pub(super) enum Trigger", "enum Trigger")
        .replace("struct InboxWake", "#[allow(dead_code)]\nstruct InboxWake");
    let target = between(&types, "struct Target<'a>", "enum Resolution");
    // The resolver never reads the store-backed target fields. The replay
    // supplies just its inputs; use both real decision routines unchanged.
    let types = types.replace(
        &format!("struct Target<'a>{target}enum Resolution"),
        "struct Target { lane: CanonicalUuid, last_claim: Option<u64>, pending_inbox: bool, \
         held_claim: Available, loose_worktree: bool, drain_queue: Available, \
         last_resort: bool, matched: Option<f64> }\n\n         #[derive(Clone, Copy, Debug, Eq, PartialEq)]\nenum Resolution",
    );
    let settle = between(phase, "pub const HANDOFF_SECONDS: i64 = ", ";");
    let guard = between(
        lifecycle,
        "const RETRYABLE_START_REFUSALS",
        "fn pending_start_failure_is_terminal",
    );
    let routines = between(lifecycle, "fn drain_from_selected", "fn after(");
    let original = format!("fn drain_from_selected{routines}");
    let fold = original
        .split_once("/// Wake the highest-precedence")
        .unwrap()
        .0;
    let (prefix, _) = fold
        .split_once(
            "        Some(selected) if first_member || selected.eligible >= NORMAL_READY => {",
        )
        .unwrap();
    let variant = format!("{prefix}        Some(selected) => price_ordinary(selected, first_member, policy, facts),\n    }}\n}}\n")
        .replace("fn drain_from_selected", "fn trial_drain")
        .replace("first_member: bool,", "first_member: bool, policy: Policy, facts: Facts,");
    format!(
        "mod board {{ pub const HANDOFF_SECONDS: i64 = {settle}; }}\n\
         const NORMAL_READY{constants}{types}\nconst RETRYABLE_START_REFUSALS{guard}\n\
         {original}\n{variant}"
    )
}

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE with the pinned consumer commit"]
fn replay_worker_wake() {
    let root = PathBuf::from(env::var_os("MORPH_RUNNER_SOURCE").expect("set MORPH_RUNNER_SOURCE"));
    let lifecycle = source(&root, "spice/src/resident/lifecycle.rs");
    let backoff = source(&root, "spice/src/resident/lifecycle/backoff.rs");
    let phase = source(&root, "board/src/phase.rs");
    let dir = env::temp_dir().join(format!("morph-wake-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let scratch = Scratch(dir);
    let dir = &scratch.0;
    fs::write(
        dir.join("Cargo.toml"),
        format!(
            "[package]\nname='wake-trial'\nversion='0.0.0'\nedition='2024'\npublish=false\n\
             [[bin]]\nname='wake-trial'\npath='main.rs'\n[workspace]\n\
             [dependencies.morph-control]\npath={:?}\n",
            env!("CARGO_MANIFEST_DIR")
        ),
    )
    .unwrap();
    // Keep the fetched backoff module intact. The fixture only calls its
    // relevant operations and the source is absent from this checkout.
    let runner = concat!(
        include_str!("wake/runner.rs"),
        "\n#[allow(dead_code)]\nmod backoff;\n",
    );
    for (file, text) in [
        ("main.rs", runner),
        ("trial.rs", include_str!("wake/trial.rs")),
        ("backoff.rs", &backoff),
        ("pinned.rs", &pinned(&lifecycle, &phase)),
    ] {
        fs::write(dir.join(file), text).unwrap();
    }
    print!(
        "{}",
        run(Command::new(env!("CARGO"))
            .current_dir(dir)
            .env("CARGO_TARGET_DIR", dir.join("target"))
            .args(["run", "--offline", "--quiet"]))
    );
}
