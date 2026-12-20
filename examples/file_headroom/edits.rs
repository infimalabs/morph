//! Opt-in experiment: materialize only a pinned, disposable source tree.
use std::{fs, path::Path, process::Command};

const PIN: &str = "51b79dc9972c2654c6c4e36691608b2bbe5a9747";
const ROOT: &str = "tests/research_witnesses.rs";
const MAIN: &str = "tests/research_witnesses/main.rs";
const LEFT: &str = "tests/research_witnesses/a_m.rs";
const RIGHT: &str = "tests/research_witnesses/n_z.rs";
const MANIFEST: &str = "checkout/Cargo.toml";

fn run(dir: &Path, program: &str, args: &[&str]) -> String {
    let out = Command::new(program)
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{program} {args:?}: {}{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    String::from_utf8(out.stdout).unwrap()
}

// Edits replace one unique anchor. A conflict costs one new whole-file read
// and one retry on the winner, not a guessed number of developer minutes.
struct Edit<'a> {
    path: &'a str,
    old: &'a str,
    new: String,
}

impl Edit<'_> {
    fn apply(&self, base: &str) -> String {
        assert_eq!(base.matches(self.old).count(), 1);
        base.replace(self.old, &self.new)
    }
}

fn integrate(dir: &Path, a: &Edit<'_>, b: &Edit<'_>) -> usize {
    let first = dir.join(a.path);
    let second = dir.join(b.path);
    let base = fs::read_to_string(&second).unwrap();
    let theirs = b.apply(&base);
    let ours = a.apply(&fs::read_to_string(&first).unwrap());
    fs::write(&first, &ours).unwrap();
    if first != second {
        fs::write(second, theirs).unwrap();
        return 0;
    }
    fs::write(dir.join("base"), base).unwrap();
    fs::write(dir.join("theirs"), theirs).unwrap();
    let result = Command::new("git")
        .current_dir(dir)
        .args(["merge-file", "-p", a.path, "base", "theirs"])
        .output()
        .unwrap();
    match result.status.code() {
        Some(0) => {
            assert_eq!(result.stdout, b.apply(&ours).as_bytes());
            fs::write(first, result.stdout).unwrap();
            0
        }
        Some(1) => {
            let current = fs::read_to_string(&first).unwrap();
            fs::write(first, b.apply(&current)).unwrap();
            current.len()
        }
        _ => panic!("merge failed: {result:?}"),
    }
}

// Include a same-package nonuser. Report actual nonfresh units, not elapsed
// time; neither a Cargo invocation nor a new source path implies a rebuild.
fn build(dir: &Path, target: &str) -> String {
    let rows = run(
        dir,
        "cargo",
        &[
            "test",
            "--locked",
            "--offline",
            "--no-run",
            "--config=profile.test.opt-level=0",
            "--target-dir",
            "target",
            "--test",
            target,
            "--test",
            "ratio_record",
            "--message-format=json",
        ],
    );
    let mut artifacts = rows
        .lines()
        .filter(|s| s.contains("\"reason\":\"compiler-artifact\""));
    let dirty = artifacts.clone().filter(|s| s.contains("\"fresh\":false"));
    let nonuser = dirty
        .clone()
        .any(|s| s.contains("\"name\":\"ratio_record\""));
    let names = format!("\"name\":\"{target}\"");
    let row = artifacts.find(|s| s.contains(&names)).unwrap();
    println!("{target} rebuilt={} nonuser={nonuser}", dirty.count());
    // The temporary path must be printable without JSON escaping.
    let exe = row
        .split_once("\"executable\":\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    assert!(!exe.contains('\\'));
    exe.to_owned()
}

fn evidence(dir: &Path) -> (String, Vec<String>) {
    let exe = build(dir, "research_witnesses");
    let names = run(dir, &exe, &["--list"]);
    let mut selected = vec!["--exact", "--test-threads=1"];
    selected.extend(
        names
            .lines()
            .filter_map(|line| line.strip_suffix(": test"))
            .filter(|s| {
                ["traffic_pairs::", "traffic_shift::", "anonymous_cycle::"]
                    .iter()
                    .any(|m| s.starts_with(m))
            }),
    );
    let output = run(dir, &exe, &selected);
    let passed: Vec<_> = output
        .lines()
        .filter(|s| s.ends_with(" ... ok"))
        .map(str::to_owned)
        .collect();
    assert_eq!(passed.len(), 7);
    (names, passed)
}

fn registration(name: &str, layout: &str) -> Edit<'static> {
    let path = match layout {
        "original" => ROOT,
        "adjacent" => MAIN,
        _ if name < "n" => LEFT,
        _ => RIGHT,
    };
    let mut new = String::new();
    if path == ROOT {
        new = format!("#[path = \"research_witnesses/{name}.rs\"]\n");
    }
    let old = "// Next registration";
    new.push_str(&format!("mod {name};\n{old}"));
    Edit { path, old, new }
}

fn registries(dir: &Path) {
    let expected = evidence(dir);
    let original = fs::read_to_string(dir.join(ROOT)).unwrap();
    let mut body = String::new();
    let mut groups = [String::new(), String::new()];
    let mut lines = original.split_inclusive('\n');
    while let Some(line) = lines.next() {
        if line.starts_with("#[path = ") {
            let declaration = lines.next().unwrap();
            groups[usize::from(declaration >= "mod n")].push_str(declaration);
        } else {
            body.push_str(&line.replace("//!", "//"));
        }
    }
    let cargo = fs::read_to_string(dir.join(MANIFEST)).unwrap();
    for layout in ["original", "adjacent", "partitioned"] {
        if layout == "partitioned" {
            fs::write(dir.join(MANIFEST), &cargo).unwrap();
            fs::write(dir.join(ROOT), &original).unwrap();
            fs::remove_file(dir.join(MAIN)).unwrap();
            println!("restore original");
            assert_eq!(evidence(dir), expected);
        }
        println!("setup {layout}");
        if layout != "original" {
            fs::write(dir.join(MANIFEST), cargo.replace(ROOT, MAIN)).unwrap();
            fs::write(dir.join(ROOT), &body).unwrap();
        }
        if layout == "adjacent" {
            fs::write(
                dir.join(MAIN),
                format!(
                    "{}include!(\"../research_witnesses.rs\");\n",
                    groups.concat()
                ),
            )
            .unwrap();
        }
        if layout == "partitioned" {
            fs::write(dir.join(MAIN), "include!(\"a_m.rs\");\ninclude!(\"n_z.rs\");\ninclude!(\"../research_witnesses.rs\");\n").unwrap();
            fs::write(dir.join(LEFT), &groups[0]).unwrap();
            fs::write(dir.join(RIGHT), &groups[1]).unwrap();
        }
        assert_eq!(evidence(dir), expected);
        for name in ["anonymous_cycle", "traffic_shift"] {
            let a = registration(name, layout);
            let b = registration("traffic_pairs", layout);
            let mut paths = vec![a.path];
            if a.path != b.path {
                paths.push(b.path);
            }
            let saved: Vec<_> = paths
                .iter()
                .map(|p| fs::read_to_string(dir.join(p)).unwrap())
                .collect();
            for (first, second) in [(&a, &b), (&b, &a)] {
                for (&path, src) in paths.iter().zip(&saved) {
                    let mut base = src.clone();
                    for e in [&a, &b].into_iter().filter(|e| e.path == path) {
                        base = base.replace(e.new.strip_suffix(e.old).unwrap(), "");
                    }
                    fs::write(dir.join(path), base + a.old + "\n").unwrap();
                }
                let bytes = integrate(dir, first, second);
                println!("{layout} {name} retry bytes={bytes}");
                assert_eq!(bytes == 0, first.path != second.path);
                assert_eq!(evidence(dir), expected);
            }
            for (path, src) in paths.iter().zip(saved) {
                fs::write(dir.join(path), src).unwrap();
            }
        }
    }
}

const ARMS: usize = 24;
const OPERATIONS: usize = 96;
const DOMAIN: usize = 100;
const DISPATCH_EDITS: [usize; 2] = [10, 20];
const BODY_EDITS: [usize; 2] = [10, 80];

fn routine(dir: &Path, label: &str, source: &str, changes: [(&str, &str); 2], end: usize) {
    let path = "tests/routes.rs";
    let [a, b] = changes.map(|(old, new)| Edit {
        path,
        old,
        new: new.to_owned(),
    });
    let check = |edited: bool| {
        let exe = build(dir, "routes");
        let result = run(dir, &exe, &["--exact", "check", "--nocapture"]);
        let indices = if end == OPERATIONS {
            BODY_EDITS
        } else {
            DISPATCH_EDITS
        };
        let expected: Vec<_> = (0..DOMAIN)
            .map(|x| {
                if x >= end {
                    0
                } else {
                    x + usize::from(edited && indices.contains(&x))
                }
            })
            .collect();
        assert!(result.contains(&format!("routes={expected:?};")));
    };
    let base = format!(
        "{source}\n#[test] fn check() {{ println!(\"routes={{:?}};\", (0..{DOMAIN}).map(route).collect::<Vec<_>>()); }}\n"
    );
    fs::write(dir.join(path), &base).unwrap();
    check(false);
    for (first, second) in [(&a, &b), (&b, &a)] {
        fs::write(dir.join(path), &base).unwrap();
        let bytes = integrate(dir, first, second);
        println!("{label} retry bytes={bytes}");
        assert_eq!(bytes > 0, label == "dispatch");
        check(true);
    }
}

fn routines(dir: &Path) {
    let manifest = dir.join(MANIFEST);
    let cargo = fs::read_to_string(&manifest).unwrap();
    fs::write(
        manifest,
        cargo + "\n[[test]]\nname = \"routes\"\npath = \"../tests/routes.rs\"\n",
    )
    .unwrap();
    let arms = |from, end| {
        (from..end)
            .map(|i| format!("{i} => {i}, "))
            .collect::<String>()
    };
    let short = format!(
        "fn route(x: usize) -> usize {{ match x {{ {}_ => 0 }} }}",
        arms(0, ARMS)
    );
    let spaced = short.replace(", ", ",\n");
    let split = format!(
        "fn route(x: usize) -> usize {{ match x {{ {}_ => tail(x) }} }}\n\nfn tail(x: usize) -> usize {{ match x {{ {}_ => 0 }} }}",
        arms(0, ARMS / 2),
        arms(ARMS / 2, ARMS)
    );
    let long = |from, end| {
        (from..end)
            .map(|i| format!("    y += (x == {i}) as usize * {i};\n"))
            .collect::<String>()
    };
    let body = format!(
        "fn route(x: usize) -> usize {{\n    let mut y = 0;\n{}    y\n}}",
        long(0, OPERATIONS)
    );
    let halves = body.replace(
        "    y += (x == 48)",
        "    y + tail(x)\n}\nfn tail(x: usize) -> usize {\n    let mut y = 0;\n    y += (x == 48)",
    );
    for (label, src) in [
        ("dispatch", &short),
        ("spaced", &spaced),
        ("helpers", &split),
        ("dispatch", &short),
    ] {
        routine(
            dir,
            label,
            src,
            [("10 => 10,", "10 => 11,"), ("20 => 20,", "20 => 21,")],
            ARMS,
        );
    }
    for src in [&body, &halves, &body] {
        routine(
            dir,
            "body",
            src,
            [("* 10;", "* 11;"), ("* 80;", "* 81;")],
            OPERATIONS,
        );
    }
}

#[test]
#[ignore = "requires the pinned Git history, tar and a separate offline Cargo build"]
fn parallel_edits() {
    let dir = std::env::temp_dir().join(format!("morph-edits-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    let scratch = Scratch(dir);
    let dir = &scratch.0;
    let archive = dir.join("source.tar");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    run(
        root,
        "git",
        &[
            "--no-replace-objects",
            "archive",
            "-o",
            archive.to_str().unwrap(),
            PIN,
        ],
    );
    run(dir, "tar", &["xf", "source.tar"]);
    registries(dir);
    routines(dir);
}
