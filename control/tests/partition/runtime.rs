use morph::partition::ordered::Cut;
use morph_control::partition::{Estimate, partition};
use morph_control::retry::{Error as EvidenceError, Evidence, Outcome as ChildOutcome, Target};
use std::process::{Command, Stdio};
use std::time::Instant;

const DISPATCH_MS: u64 = 3;
type Record = Evidence<REPLAY_TARGETS>;
type Subjects = [Target; REPLAY_TARGETS];
type Cuts = Vec<Vec<usize>>;
type Inputs = Vec<(String, Vec<u8>)>;

fn inputs(root: &Path, inventory: &Inventory, pkg: &PackageInventory) -> Inputs {
    let roots = BTreeSet::from([pkg.root.clone()]);
    selected_package_input_paths(
        inventory,
        root,
        &roots,
        &["Cargo.lock".into(), "notes".into()],
        &[],
    )
    .unwrap()
    .into_iter()
    .map(|path| {
        let bytes = fs::read(root.join(&path)).unwrap();
        (path, bytes)
    })
    .collect()
}

fn indices(group: &PackageInventory) -> Vec<usize> {
    group
        .targets
        .iter()
        .map(|t| t.name[1..].parse().unwrap())
        .collect()
}

fn priced(record: &Record, subjects: &Subjects) -> Option<Cuts> {
    let items = record.estimates(subjects).ok()?;
    let budget = SHARD_DEADLINE.as_millis().try_into().unwrap();
    let mut scratch = [Cut::default(); REPLAY_TARGETS];
    let mut cuts = partition(items, DISPATCH_MS, budget, &mut scratch)
        .ok()?
        .map(Iterator::collect)
        .collect::<Cuts>();
    cuts.push(vec![REPLAY_TARGETS]);
    Some(cuts)
}

fn admit(left: &Record, right: &Record, subjects: &Subjects) -> Option<Cuts> {
    // Agreement includes observations and scope, not just coincidentally equal cuts.
    if left.estimates(subjects).ok()? != right.estimates(subjects).ok()? {
        return None;
    }
    let proposed = priced(left, subjects)?;
    let peer = std::thread::scope(|s| s.spawn(|| priced(right, subjects)).join().unwrap());
    agree(proposed, peer)
}

fn agree(proposed: Cuts, peer: Option<Cuts>) -> Option<Cuts> {
    let peer = peer?;
    (proposed == peer).then_some(proposed)
}

fn target_set(input: u64) -> Subjects {
    std::array::from_fn(|id| Target {
        id: id as u64,
        input,
    })
}

struct Run<'a> {
    executable: &'a Path,
    records: [Record; 2],
    subjects: Subjects,
    clock: Instant,
    ticks: u64,
    starts: usize,
    repeated: usize,
}

impl Run<'_> {
    fn group(&mut self, group: &[usize], retry: Option<u64>) -> Option<(u64, usize)> {
        let id = self.records[0].watermark() + 1;
        if group != [REPLAY_TARGETS] {
            for record in &mut self.records {
                record.open(id, &self.subjects, group, retry).unwrap();
            }
        }
        let deadline = Instant::now() + SHARD_DEADLINE;
        for (prefix, &target) in group.iter().enumerate() {
            assert!(Instant::now() < deadline);
            let called = self.clock.elapsed().as_millis().try_into().unwrap();
            let name = format!("target{target:02}::t{target:02}");
            let status = Command::new(self.executable)
                .args(["--exact", &name])
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            if target != REPLAY_TARGETS {
                for record in &mut self.records {
                    record.start(id, target, called).unwrap();
                }
            }
            let output = status.wait_with_output().unwrap();
            let end: u64 = self.clock.elapsed().as_millis().try_into().unwrap();
            assert!(Instant::now() <= deadline);
            let stdout = String::from_utf8(output.stdout).unwrap();
            assert!(stdout.contains("running 1 test"), "{name}: {stdout}");
            self.starts += 1;
            self.ticks += end - called;
            let outcome = if output.status.success() {
                ChildOutcome::Passed
            } else {
                assert_eq!(output.status.code(), Some(101));
                ChildOutcome::Failed
            };
            if target != REPLAY_TARGETS {
                for record in &mut self.records {
                    record.finish(id, target, end, outcome).unwrap();
                }
            }
            if retry.is_some() && target == 2 {
                self.repeated += prefix;
            }
            if outcome == ChildOutcome::Failed {
                return Some((id, target));
            }
        }
        None
    }
}

fn run_children(
    root: &Path,
    inventory: &Inventory,
    original: &[PackageInventory],
    executable: &Path,
) {
    let a = &inventory.packages[0];
    let b = &inventory.packages[1];
    let captures = [inputs(root, inventory, a), inputs(root, inventory, b)];
    let original_ids = original.iter().map(identity).collect::<Vec<_>>();
    let base = original.iter().map(indices).collect::<Cuts>();
    assert_eq!(base.last().unwrap(), &[REPLAY_TARGETS]);
    let subjects = target_set(0);
    let mut run = Run {
        executable,
        subjects,
        records: std::array::from_fn(|_| Evidence::new(subjects, 0).unwrap()),
        clock: Instant::now(),
        ticks: 0,
        starts: 0,
        repeated: 0,
    };
    fs::write(root.join("fail-once"), "fixture fault consumed by t02").unwrap();
    for group in &base {
        if let Some((failed, target)) = run.group(group, None) {
            assert_eq!(target, 2);
            assert_eq!(
                run.records[0].estimates(&subjects).unwrap()[target],
                Estimate {
                    ticks: None,
                    retries: 0
                }
            );
            assert!(admit(&run.records[0], &run.records[1], &subjects).is_none());
            assert_eq!(run.group(group, Some(failed)), None);
        }
    }
    assert_eq!(run.records[0].estimates(&subjects).unwrap()[2].retries, 1);
    let chosen = admit(&run.records[0], &run.records[1], &subjects).unwrap();
    assert_eq!(chosen.last().unwrap(), &[REPLAY_TARGETS]);
    assert!(
        chosen[..chosen.len() - 1]
            .iter()
            .all(|group| !group.is_empty())
    );
    assert!(chosen.iter().flatten().copied().eq(0..=REPLAY_TARGETS));
    let divergent = if chosen.len() == 2 {
        (0..=REPLAY_TARGETS).map(|target| vec![target]).collect()
    } else {
        vec![(0..REPLAY_TARGETS).collect(), vec![REPLAY_TARGETS]]
    };
    assert!(agree(chosen.clone(), Some(divergent)).is_none());
    assert!(agree(chosen.clone(), None).is_none());
    let before = (run.starts, run.ticks, run.repeated, run.clock.elapsed());
    for group in &chosen {
        assert_eq!(run.group(group, None), None);
    }
    let different_ticks = u64::from(
        run.records[0].estimates(&subjects).unwrap()[0]
            .ticks
            .unwrap(),
    ) + 1;
    let missing = Evidence::new(subjects, 0).unwrap();
    assert!(admit(&run.records[0], &missing, &subjects).is_none());
    // A different sample fails agreement even if it would leave the same cut.
    let other = &mut run.records[1];
    let attempt = other.watermark() + 1;
    other.open(attempt, &subjects, &[0], None).unwrap();
    other.start(attempt, 0, 0).unwrap();
    other
        .finish(attempt, 0, different_ticks, ChildOutcome::Passed)
        .unwrap();
    assert!(admit(&run.records[0], &run.records[1], &subjects).is_none());
    assert_eq!(
        original.iter().map(identity).collect::<Vec<_>>(),
        original_ids
    );

    fs::write(root.join("notes"), "unchanged selected inputs").unwrap();
    assert_eq!(inputs(root, inventory, a), captures[0]);
    fs::write(root.join("a/shared.rs"), "// 1").unwrap();
    assert_ne!(inputs(root, inventory, a), captures[0]);
    assert_eq!(inputs(root, inventory, b), captures[1]);
    let changed = target_set(1); // Exact, distinct IDs for the two compared closures.
    assert_eq!(
        run.records[0].estimates(&changed),
        Err(EvidenceError::Scope)
    );
    assert_eq!(
        admit(&run.records[0], &run.records[1], &changed).unwrap_or_else(|| base.clone()),
        base
    );
    println!(
        "real calibration: {} starts, {} launch-to-exit ms, {} repeated prefix targets, elapsed {:?}; next run: {} starts, {} launch-to-exit ms",
        before.0,
        before.1,
        before.2,
        before.3,
        run.starts - before.0,
        run.ticks - before.1
    );
}
