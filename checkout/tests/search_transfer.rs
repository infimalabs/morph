use std::{fs, process::Command};

#[allow(dead_code)]
mod support;
use support::{Scratch, kernel, run};

#[test]
fn standalone_paused_scans_cross_a_process_boundary() {
    let root = std::env::temp_dir().join(format!("morph-search-transfer-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let scratch = Scratch(root);
    let dir = &scratch.0;
    let src = dir.join("src");
    fs::create_dir(&src).unwrap();
    let morph = kernel().canonicalize().unwrap();
    fs::write(dir.join("Cargo.toml"), format!("[package]\nname='search-caller'\nversion='0.0.0'\nedition='2024'\n\n[dependencies]\nmorph = {{ path = {morph:?}, default-features = false }}\n\n[workspace]\n")).unwrap();
    for (name, code) in [
        ("main.rs", include_str!("search_transfer/consumer.rs")),
        ("image.rs", include_str!("search_transfer/image.rs")),
        ("host.rs", include_str!("search_transfer/host.rs")),
    ] {
        fs::write(src.join(name), code).unwrap();
    }
    let cargo = || {
        let mut cmd = Command::new(env!("CARGO"));
        cmd.current_dir(dir)
            .env("CARGO_TARGET_DIR", dir.join("target"));
        cmd
    };
    run(cargo().args(["generate-lockfile", "--offline"]));
    let tree = run(cargo().args([
        "tree",
        "--offline",
        "--locked",
        "-e",
        "features",
        "--prefix",
        "none",
    ]));
    assert_eq!(
        tree,
        format!(
            "search-caller v0.0.0 ({})\nmorph v{} ({})\n",
            dir.canonicalize().unwrap().display(),
            env!("CARGO_PKG_VERSION"),
            morph.display()
        )
    );
    run(cargo().args(["run", "--offline", "--locked", "--quiet", "--", "save"]));
    print!(
        "{}",
        run(cargo().args(["run", "--offline", "--locked", "--quiet", "--", "resume"]))
    );
}
