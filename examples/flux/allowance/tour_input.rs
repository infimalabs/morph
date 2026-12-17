//! Acquire clean and stale verdicts from the real tour before replay. The
//! chooser receives settled per-check outcomes, never the injected fault ID.
use super::traces::CASES;
use std::process::Command;

pub(super) struct Revision {
    pub(super) file: i8,
    pub(super) red: u8,
}

pub(super) type Traces = [Vec<Revision>; CASES.len()];

pub(super) fn traces(caught: [bool; 3]) -> Traces {
    CASES.map(|(_, trace)| {
        trace
            .iter()
            .map(|&(file, stale)| {
                let red = caught.iter().enumerate().fold(0, |mask, (id, &failed)| {
                    mask | (u8::from(failed && stale == id as i8) << id)
                });
                Revision { file, red }
            })
            .collect()
    })
}

pub(super) fn observe() -> Traces {
    let output = Command::new("cargo")
        .current_dir(crate::week::checkout_root())
        .args([
            "run",
            "--quiet",
            "--locked",
            "--offline",
            "--release",
            "--example",
            "tour",
            "--",
            "--allowance-fixtures",
        ])
        .output()
        .expect("run the tour fixtures");
    assert!(
        output.status.success(),
        "tour fixtures: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = std::str::from_utf8(&output.stdout).expect("fixture output");
    let mut rows = stdout.lines();
    let caught = std::array::from_fn(|_| match rows.next() {
        Some("1") => true,
        Some("0") => false,
        _ => panic!("missing fixture verdict"),
    });
    assert!(rows.next().is_none(), "unexpected fixture output");
    traces(caught)
}
