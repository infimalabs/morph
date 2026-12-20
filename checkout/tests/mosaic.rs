//! Builds the pinned renderer in a fresh disposable directory. Run the browser
//! exercise separately against the loopback preview of the emitted build.

use std::{
    env, fs,
    path::Path,
    process::{Command, Stdio},
    time::Instant,
};

#[allow(dead_code)]
mod support;
use support::{PIN, kernel, mount as mount_host};

fn run(command: &mut Command) {
    assert!(command.status().unwrap().success(), "{command:?} failed");
}

fn rewrite(path: &Path, rules: &[(&str, &str)]) {
    let mut source = fs::read_to_string(path).unwrap();
    for (before, after) in rules {
        assert_eq!(source.matches(before).count(), 1, "{path:?}: {before}");
        source = source.replace(before, after);
    }
    fs::write(path, source).unwrap();
}

fn export(source: &Path, scratch: &Path) {
    fs::create_dir(scratch).unwrap();
    let mut archive = Command::new("git")
        .arg("-C")
        .arg(source)
        .args(["--no-replace-objects", "archive", PIN])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let extract = Command::new("tar")
        .args(["-xf", "-", "-C"])
        .arg(scratch)
        .stdin(archive.stdout.take().unwrap())
        .status()
        .unwrap();
    assert!(archive.wait().unwrap().success(), "cannot export {PIN}");
    assert!(extract.success(), "cannot extract {PIN}");
}

fn mount(app: &Path) {
    rewrite(
        &app.join("Cargo.toml"),
        &[(
            "[dependencies]\n",
            &format!(
                "[features]\nmorph-probe = ['dep:morph']\n\n[dependencies]\nmorph = {{ path = {:?}, default-features = false, optional = true }}\n",
                kernel()
            ),
        )],
    );
    rewrite(
        &app.join("src/mosaic.rs"),
        &[(
            "use std::cmp::Reverse;",
            "#[cfg(any(test, target_arch = \"wasm32\"))]\n#[path = \"probe_policy.rs\"]\npub(crate) mod probe_policy;\nuse std::cmp::Reverse;",
        )],
    );
    fs::write(
        app.join("src/probe_policy.rs"),
        include_str!("mosaic/policy.rs"),
    )
    .unwrap();
    fs::write(
        app.join("src/browser/watchband/probe_fixture.rs"),
        include_str!("mosaic/fixture.rs"),
    )
    .unwrap();
    rewrite(
        &app.join("src/browser/watchband.rs"),
        &[("mod mosaic_view;", "pub(super) mod mosaic_view;")],
    );
    rewrite(
        &app.join("src/browser.rs"),
        &[(
            "    yew::Renderer::<AppRouter>::with_root(root).render();",
            "    yew::Renderer::<watchband::mosaic_view::ProbeFixture>::with_root(root).render();",
        )],
    );
    rewrite(
        &app.join("index.html"),
        &[(
            r#"<link data-trunk rel="rust">"#,
            r#"<link data-trunk rel="rust">
<style>
body { margin: 0; }
#probe-controls { display: flex; gap: 0.5rem; padding: 0.5rem; }
#probe-host { width: min(100vw, 1800px); height: 520px; }
#probe-host[data-narrow="true"] { width: min(100vw, 420px); }
</style>"#,
        )],
    );
    // The production router and connection remain unmounted in this fixture.
    let admission = mount_host(&app.join("src"), &["admission"]);
    rewrite(
        &app.join("src/lib.rs"),
        &[(
            "mod browser;",
            &format!(
                "#[allow(dead_code, unused_imports)]\nmod browser;\n#[cfg(all(feature = \"morph-probe\", any(test, target_arch = \"wasm32\")))]{admission}"
            ),
        )],
    );
}

fn attach_probe(app: &Path) {
    rewrite(
        &app.join("src/browser/watchband/mosaic_view.rs"),
        &[
            (
                "use super::*;",
                "#[path = \"probe_fixture.rs\"]\nmod probe_fixture;\npub(in crate::browser) use probe_fixture::ProbeFixture;\nuse super::*;",
            ),
            (
                "            spans: Vec::with_capacity",
                "            frontier_reads: 0,\n            spans: Vec::with_capacity",
            ),
            (
                "    for span in geometry.normal_spans().skip(1) {",
                "    let policy = probe_fixture::policy();\n    for span in geometry.normal_spans().skip(1) {",
            ),
            (
                "&& f64::from(item.heights[0]) >= crate::mosaic::TALL_THRESHOLD_PX)",
                "&& policy.measure(&geometry, &item.heights))",
            ),
            (
                "    measure_pending_tier(&mut pending, |item| {\n        item.latched_span",
                "    for item in &mut pending { item.frontier_reads = item.heights.len(); }\n    measure_pending_tier(&mut pending, |item| {\n        item.latched_span",
            ),
            (
                "    heights: Vec<i32>,",
                "    heights: Vec<i32>,\n    frontier_reads: usize,",
            ),
            (
                "        } else {\n            crate::mosaic::span_candidates(geometry, measured_height)",
                "        } else if policy != crate::mosaic::probe_policy::Policy::Original {\n            crate::mosaic::probe_policy::admitted(geometry, &self.heights[..self.frontier_reads])\n        } else {\n            crate::mosaic::span_candidates(geometry, measured_height)",
            ),
            (
                "    let measured = pending\n",
                "    probe_fixture::record(&document, &pending);\n    let measured = pending\n",
            ),
            (
                ".map(|item| item.finish(width, &geometry))",
                ".map(|item| item.finish(width, &geometry, policy))",
            ),
            (
                "fn finish(self, width: i32, geometry: &crate::mosaic::Geometry)",
                "fn finish(self, width: i32, geometry: &crate::mosaic::Geometry, policy: crate::mosaic::probe_policy::Policy)",
            ),
        ],
    );
}

fn build(app: &Path, output: &Path, name: &str, features: &[&str]) {
    let start = Instant::now();
    let dist = output.join(name);
    run(Command::new("trunk")
        .current_dir(app)
        .args(["build", "--offline", "--dist"])
        .arg(&dist)
        .args(features));
    let bytes: u64 = fs::read_dir(dist)
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "wasm"))
        .map(|entry| entry.metadata().unwrap().len())
        .sum();
    assert!(bytes > 0, "{name} did not emit Wasm");
    println!(
        "{name}: {bytes} Wasm bytes, {:?} (build-order dependent)",
        start.elapsed()
    );
}

#[test]
#[ignore = "requires a local pinned consumer, offline dependencies, Trunk, and wasm-bindgen"]
fn prepare_pinned_mosaic() {
    let source = fs::canonicalize(env::var_os("MORPH_RUNNER_SOURCE").unwrap()).unwrap();
    let requested = env::current_dir()
        .unwrap()
        .join(env::var_os("MORPH_MOSAIC_OUTPUT").unwrap());
    let output = fs::canonicalize(requested.parent().unwrap())
        .unwrap()
        .join(requested.file_name().unwrap());
    assert!(
        !output.starts_with(&source),
        "output must be outside the source checkout"
    );
    fs::create_dir(&output).unwrap();
    let scratch = output.join("source");
    export(&source, &scratch);
    let app = scratch.join("app");
    mount(&app);
    attach_probe(&app);
    run(Command::new(env!("CARGO")).current_dir(&scratch).args([
        "test",
        "--offline",
        "-p",
        "app",
        "--lib",
        "--features",
        "morph-probe",
        "probe_plateau_and_floor",
        "--",
        "--nocapture",
    ]));
    build(&app, &output, "direct", &[]);
    build(&app, &output, "imported", &["--features", "morph-probe"]);
}
