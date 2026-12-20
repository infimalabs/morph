// Compiled in a disposable Cargo package. No remote, hooks or live worktree.
use morph_control::interference::{Arm, Change, Landing, Outcome, Pair, Prices, advise};
use std::{env, fs, path::Path, process::Command};

mod pin {
    use super::*;
    use std::{
        collections::{BTreeMap, BTreeSet},
        fmt,
    };

    type Worktree<'a> = &'a Path;
    #[derive(Debug)]
    struct Error;
    impl Error {
        fn fault(reason: &str, detail: String) -> Self {
            panic!("{reason}: {detail}")
        }
    }

    fn run(root: &Path, args: &[&str]) -> Result<GitOutput, Error> {
        let output = Command::new("git")
            .current_dir(root)
            .args(args)
            .output()
            .unwrap();
        Ok(GitOutput {
            status: output.status.code().unwrap(),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        })
    }

    include!("landing.rs");

    pub fn git(args: &[&str]) -> String {
        let output = run(Path::new("."), args).unwrap();
        assert!(output.success(), "{}", output.detail(&args.join(" ")));
        output.stdout
    }

    pub fn merge(left: &str, right: &str) -> Result<String, Vec<String>> {
        let result = merge_tree(Path::new("."), left, right).unwrap();
        if result.conflicts.is_empty() {
            Ok(result.tree)
        } else {
            Err(result.conflicts)
        }
    }

    pub fn in_scope(left: &str, tree: &str, right: &str) -> bool {
        drift(Path::new("."), left, tree, right).unwrap().is_empty()
    }
}
use pin::git;

fn tree() -> String {
    git(&["add", "tests"]);
    git(&["write-tree"]).trim().to_owned()
}

fn commit(tree: &str, parent: Option<&str>) -> String {
    let mut args = vec!["commit-tree", tree, "-m", "generated"];
    if let Some(p) = parent {
        args.extend(["-p", p]);
    }
    git(&args).trim().to_owned()
}

// Distinct held-out edits. In the registration case both add tests. In
// the body case both update a different result of the same function.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Layout {
    Register,
    Move,
    Split,
    Compact,
    Format,
    Long,
    Halves,
}
use Layout::*;
const ROOT: &str = "tests/routes.rs";
const FIRST: &str = "tests/groups/first.rs";
const SECOND: &str = "tests/groups/second.rs";
const ARMS: usize = 12;
const LONG: usize = 1510;
// Consumer base at 558b1af; the size-only rival ignores flex and ratchets.
const FILE_LINES: usize = 1_000;

impl Layout {
    fn end(self) -> usize {
        if matches!(self, Long | Halves) {
            LONG
        } else {
            ARMS
        }
    }

    fn path(self, second: bool, same: bool) -> &'static str {
        match self {
            Split if second && !same => SECOND,
            Move | Split => FIRST,
            _ => ROOT,
        }
    }

    fn write(self, same: bool, edits: [bool; 2]) {
        let mut src = String::new();
        let mut first = String::new();
        let mut second = String::new();
        if matches!(self, Register | Move | Split) {
            src.push_str("#[test] fn existing() { assert_eq!(1+1,2); }\n");
            if self != Register {
                src.push_str("include!(\"groups/first.rs\");\n");
                first.push_str("// A\n");
            }
            if self == Split {
                src.push_str("include!(\"groups/second.rs\");\n");
                second.push_str("// B\n");
            }
            for (i, name) in ["amber", if same { "ash" } else { "blue" }]
                .iter()
                .enumerate()
            {
                if edits[i] {
                    let dest = match self.path(i == 1, same) {
                        FIRST => &mut first,
                        SECOND => &mut second,
                        _ => &mut src,
                    };
                    dest.push_str(&format!(
                        "#[test] fn {name}() {{ assert_eq!(answer(),42); }}\n"
                    ));
                }
            }
            src.push_str("fn answer() -> usize { 42 }\n");
        } else {
            let end = self.end();
            src.push_str("fn route(x: usize) -> usize { match x {\n");
            for i in 0..end {
                if self == Halves && i == end / 2 {
                    src.push_str("_ => tail(x) } }\nfn tail(x: usize) -> usize { match x {\n");
                }
                let changed = (edits[0] && i == 1) || (edits[1] && i == end - 2);
                src.push_str(&format!("{i} => {},", i + usize::from(changed)));
                if self != Compact {
                    src.push('\n');
                }
            }
            // The expected output is checked outside the edited source.
            src.push_str(&format!("_ => 0 }} }}\n#[test] fn check() {{println!(\"result={{:?}};\", (0..{end}).map(route).collect::<Vec<_>>());}}\n"));
        }
        for (path, text) in [(ROOT, src), (FIRST, first), (SECOND, second)] {
            fs::write(path, text).unwrap();
        }
    }
}

// Report actual Cargo units. For this generated workspace no other package
// builds concurrently. The unchanged canary must not disappear from reach.
fn build() -> (u64, String) {
    let output = Command::new("cargo")
        .args(["test", "--offline", "--no-run", "--message-format=json"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let report = String::from_utf8(output.stdout).unwrap();
    let rows = report
        .lines()
        .filter(|row| row.contains("\"reason\":\"compiler-artifact\""));
    let mut dirty = 0;
    let mut nonuser = None;
    let mut routes = None;
    for row in rows {
        let rebuilt = row.contains("\"fresh\":false");
        dirty += u64::from(rebuilt);
        if row.contains("\"name\":\"canary\"") {
            nonuser = Some(rebuilt);
        }
        if row.contains("\"name\":\"routes\"") {
            routes = Some(
                row.split_once("\"executable\":\"")
                    .unwrap()
                    .1
                    .split('"')
                    .next()
                    .unwrap(),
            );
        }
    }
    println!("dirty={dirty} nonuser={}", nonuser.unwrap());
    (dirty, routes.unwrap().to_owned())
}

fn verify(layout: Layout, same: bool, edited: bool) -> u64 {
    let (dirty, exe) = build();
    let names: &[&str] = match layout {
        Register | Move | Split if !edited => &["existing"],
        Register | Move | Split if same => &["amber", "ash", "existing"],
        Register | Move | Split => &["amber", "blue", "existing"],
        _ => &["check"],
    };
    let listed = Command::new(&exe).arg("--list").output().unwrap();
    assert!(listed.status.success());
    let text = String::from_utf8(listed.stdout).unwrap();
    let actual = text
        .lines()
        .filter_map(|line| line.strip_suffix(": test"))
        .collect::<Vec<_>>();
    assert_eq!(actual, names);
    let out = Command::new(&exe)
        .args(["--exact", "--nocapture", "--test-threads=1"])
        .args(names)
        .output()
        .unwrap();
    assert!(out.status.success());
    let output = String::from_utf8(out.stdout).unwrap();
    assert!(output.contains(&format!("{} passed;", names.len())));
    if names == ["check"] {
        let end = layout.end();
        let answers: Vec<_> = (0..end)
            .map(|i| i + usize::from(edited && [1, end - 2].contains(&i)))
            .collect();
        assert!(output.contains(&format!("result={answers:?};")));
    }
    dirty
}

fn competing(layout: Layout, pair: Pair, same: bool, reverse: bool) -> Landing<2> {
    let base = commit(&tree(), None);
    let [left, right] = [reverse, !reverse].map(|second| {
        layout.write(same, [!second, second]);
        commit(&tree(), Some(&base))
    });
    assert_eq!(git(&["merge-base", &left, &right]).trim(), base);
    let arm = Arm {
        pair,
        layout: layout as u64,
    };
    let mut trial = Landing::new(arm).unwrap();
    let merge = pin::merge(&left, &right);
    layout.write(same, [true; 2]);
    let expected = tree();
    let (merged, author) = match merge {
        Ok(clean) => (clean, right),
        Err(conflicts) => {
            let path = layout.path(reverse, same);
            assert!(conflicts.iter().all(|line| line.ends_with(path)));
            let winner = git(&["show", &format!("{left}:{path}")]);
            trial
                .record(arm, 0, Outcome::Overlap(winner.len() as u64))
                .unwrap();
            let retry = commit(&expected, Some(&left));
            (pin::merge(&left, &retry).unwrap(), retry)
        }
    };
    assert_eq!(merged, expected);
    assert!(pin::in_scope(&left, &merged, &author));
    let dirty = verify(layout, same, true);
    trial
        .record(arm, trial.outcomes().len(), Outcome::Published(dirty))
        .unwrap();
    trial
}

fn compare(base: Layout, alternative: Layout, same: bool, reverse: bool) -> [u64; 2] {
    let pair = Pair {
        base: base as u64,
        edits: if reverse { [1, 0] } else { [0, 1] },
        seam: u64::from(same),
    };
    base.write(same, [false; 2]);
    verify(base, same, false);
    let old_tree = tree();
    let long = fs::read_to_string(ROOT).unwrap().lines().count() > FILE_LINES;
    let stay = competing(base, pair, same, reverse);
    base.write(same, [false; 2]);
    verify(base, same, false);
    alternative.write(same, [false; 2]);
    let dirty = verify(alternative, same, false);
    let setup = git(&["diff", "--name-only", &old_tree, &tree()])
        .lines()
        .count() as u64;
    let changed = competing(alternative, pair, same, reverse);
    let prices = Prices {
        retry: 4,
        unit: 1,
        byte: 0,
    };
    let current = Arm {
        pair,
        layout: base as u64,
    };
    let menu = [Change {
        setup,
        dirty,
        trial: &changed,
    }];
    let advice = advise(current, &stay, &menu, prices, 2).unwrap();
    let old_retry = stay.outcomes().len() == 2;
    let new_retry = changed.outcomes().len() == 2;
    assert_eq!(old_retry, base != Long);
    assert_eq!(
        new_retry,
        alternative == Move || (alternative == Split && same)
    );
    let cost = |landing: &Landing<2>| match landing.outcomes() {
        [Outcome::Overlap(_), Outcome::Published(n)] => 4 + n,
        [Outcome::Published(n)] => *n,
        _ => unreachable!(),
    };
    let no_action = 2 * cost(&stay);
    let direct = setup + dirty + 2 * cost(&changed);
    let size = if long { direct } else { no_action };
    let first = if old_retry {
        cost(&stay) + setup + dirty + cost(&changed)
    } else {
        no_action
    };
    assert_eq!(advice.cost, direct.min(no_action));
    assert_eq!(advice.change.is_some(), old_retry && !new_retry);
    println!(
        "{base:?}→{alternative:?} same={same} reverse={reverse} stay={no_action} size={size} first={first} direct={direct} {advice:?}"
    );
    if alternative == Move {
        let paid = advise(current, &stay, &menu, Prices { byte: 1, ..prices }, 2).unwrap();
        assert_eq!(paid.change, Some(0));
    }
    [
        2 * stay.measured(prices).unwrap(),
        setup + dirty + 2 * changed.measured(prices).unwrap(),
    ]
}

fn renamed_site() {
    Move.write(false, [false; 2]);
    let base = commit(&tree(), None);
    let renamed = "tests/groups/moved.rs";
    fs::rename(FIRST, renamed).unwrap();
    let moved = fs::read_to_string(ROOT)
        .unwrap()
        .replace("first.rs", "moved.rs");
    fs::write(ROOT, &moved).unwrap();
    let baseline = commit(&tree(), Some(&base));
    fs::remove_file(renamed).unwrap();
    Move.write(false, [true, false]);
    let task = commit(&tree(), Some(&base));
    fs::rename(FIRST, renamed).unwrap();
    fs::write(ROOT, moved).unwrap();
    let merged = pin::merge(&baseline, &task).unwrap();
    assert_eq!(merged, tree());
    assert!(pin::in_scope(&baseline, &merged, &task));
    fs::write("tests/canary.rs", "#[test] fn changed_peer() {}").unwrap();
    assert!(!pin::in_scope(&baseline, &tree(), &task));
    let arm = Arm {
        pair: Pair {
            base: 1,
            edits: [1, 2],
            seam: 1,
        },
        layout: 0,
    };
    let mut trial = Landing::<1>::new(arm).unwrap();
    let moved = Arm {
        pair: Pair {
            seam: 2,
            ..arm.pair
        },
        ..arm
    };
    assert_eq!(
        trial.record(moved, 0, Outcome::Published(1)),
        Err(morph_control::interference::Error::Attribution)
    );
}

// Two authors each add the same name to different lists. Both build in
// isolation and the footprint is legal. Git cannot diagnose a duplicate test.
fn admission(reverse: bool) {
    Split.write(false, [false; 2]);
    let base = commit(&tree(), None);
    let [left, right] = [reverse, !reverse].map(|second| {
        Split.write(false, [false; 2]);
        fs::write(Split.path(second, false), "#[test] fn duplicate() {}").unwrap();
        build();
        commit(&tree(), Some(&base))
    });
    let merged = pin::merge(&left, &right).unwrap();
    assert!(pin::in_scope(&left, &merged, &right));
    for path in [FIRST, SECOND] {
        fs::write(path, git(&["show", &format!("{merged}:{path}")])).unwrap();
    }
    assert_eq!(tree(), merged);
    let out = Command::new("cargo")
        .args(["test", "--no-run", "--offline"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("`duplicate` is defined multiple times"));
    let arm = Arm {
        pair: Pair {
            base: 1,
            edits: [1, 2],
            seam: 1,
        },
        layout: Split as u64,
    };
    let mut landing = Landing::<1>::new(arm).unwrap();
    landing.record(arm, 0, Outcome::Admission).unwrap();
    let prices = Prices {
        retry: 4,
        byte: 0,
        unit: 1,
    };
    assert_eq!(
        landing.measured(prices),
        Err(morph_control::interference::Error::Stopped(
            Outcome::Admission
        ))
    );
}

// A sensor can tell whether the next two pairs hit the same list. In
// this experiment the two traffic patterns have equal mass. Price the
// reading before deciding to split, including a late reply that tells
// us nothing. Rows are joint losses, not frequencies inferred from Git.
fn buy_traffic_read(cross: [u64; 2], same: [u64; 2]) {
    use morph::paid_read::price_read;
    let perfect = price_read(&[cross, same], 2, 1).unwrap();
    assert_eq!(perfect.stop, (cross[0] + same[0]).min(cross[1] + same[1]));
    assert_eq!(perfect.informed, cross[1] + same[0]);
    assert!(perfect.buy);
    let missing = [cross[0] + same[0], cross[1] + same[1]];
    let intermittent = price_read(&[cross, same, missing], 4, 1).unwrap();
    assert_eq!(intermittent.stop - intermittent.informed, 4);
    assert!(!intermittent.buy);
    println!("traffic read: perfect={perfect:?} half late={intermittent:?}");
}

fn main() {
    fs::create_dir_all("fixture/tests/groups").unwrap();
    env::set_current_dir("fixture").unwrap();
    fs::write(
        "Cargo.toml",
        "[workspace]\n[package]\nname='routes-fixture'\nversion='0.0.0'\nedition='2024'\n",
    )
    .unwrap();
    fs::write("tests/canary.rs", "#[test] fn other() {}\n").unwrap();
    git(&["init", "-q"]);
    git(&["config", "user.email", "trial@example.invalid"]);
    git(&["config", "user.name", "trial"]);
    for reverse in [false, true] {
        compare(Register, Move, false, reverse);
        let cross = compare(Register, Split, false, reverse);
        let same = compare(Register, Split, true, reverse);
        buy_traffic_read(cross, same);
        compare(Compact, Format, false, reverse);
        compare(Long, Halves, false, reverse);
        admission(reverse);
    }
    renamed_site();
}
