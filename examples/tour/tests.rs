use super::*;

const PAIR: &str = "cargo run --example one -- 3\ncargo run --example two";

fn small() -> String {
    format!(
        "```sh\n{TOUR}\n```\n```sh\n{PAIR}\n```\n\nPrints **7** twice.\n\n## Next\n\n```sh\n{DEMO}\n```\n\n| `demo three` | Gives `9`. Try `demo three FILE`. |\n"
    )
}

fn small_checks(extra: &'static str) -> Vec<Check> {
    [PAIR, "demo three", extra]
        .into_iter()
        .map(|command| Check {
            command,
            with: &[],
            figures: &[],
        })
        .collect()
}

#[test]
fn adding_or_removing_a_command_inside_a_known_recipe_fails_coverage() {
    let checks = small_checks("demo three FILE");
    for changed in [
        format!("{PAIR}\ncargo run --example four"),
        "cargo run --example one -- 3".into(),
    ] {
        let items = menu(&small().replace(PAIR, &changed));
        let problems = coverage(&items, &checks);
        assert!(problems.contains(&format!("menu command without a check: {changed}")));
        assert!(problems.contains(&format!("check without a menu command: {PAIR}")));
    }
}

#[test]
fn a_command_without_a_check_and_a_check_without_a_command_both_fail() {
    let items = menu(&small());
    assert!(coverage(&items, &small_checks("demo three FILE")).is_empty());
    assert_eq!(
        coverage(&items, &small_checks("demo four")),
        [
            "menu command without a check: demo three FILE",
            "check without a menu command: demo four"
        ]
    );
    assert_eq!(
        coverage(&items, &small_checks("demo three")),
        [
            "menu command without a check: demo three FILE",
            "check listed twice: demo three"
        ]
    );
}

#[test]
fn an_altered_figure_or_a_missing_repeat_is_reported() {
    let output = "cost 13, then cost 17\ncost 13 again\n";
    assert_eq!(missing(output, &["cost 13", "cost 17"]), None);
    assert_eq!(missing(output, &["cost 13", "cost 13"]), None);
    assert_eq!(missing(output, &["cost 14"]), Some("cost 14"));
    assert_eq!(missing(output, &["cost 17", "cost 17"]), Some("cost 17"));
    for longer in ["cost 130", "cost 13.2", "cost 13e-2", "cost 13,000"] {
        assert_eq!(missing(longer, &["cost 13"]), Some("cost 13"));
    }
}

#[test]
fn a_real_command_is_run_and_each_way_of_failing_is_told() {
    let artifacts = Artifacts::new().unwrap();
    let item = Item {
        key: "printf 'WORD is %s\\n' 7".into(),
        setup: "",
        context: "Prints **7**.".into(),
    };
    let lines = |with, figures| {
        let check = Check {
            command: "say",
            with,
            figures,
        };
        verdicts(&artifacts, &item, Some(&check), &[]).unwrap()
    };
    assert_eq!(lines(&[], &[("**7**", &["WORD is 7"])]).1, 0);
    let altered = lines(&[], &[("**7**", &["WORD is 8"])]);
    assert_eq!(altered.1, 1);
    let drifted = lines(&[], &[("**8**", &["WORD is 7"])]);
    assert_eq!(drifted.1, 1);
    assert_eq!(lines(&[("WORD", "it")], &[("**7**", &["it is 7"])]).1, 0);
    let broken = Item {
        key: "exit 3".into(),
        ..item
    };
    let check = Check {
        command: "say",
        with: &[],
        figures: &[("**7**", &["7"])],
    };
    let failed = verdicts(&artifacts, &broken, Some(&check), &[]).unwrap_err();
    assert!(failed.contains("exit status: 3"));
}

#[test]
fn compound_verdicts_identify_the_recipe_that_ran() {
    let artifacts = Artifacts::new().unwrap();
    let good = "(\n  printf 'checked row\\n'\n)";
    let bad = "(\n  printf 'unavailable input\\n' >&2\n  exit 3\n)";
    let path = "replays.md";
    let pages = [(
        path,
        format!(
            "```sh replay\n{good}\n```\n```sh replay\n{bad}\n```\n\
             ```text run=1 from=\"checked row\"\nchecked row\n```\n\
             ```text run=2 from=\"checked row\"\nchecked row\n```"
        ),
    )];
    let mut replays = cited::replays(&pages).unwrap();
    let mut verdict = |key: &str| {
        let excerpts = replays.remove(key).unwrap_or_default();
        Run::Menu(Item::recipe(key.into()), None, excerpts).verdict(&artifacts)
    };

    let passed = verdict(good);
    assert!(passed.line.starts_with("ok "));
    assert!(passed.line.contains("printf 'checked row\\n'"));
    assert!(passed.line.contains(path));
    assert_eq!(
        (passed.figures, passed.mismatched, passed.failed),
        (1, 0, false)
    );

    let failed = verdict(bad);
    assert!(failed.line.starts_with("FAILED "));
    assert!(failed.line.contains("exit 3"));
    assert!(failed.line.contains("exit status: 3; unavailable input"));
    assert!(failed.line.contains(path));
    assert_eq!(
        (failed.figures, failed.mismatched, failed.failed),
        (0, 0, true)
    );

    let plain = verdict("printf plain");
    assert!(plain.line.starts_with("ok        printf plain:"));
}

#[test]
fn live_tours_cannot_replace_each_others_artifacts() {
    let first = Artifacts::new().unwrap();
    let second = Artifacts::new().unwrap();
    let publish = Item::recipe(
        "mkdir -p \"$CARGO_TARGET_DIR\"\nprintf LABEL > \"$CARGO_TARGET_DIR/example\"".into(),
    );
    let run = Item::recipe("cat \"$CARGO_TARGET_DIR/example\"".into());
    capture(&first, &publish, &[("LABEL", "first")]).unwrap();
    capture(&second, &publish, &[("LABEL", "second")]).unwrap();
    assert_eq!(capture(&first, &run, &[]).unwrap(), b"first");
    drop(first);
    assert_eq!(capture(&second, &run, &[]).unwrap(), b"second");
}

/// The retained menu and the retained table agree, without launching anything.
#[test]
fn every_menu_command_has_a_check_and_every_phrase_is_still_in_the_menu() {
    let items = read_menu().unwrap();
    assert_eq!(coverage(&items, CHECKS), Vec::<String>::new());
    for check in CHECKS {
        let item = items.iter().find(|item| item.key == check.command).unwrap();
        assert!(!check.figures.is_empty(), "{}", check.command);
        for (phrase, printed) in check.figures {
            assert!(item.context.contains(phrase), "{}: {phrase}", check.command);
            assert!(!printed.is_empty(), "{}: {phrase}", check.command);
        }
    }
}

/// The sheet's rule, on a small sheet: a replay and exactly one known status per
/// entry, with fences hiding status lines and only sh fences counting as replays.
#[test]
fn a_sheet_entry_without_a_replay_or_with_other_than_one_status_is_refused() {
    let replay = "```sh\nsay 7\n```";
    let problems = |body: &str| {
        sheet(&format!(
            "# Sheet\n\nAbout.\n\n## Seven\n\nSeven.\n\n{body}\n"
        ))
        .1
    };
    assert!(problems(&format!("Status: proved for seven.\n\n{replay}")).is_empty());
    assert_eq!(
        problems("Status: proved for seven."),
        ["## Seven: no sh-fenced replay"]
    );
    assert_eq!(
        problems("Status: proved.\n\n```text\nsay 7\n```"),
        ["## Seven: no sh-fenced replay"]
    );
    assert_eq!(problems(replay), ["## Seven: 0 status lines"]);
    assert_eq!(
        problems(&format!("```text\nStatus: proved.\n```\n\n{replay}")),
        ["## Seven: 0 status lines"]
    );
    assert_eq!(
        problems(&format!("Status: proved.\n\nStatus: cited.\n\n{replay}")),
        ["## Seven: 2 status lines"]
    );
    assert_eq!(
        problems(&format!("Status: guessed.\n\n{replay}")),
        ["## Seven: unknown status \"guessed.\""]
    );
    assert_eq!(
        problems(&format!("Status: provedly.\n\n{replay}")),
        ["## Seven: unknown status \"provedly.\""]
    );
    assert!(problems(&format!("Status: cited.\n\n{replay}")).is_empty());
    let (items, _) = sheet(&format!(
        "## Seven\n\nSeven.\n\nStatus: cited.\n\n{replay}\n\n## Eight\n"
    ));
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].key, "say 7");
    assert!(items[0].context.contains("Status: cited."));
    assert!(!items[0].context.contains("say 7"));
}

/// One build per command, profile and feature set, naming every target once.
#[test]
fn recipes_are_prebuilt_once_per_configuration() {
    let keys = [
        "cargo run --locked --offline --release --example a -- --example c",
        "cargo run --locked --offline --release --example b\ncargo run --locked --offline --release --example a",
        "cargo test --locked --offline --features experimental --lib unit_law -- --ignored",
        "cargo test --locked --offline --features experimental --example atlas seven",
        "demo seven",
    ];
    assert_eq!(
        prebuilds(keys.into_iter()),
        [
            vec![
                "build",
                "-q",
                "--keep-going",
                "--locked",
                "--offline",
                "--release",
                "--example",
                "a",
                "--example",
                "b",
            ],
            vec![
                "test",
                "-q",
                "--no-run",
                "--locked",
                "--offline",
                "--features",
                "experimental",
                "--example",
                "atlas",
                "--lib",
            ],
        ]
    );
}

#[test]
fn a_listed_research_recipe_can_be_replayed_by_its_key() {
    let pages = cited::read().unwrap();
    let mut runs = plan(read_menu().unwrap(), &pages).unwrap();
    let key = runs
        .iter()
        .map(Run::key)
        .find(|key| key.contains("summary_basis -- decode"))
        .expect("the research page's decoder must be discoverable")
        .to_owned();
    select(&mut runs, &key);
    let [Run::Menu(_, _, excerpts)] = runs.as_slice() else {
        panic!("the listed key must select exactly the decoder recipe");
    };
    assert!(
        excerpts
            .iter()
            .any(|e| e.path == "docs/research/recursive/summary-basis.md")
    );
}

#[test]
fn a_page_states_decimals_with_their_signs_and_not_in_link_addresses() {
    let text = "Golden is 1.618034, not 1.618. See [a note](notes/v1.5.md) for -0.347296 \
                and +0.118034. In 1956, part 2. Golden again: 1.618034.";
    assert_eq!(
        decimals(text),
        ["1.618034", "1.618", "-0.347296", "+0.118034"]
    );
    let page = ascii_minus("−1.879385, 1.879385e12, .123456789, -2.4e−3, and +.5");
    let output = ascii_minus("1.879385, 8.123456789, -2.4e-3, and +.5");
    let printed = decimals(&output);
    let absent: Vec<_> = decimals(&page)
        .into_iter()
        .filter(|n| !printed.contains(n))
        .collect();
    assert_eq!(absent, ["-1.879385", "1.879385e12", ".123456789"]);
}

#[test]
fn every_research_page_quotes_its_checked_recipe() {
    for page in PAGES {
        let path = page.path;
        let text = read_markdown(path).unwrap();
        page.item(&text).unwrap();
        if page.section.is_none() {
            assert!(!decimals(&text).is_empty(), "{path}");
        }
    }
}

#[test]
fn report_checks_match_counts_and_bills_to_their_rows() {
    let note = "## Results\n> Both: 97 wins, 11 ties, 4 losses\n\n| Arm | Refused |\n|---|---:|\n| plain | 2400512 |\n| doubling | 2095616 |";
    let out = "Both: 97 wins, 11 ties, 4 losses\nArm | Refused\nplain | 2400512\ndoubling | 2095616\n\nArm | Held\ndoubling | 2400512";
    assert_eq!(report_checks(note, "## Results", out), (4, vec![]));
    for wrong in [
        note.replace("97 wins", "98 wins"),
        note.replace("2095616", "2095617"),
        note.replace("doubling | 2095616", "doubling | 2400512"),
    ] {
        assert_eq!(report_checks(&wrong, "## Results", out).1.len(), 1);
    }
}

#[test]
fn numbered_recipes_keep_compound_fences_together() {
    let compound = "(\n  tmp=$(mktemp) || exit\n  trap 'rm -f \"$tmp\"' EXIT\n  \
                    cargo run --example pack > \"$tmp\" &&\n    cargo run --example read -- \"$tmp\"\n)";
    let page = format!(
        "Run `cargo run --example a`, or `cargo test`.\n\n\
         ```sh\ncargo run --example first\ncargo build --example b\n# Comment.\ncargo run --example c\n\
         cargo test --example c\ncargo run --example a\n```\n\n\
         ```text\ncargo run --example printed\n```\n\n\
         ```sh replay\n{compound}\n```\n\n\
         ```sh\ncargo build --example d\ndemo=target/release/examples/d\n\"$demo\"\n```\n\
         Run `cargo run --example last`."
    );
    assert_eq!(
        cited::commands(&page),
        [
            "cargo run --example a",
            "cargo run --example first",
            "cargo build --example b\ncargo run --example c",
            "cargo build --example b\ncargo run --example a",
            compound,
            "cargo run --example last",
        ]
    );
}

/// Independent prose and optional recipes are not evidence for a quoted field.
#[test]
fn only_the_quoted_recipe_supplies_its_output() {
    let text = "Run `cargo run --example first` or `cargo run --example second`.\n\
        Independent bound: 4096.\n```text run=2 from=\"result\"\nresult kept 5 missed 7\n```";
    let pages = [
        ("counts.md", text.to_string()),
        ("again.md", text.to_string()),
    ];
    let replays = cited::replays(&pages).unwrap();
    assert_eq!(
        replays.keys().collect::<Vec<_>>(),
        ["cargo run --example second"]
    );
    let mut errors = Vec::new();
    for excerpt in replays.values().flatten() {
        excerpt.compare("result kept 7 missed 5", &mut errors);
    }
    assert_eq!(errors.len(), 2);
    for &(path, _) in &pages {
        assert!(
            errors
                .iter()
                .any(|e| e.contains(path) && e.contains("kept 5 missed 7"))
        );
    }
}
