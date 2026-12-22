//! Measure a prepared edit before composing it, without claiming admission.

#[path = "preview/controls.rs"]
mod controls;
#[path = "preview/pinned.rs"]
mod pinned;
#[allow(dead_code)]
mod support;
#[path = "preview/transport.rs"]
mod transport;

use std::{env, fs, path::Path, process::Command};
use support::Scratch;

const PATH: &str = "windows/src/bin/windows-hosted/main.rs";
const REVISIONS: [&str; 4] = [
    "06381929a990aca641a31bbbb12683140f3ea5a5",
    "170f9146fc752ae718d9ffb9c4aaa9627389c929",
    "ac8fbd1dca1bf3b356c7566aa38df0c9e8daf574",
    "b97c3ef422aa9cddc53aa9e28b887b78ab161925",
];
const ORDERS: [[usize; 3]; 6] = [
    [1, 2, 3],
    [1, 3, 2],
    [2, 1, 3],
    [2, 3, 1],
    [3, 1, 2],
    [3, 2, 1],
];
const BASE: [usize; 2] = [1000, 80_000];
const FLEX: [usize; 2] = [1500, 120_000];
type Shape = [usize; 2];

fn shape(bytes: &[u8]) -> Option<Shape> {
    let mut text = str::from_utf8(bytes).ok()?.chars().peekable();
    let mut rows = 0;
    let mut tail = false;
    while let Some(ch) = text.next() {
        if ch == '\0' {
            return None;
        }
        tail = !matches!(ch, '\n' | '\r' | '\x0b'..='\x0c' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}');
        if !tail {
            rows += 1;
            if ch == '\r' && text.peek() == Some(&'\n') {
                text.next();
            }
        }
    }
    Some([rows + usize::from(tail), bytes.len()])
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Scope<'a> {
    path: &'a str,
    policy: u32,
    latch: Option<[bool; 2]>,
    committed: Option<Shape>,
}

impl Scope<'_> {
    fn crosses(self, observed: Shape) -> Option<[bool; 2]> {
        let latched = self.latch?;
        let committed = self.committed?;
        Some(std::array::from_fn(|i| {
            let sticky = latched[i] || (committed[i] > FLEX[i] && committed[i] != observed[i]);
            observed[i] > if sticky { BASE[i] } else { FLEX[i] }
        }))
    }
}

// Base evidence is an exact ordered path+blob in the host. This witness uses
// byte equality, not sizes or an invented hash; its inspected bytes are billed.
#[derive(Clone, Copy, Debug)]
struct Forecast<'a> {
    scope: Scope<'a>,
    before: &'a [u8],
    after: Shape,
}

impl<'a> Forecast<'a> {
    fn measure(scope: Scope<'a>, before: &'a [u8], after: &[u8]) -> Option<Self> {
        shape(before)?;
        let after = shape(after)?;
        scope.crosses(after)?;
        Some(Self {
            scope,
            before,
            after,
        })
    }

    fn quote(self, scope: Scope<'_>, current: &[u8]) -> Option<Shape> {
        (self.scope == scope && self.before == current).then_some(self.after)
    }
}

fn scratch(name: &str) -> Scratch {
    let dir = env::temp_dir().join(format!("morph-preview-{}-{name}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    Scratch(dir)
}

fn merge(dir: &Path, current: &[u8], before: &[u8], after: &[u8]) -> Result<Vec<u8>, u8> {
    for (name, data) in [("current", current), ("before", before), ("after", after)] {
        fs::write(dir.join(name), data).unwrap();
    }
    let out = Command::new("git")
        .current_dir(dir)
        .args(["merge-file", "-p", "current", "before", "after"])
        .output()
        .unwrap();
    match out.status.code() {
        Some(0) => Ok(out.stdout),
        Some(count @ 1..=127) => Err(count.try_into().unwrap()),
        _ => panic!(
            "Git could not compose: {}",
            String::from_utf8_lossy(&out.stderr)
        ),
    }
}

fn blob(repo: &Path, rev: &str) -> Vec<u8> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args([
            "--no-replace-objects",
            "--no-lazy-fetch",
            "cat-file",
            "blob",
            &format!("{rev}:{PATH}"),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{rev}:{PATH}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE with historical Git objects and offline Gate deps"]
fn historical_windows_orders() {
    let dir = scratch("history");
    let path = &dir.0;
    let repo = env::var_os("MORPH_RUNNER_SOURCE").expect("set MORPH_RUNNER_SOURCE");
    let files = REVISIONS.map(|rev| blob(Path::new(&repo), rev));
    let observed = files.each_ref().map(|data| shape(data).unwrap());
    assert_eq!(
        observed,
        [[1486, 58231], [1499, 58968], [1487, 58502], [1495, 58764]]
    );
    let scope = Scope {
        path: PATH,
        policy: 1,
        latch: Some([false; 2]),
        committed: Some(observed[0]),
    };
    let forecasts = std::array::from_fn::<_, 3, _>(|i| {
        Forecast::measure(scope, &files[i], &files[i + 1]).unwrap()
    });
    let mut cases = pinned::Cases::new(path);
    cases.record(&files[0], Some(observed[0]));
    let mut total = [0; 3]; // Attempts, conflicts and exact pre-merge forecasts.
    let peaks = [
        [1499, 58968],
        [1507, 59230],
        [1495, 58764],
        [1495, 58764],
        [1507, 59230],
        [1495, 58764],
    ];
    for (order, want_peak) in ORDERS.into_iter().zip(peaks) {
        let mut current = files[0].clone();
        let mut peak = observed[0];
        let mut crossing = None;
        let mut steps = Vec::new();
        for (offset, i) in order.into_iter().enumerate() {
            let quote = forecasts[i - 1].quote(scope, &current);
            total[0] += 1;
            match merge(path, &current, &files[i - 1], &files[i]) {
                Ok(next) => {
                    let seen = shape(&next).unwrap();
                    if let Some(predicted) = quote {
                        assert_eq!(predicted, seen);
                        total[2] += 1;
                    }
                    cases.record(&next, Some(seen));
                    for i in 0..2 {
                        peak[i] = peak[i].max(seen[i]);
                    }
                    let excess = scope.crosses(seen).unwrap();
                    if excess.into_iter().any(|hit| hit) {
                        crossing.get_or_insert(offset + 1);
                    }
                    steps.push((Some(seen), quote));
                    current = next;
                }
                Err(conflicts) => {
                    total[1] += 1;
                    println!("{order:?} step {}: {conflicts} conflict(s)", offset + 1);
                    steps.push((None, quote));
                    break;
                }
            }
        }
        let identical = current == files[3];
        println!(
            "{order:?}: steps {steps:?}, first crossing {crossing:?}, peak {peak:?}, final equal {identical}"
        );
        assert!(identical);
        assert_eq!(
            (peak, crossing),
            (want_peak, (want_peak[0] > FLEX[0]).then_some(2))
        );
    }
    assert_eq!(total, [18, 0, 5]);
    println!("{total:?} attempts/conflicts/exact-base forecasts");
    controls::record_cases(path, &mut cases);
    pinned::run(path, Path::new(&repo), cases);
}
