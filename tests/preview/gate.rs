use crate::metrics::{
    MetricId, MetricKey, MetricStateBinding, ParserEvidence, ParserId, measure_file_shape,
    resolve_metric_rule,
};
use crate::state::{ActorInputs, BoundDecision, JudgedLatches, StateLedger};
use crate::{PolicyContext, RulePolicy, repository_rule_policy};
use std::{fs, path::Path};

const SOURCE: &str = "windows/src/bin/windows-hosted/main.rs";

fn bound(
    policy: &RulePolicy,
    latches: &JudgedLatches,
    path: &str,
    metric: MetricId,
    measured: u64,
    committed: u64,
) -> BoundDecision {
    let rule = resolve_metric_rule(policy, metric, &PolicyContext::new().with_path(path)).unwrap();
    let inherited = rule.changed_committed_ratchet_breach(Some(committed), measured);
    let binding = MetricStateBinding::new(
        metric,
        MetricKey::path(path).unwrap(),
        measured,
        ParserEvidence::Native {
            parser: ParserId::Utf8FileShapeV1,
        },
        rule,
    )
    .unwrap();
    binding
        .observe_decision(latches, inherited, &ActorInputs::new(path).unwrap())
        .unwrap()
        .0
}

#[test]
fn measures_the_same_postimages() {
    let root = Path::new("preview-inputs");
    let index = fs::read_to_string(root.join("index")).unwrap();
    let policy = repository_rule_policy(None).unwrap();
    let clear = JudgedLatches::default();
    for (i, row) in index.lines().enumerate() {
        let bytes = fs::read(root.join(format!("{i}.rs"))).unwrap();
        let shaped = measure_file_shape(SOURCE, &bytes);
        if row == "-" {
            assert!(shaped.is_err(), "case {i}");
            continue;
        }
        let (lines, size) = row.split_once(' ').unwrap();
        let reading = shaped.unwrap();
        for (metric, observed, expected, baseline, cap) in [
            (MetricId::FileLines, reading.lines(), lines, 1486, 1500),
            (MetricId::FileBytes, reading.bytes(), size, 58231, 120000),
        ] {
            assert_eq!(
                observed,
                expected.parse::<u64>().unwrap(),
                "case {i}, {metric:?}"
            );
            let decision = bound(&policy, &clear, SOURCE, metric, observed, baseline);
            assert_eq!(decision.active_limit(), cap);
            assert_eq!(decision.over_limit(), observed > cap);
        }
    }
    println!(
        "{} postimages checked by pinned Gate",
        index.lines().count()
    );
}

#[test]
fn independent_file_limits_and_inherited_debt() {
    let policy = repository_rule_policy(None).unwrap();
    let ledger: StateLedger = serde_json::from_str(
        r#"{
        "version":1,"latches":[{"kind":"file_loc","key":{"path":"before.rs"}}],
        "origins":[{"latch":{"kind":"file_loc","key":{"path":"before.rs"}},"at":1.0,
                    "measured":1507,"base_limit":1000}],"claims":[]
    }"#,
    )
    .unwrap();
    let previously_latched = JudgedLatches::new(&ledger, 4.0);
    let clear = JudgedLatches::default();
    let lines = |state: &JudgedLatches, path: &str, observed, committed| {
        bound(
            &policy,
            state,
            path,
            MetricId::FileLines,
            observed,
            committed,
        )
    };
    let measure = |lines: usize, bytes: usize| {
        let mut input = vec![b'\n'; lines];
        input.splice(..0, std::iter::repeat_n(b'x', bytes - lines));
        measure_file_shape("before.rs", &input).unwrap()
    };
    for (rows, bytes, exceeds) in [
        (1500, 120000, [false, false]),
        (1501, 120000, [true, false]),
        (1500, 120001, [false, true]),
    ] {
        let n = measure(rows, bytes);
        let l = lines(&clear, n.path(), n.lines(), 900);
        let b = bound(
            &policy,
            &clear,
            n.path(),
            MetricId::FileBytes,
            n.bytes(),
            900,
        );
        assert_eq!([l.over_limit(), b.over_limit()], exceeds);
        assert_eq!(l.elastic_breach(), exceeds[0]);
        assert_eq!(b.elastic_breach(), exceeds[1]);
    }
    let held = lines(&previously_latched, "before.rs", 1495, 1486);
    assert!(held.over_limit());
    assert_eq!(held.active_limit(), 1000);
    assert_eq!(held.inherited().unwrap().age_seconds(), Some(3));
    assert!(!lines(&clear, "before.rs", 1495, 1486).over_limit());
    // A different path has no right to reuse the old binding. A mapped rename
    // must bring its own reconciled path-qualified ledger, not the old quote.
    assert!(!lines(&previously_latched, "after.rs", 1495, 1486).over_limit());
    let healed = lines(&previously_latched, "before.rs", 1000, 1507);
    assert_eq!(healed.latch_transition().as_str(), "healed");
    assert!(!healed.over_limit());
    let inherited = lines(&clear, "before.rs", 1495, 1507);
    assert!(inherited.over_limit());
    assert_eq!(inherited.inherited().unwrap().age_seconds(), None);
    // A read-only check does not change what the next run starts with.
    assert_eq!(lines(&previously_latched, "before.rs", 1495, 1486), held);
}
