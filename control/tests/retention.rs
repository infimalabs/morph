//! Generated capture and build directories only; no proof or cache authority.

#[path = "retention/policy.rs"]
mod policy;
#[cfg(unix)]
mod support;

use policy::{Item, exhaustive, priced};

#[test]
fn retention_choices_match_complete_subsets() {
    let mut items = [
        Item {
            bytes: 5,
            saved: Some(14),
            movement: 2,
            protected: false,
            domains: 0,
        },
        Item {
            bytes: 3,
            saved: Some(9),
            movement: 1,
            protected: false,
            domains: 0,
        },
        Item {
            bytes: 4,
            saved: Some(5),
            movement: 1,
            protected: false,
            domains: 0,
        },
        Item {
            bytes: 2,
            saved: None,
            movement: 1,
            protected: false,
            domains: 0,
        },
    ];
    for reversed in [false, true] {
        if reversed {
            items.reverse();
        }
        for cap in 0..=17 {
            assert_eq!(
                priced(&items, cap, 2).ok().map(|p| p.keep),
                exhaustive(&items, cap, 2)
            );
        }
    }
    items[0].domains = 1;
    items[1].domains = 1;
    assert_eq!(
        priced(&items, 17, 2),
        Err(morph_control::plan::Error::Overlap)
    );
}

#[cfg(unix)]
mod disposable {
    use super::support::{Scratch, run, source};
    use std::{env, fs, path::PathBuf, process::Command};

    fn piece<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
        let text = &text[text.find(start).unwrap()..];
        &text[..text.find(end).unwrap()]
    }

    fn capture_code(output: &str) -> String {
        let captures = piece(output, "pub(crate) struct Captures", "impl Captures");
        let scratch = piece(
            output,
            "    /// Captures outside",
            "/// Cargo's machine-readable",
        );
        let fold = piece(
            output,
            "fn publish_capture_to",
            "/// The end of a captured output",
        );
        format!(
            "use std::{{fs, path::{{Path, PathBuf}}, time::Duration}};\n\
             {captures}impl Captures {{\n{scratch}{}",
            fold.replacen(
                "fn publish_capture_to",
                "pub(super) fn publish_capture_to",
                1
            )
        )
    }

    fn capture_variant(original: &str) -> String {
        let sort = original.find("    captures.sort();").unwrap();
        format!(
            "{}    super::captures::prune(captures, keep, now, max_age, max_bytes, policy);\n}}\n",
            original[..sort]
                .replace(
                    "    max_bytes: u64,\n",
                    "    max_bytes: u64,\n    policy: &super::captures::Policy<'_>,\n",
                )
                .replace(
                    "now, max_age, max_bytes);",
                    "now, max_age, max_bytes, policy);"
                )
                .replace("let mut captures = entries", "let captures = entries")
        )
    }

    fn build_code(cargo: &str, ranked: bool, no_follow: i32) -> String {
        let mut source = cargo
            .replace("use serde::Serialize;\n", "")
            .replace(", Serialize", "")
            .replace("#[serde(rename_all = \"kebab-case\")]\n", "")
            .replace("    #[serde(skip)]\n", "")
            .replace("use sill::authority::", "use crate::authority::")
            .replace("libc::O_NOFOLLOW", &no_follow.to_string())
            .replace("#[cfg(test)]\nmod tests;\n", "");
        source.push_str("\npub(super) fn remove_refilled(path: &Path) -> io::Result<()> { remove_if_empty(path) }\n");
        if ranked {
            let old = piece(&source, "    let mut order =", "    let mut emptied");
            // The actual lock, age check and removal stay below this hook. A
            // stale plan refuses rather than spilling into an unpriced unit.
            source = source.replacen(
                old,
                "    let order = super::builds::offer(footprint, now)?;\n",
                1,
            );
            let kept = "        let mut keep = unit";
            assert!(source.contains(kept));
            source = source.replacen(
                kept,
                "        super::builds::revalidate(unit)?;\n        let mut keep = unit",
                1,
            );
        }
        source
    }

    fn occupancy(ops: &str, base: &str) -> String {
        let identity = piece(base, "pub struct FileObject", "impl FileObject");
        let result = piece(
            base,
            "pub struct Occupancy",
            "/// The occupancy of the entry",
        );
        let blocks = piece(ops, "const BLOCK_BYTES", "const NANOSECONDS");
        let measure = piece(ops, "pub(super) fn occupancy", "pub(super) fn is_link_like");
        let object = piece(ops, "fn object(", "pub(super) fn open_unfollowed");
        format!(
            "use std::{{fs::Metadata, path::Path, os::unix::fs::MetadataExt, io, time::{{Duration, SystemTime, UNIX_EPOCH}}}};\n#[derive(Copy, Clone, Eq, PartialEq, Hash)]\n{identity}\n{result}\n{blocks}{measure}{object}"
        )
    }

    fn no_follow(dir: &std::path::Path) -> i32 {
        fs::write(
            dir.join("flags.c"),
            "#include <fcntl.h>\n#include <stdio.h>\nint main(void) { printf(\"%d\\n\", O_NOFOLLOW); }\n",
        )
        .unwrap();
        run(Command::new("cc")
            .current_dir(dir)
            .args(["flags.c", "-o", "flags"]));
        run(&mut Command::new(dir.join("flags")))
            .trim()
            .parse()
            .unwrap()
    }

    #[test]
    #[ignore = "requires MORPH_RUNNER_SOURCE at the pinned consumer commit and a Unix C compiler"]
    fn replay_retention() {
        let root =
            PathBuf::from(env::var_os("MORPH_RUNNER_SOURCE").expect("set MORPH_RUNNER_SOURCE"));
        let output = source(&root, "spice/src/gate_command/output.rs");
        let cargo = source(&root, "spice/src/cargo_output.rs");
        let dir = env::temp_dir().join(format!("morph-retention-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let scratch = Scratch(dir);
        let dir = &scratch.0;
        let no_follow = no_follow(dir);
        let manifest = format!(
            "[package]\nname='retention-trial'\nversion='0.0.0'\nedition='2024'\npublish=false\n\
             [[bin]]\nname='retention-trial'\npath='main.rs'\n[workspace]\n\
             [dependencies.morph-control]\npath={:?}\n",
            env!("CARGO_MANIFEST_DIR")
        );
        let old_capture = capture_code(&output);
        let symbols = "\n#[allow(dead_code)] mod capture_old;\n#[allow(dead_code)] mod capture_new;\n#[allow(dead_code)] mod build_old;\n#[allow(dead_code)] mod build_new;\nmod authority;\n";
        for (name, contents) in [
            ("Cargo.toml", manifest),
            (
                "main.rs",
                format!("{}{symbols}", include_str!("retention/runner.rs")),
            ),
            ("policy.rs", include_str!("retention/policy.rs").into()),
            ("captures.rs", include_str!("retention/captures.rs").into()),
            ("builds.rs", include_str!("retention/builds.rs").into()),
            ("capture_new.rs", capture_variant(&old_capture)),
            ("capture_old.rs", old_capture),
            ("build_old.rs", build_code(&cargo, false, no_follow)),
            ("build_new.rs", build_code(&cargo, true, no_follow)),
            (
                "authority.rs",
                occupancy(
                    &source(&root, "sill/src/authority/unix.rs"),
                    &source(&root, "sill/src/authority.rs"),
                ),
            ),
        ] {
            fs::write(dir.join(name), contents).unwrap();
        }
        print!(
            "{}",
            run(Command::new(env!("CARGO"))
                .current_dir(dir)
                .env("CARGO_TARGET_DIR", dir.join("target"))
                .args(["run", "--offline", "--quiet", "--", "./fixtures"]))
        );
    }
}
