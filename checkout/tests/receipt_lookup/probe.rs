use super::{Fixture, authority, manifest, receipt};
use crate::GateId;
use crate::evidence_store::{
    ActionFingerprintAuthority, ActionFingerprintManifest, ActionIndex, ActionKey, AdmissionAction,
    EVIDENCE_STORE_VERSION, EvidenceStore, EvidenceStoreError, LeaseAcquisition, PassReceipt,
    PublicationJournal, PublicationJournalEntry, ReceiptExpectation, ReceiptId, derive_action_key,
    layout::{publish_json, publish_publication, read_index, trial_meter as meter},
};
use std::{
    fs,
    time::{Duration, SystemTime},
};
use wire::{Digest, Domain};

// Generated authority inputs and a report projection for the pinned classifier.
struct PreparedAction {
    action: String,
    action_key: ActionKey,
}

type ProveFailure = EvidenceStoreError;
impl ProveFailure {
    fn store(error: EvidenceStoreError) -> Self {
        error
    }
}

#[derive(Debug, Eq, PartialEq)]
struct ProveActionReport {
    action: String,
    action_key: ActionKey,
    receipt: ReceiptId,
}

impl ProveActionReport {
    fn present(action: String, action_key: ActionKey, receipt: ReceiptId) -> Self {
        Self {
            action,
            action_key,
            receipt,
        }
    }
}

const ACTIONS: [&str; 3] = [
    "cargo:test:fixture::lib:fixture",
    "formatters",
    "merge-integrity",
];
const REPORT_ORDER: [usize; 3] = [2, 1, 0];
const INVALID_AUTHORITY: &str = "gate-evidence::receipt-authority-mismatch";

struct Trial {
    _fixture: Fixture,
    store: EvidenceStore,
    passes: [PassReceipt; ACTIONS.len()],
    expected: Vec<ReceiptExpectation>,
    authority: ActionFingerprintAuthority,
}

impl Trial {
    fn new() -> Self {
        let fixture = Fixture::new("receipt-lookup-trial");
        let store = fixture.store();
        let passes = ACTIONS.map(|action| receipt(&derive_action_key(action.as_bytes()), b"pass"));
        let expected = ACTIONS
            .iter()
            .zip(&passes)
            .map(|(name, pass)| {
                ReceiptExpectation::new(
                    *name,
                    pass.action().clone(),
                    pass.action_spec().clone(),
                    pass.input_manifest().clone(),
                )
                .unwrap()
            })
            .collect();
        Self {
            _fixture: fixture,
            store,
            passes,
            expected,
            authority: authority(b"same input"),
        }
    }

    fn seed_manifest(&self) {
        self.store
            .publish_action_fingerprints(&manifest(
                self.authority.clone(),
                true,
                self.expected.clone(),
            ))
            .unwrap();
    }

    fn publish(&self, positions: &[usize]) {
        let peer = self._fixture.store();
        peer.publish_batch(positions.iter().map(|&i| &self.passes[i]))
            .unwrap();
    }

    fn index(&self, i: usize) -> std::path::PathBuf {
        self.store.layout.index_path(self.passes[i].action())
    }

    fn object(&self, i: usize) -> std::path::PathBuf {
        self.store.layout.object_path(&self.passes[i].id().unwrap())
    }

    fn ids(&self, actual: Vec<Option<AdmissionAction>>, hits: &[usize]) -> Vec<Option<ReceiptId>> {
        assert_eq!(actual.len(), ACTIONS.len());
        actual
            .into_iter()
            .enumerate()
            .map(|(i, entry)| {
                let expected = hits.contains(&i).then(|| self.passes[i].id().unwrap());
                let actual = entry.map(|entry| {
                    assert_eq!(entry.action(), ACTIONS[i]);
                    assert_eq!(entry.action_key(), self.passes[i].action());
                    entry.receipt().clone()
                });
                assert_eq!(actual, expected);
                actual
            })
            .collect()
    }

    fn exact(&self, label: &str, hits: &[usize]) {
        reset();
        let ids = self.ids(self.store.lookup_batch_exact(&self.expected).unwrap(), hits);
        println!("decision: {label} exact {ids:?}");
        self.bill(label, hits, ordinary_factor(), false);
    }

    fn fingerprint(&self, label: &str, hits: &[usize]) {
        reset();
        let resolution = self
            .store
            .lookup_fingerprint_receipts(&self.authority)
            .unwrap()
            .unwrap();
        let (files, bytes) = (resolution.files_read(), resolution.bytes_read());
        let (manifest, resolved) = resolution.into_parts();
        assert_eq!(manifest.actions(), self.expected);
        let ids = self.ids(resolved, hits);
        println!("decision: {label} fingerprint {ids:?}");
        let bill = self.bill(label, hits, 1, true);
        assert_eq!(
            files as usize,
            bill.iter().map(|entry| entry.reads).sum::<usize>()
        );
        assert_eq!(
            bytes as usize,
            bill.iter().map(|entry| entry.bytes).sum::<usize>()
        );
    }

    fn bill(
        &self,
        label: &str,
        hits: &[usize],
        reads_per_hit: usize,
        fingerprint: bool,
    ) -> [meter::Count; 4] {
        let bill = take(label);
        let indices = hits
            .iter()
            .map(|&i| fs::metadata(self.index(i)).unwrap().len() as usize)
            .sum();
        let receipts = hits
            .iter()
            .map(|&i| fs::metadata(self.object(i)).unwrap().len() as usize)
            .sum::<usize>();
        assert_eq!(bill[meter::INDEX], count(hits.len(), indices, hits.len()));
        let n = reads_per_hit * hits.len();
        assert_eq!(bill[meter::RECEIPT], count(n, reads_per_hit * receipts, n));
        for category in [meter::FINGERPRINT_INDEX, meter::FINGERPRINT_OBJECT] {
            let measured = bill[category];
            assert_eq!(measured, count(usize::from(fingerprint), measured.bytes, 0));
            assert_eq!(measured.bytes > 0, fingerprint);
        }
        bill
    }

    fn classify(&self, hits: &[usize], label: &str) {
        self.restore_manifest();
        reset();
        let (mut present, mut pending) = (Vec::new(), Vec::new());
        for i in 0..ACTIONS.len() {
            classify_prepared(
                &self.store,
                true,
                self.prepared(i),
                &mut present,
                &mut pending,
            )
            .unwrap();
        }
        present.sort_by(|a, b| proof_action_order(&a.action, &b.action));
        pending.sort_by(|a, b| proof_action_order(&a.action, &b.action));
        let want_present = REPORT_ORDER
            .into_iter()
            .filter(|i| hits.contains(i))
            .map(|i| {
                let prepared = self.prepared(i);
                ProveActionReport::present(
                    prepared.action,
                    prepared.action_key,
                    self.passes[i].id().unwrap(),
                )
            })
            .collect::<Vec<_>>();
        let want_pending = REPORT_ORDER
            .into_iter()
            .filter(|i| !hits.contains(i))
            .map(|i| ACTIONS[i])
            .collect::<Vec<_>>();
        let pending = pending
            .iter()
            .map(|entry| entry.action.as_str())
            .collect::<Vec<_>>();
        assert_eq!(present, want_present);
        assert_eq!(pending, want_pending);
        println!("decision: {label} present={present:?} pending={pending:?}");
        self.bill(label, hits, ordinary_factor(), false);
    }

    fn restore_manifest(&self) {
        reset();
        let restored = self
            .store
            .lookup_action_fingerprints(&self.authority)
            .unwrap()
            .unwrap();
        assert_eq!(restored.actions(), self.expected);
        self.bill("restore manifest", &[], 0, true);
    }

    fn prepared(&self, i: usize) -> PreparedAction {
        PreparedAction {
            action: ACTIONS[i].to_owned(),
            action_key: self.passes[i].action().clone(),
        }
    }

    fn require_error<T>(&self, label: &str, result: Result<T, EvidenceStoreError>, reason: &str) {
        let error = result.err().expect("expected refusal, not a miss");
        assert_eq!(error.reason(), reason);
        let detail = error
            .detail()
            .replace(self.store.root().to_str().unwrap(), "<store>");
        println!("decision: {label} {} {detail}", error.reason());
    }
}

fn ordinary_factor() -> usize {
    match std::env::var("MORPH_RECEIPT_TRIAL_ARM").as_deref() {
        Ok("original") => 2,
        Ok("paired") => 1,
        other => panic!("unexpected trial arm {other:?}"),
    }
}

fn count(reads: usize, bytes: usize, validations: usize) -> meter::Count {
    meter::Count {
        attempts: reads,
        reads,
        bytes,
        validations,
    }
}

fn reset() {
    meter::take();
}

fn take(label: &str) -> [meter::Count; 4] {
    let bill = meter::take();
    println!(
        "bill: {label} (action-index, receipt, fingerprint-index, fingerprint-object) {bill:?}"
    );
    bill
}

fn interleavings() {
    for outcome in ["still pending", "peer filled", "damaged"] {
        let t = Trial::new();
        reset();
        assert!(t.store.lookup(t.passes[1].action()).unwrap().is_none());
        t.bill("single miss", &[], 0, false);
        reset();
        assert!(
            t.store
                .lookup_fingerprint_receipts(&t.authority)
                .unwrap()
                .is_none()
        );
        t.bill("cold fingerprint miss", &[], 0, false);
        t.seed_manifest();
        t.exact("cold exact", &[]);
        t.publish(&[0, 2]);
        t.exact("middle hole", &[0, 2]);
        t.fingerprint("same first observation", &[0, 2]);
        // Each next operation acquires a new lock through the real store, like a peer.
        match outcome {
            "still pending" => t.classify(&[0, 2], outcome),
            "peer filled" => {
                t.publish(&[1]);
                t.classify(&[0, 1, 2], outcome);
            }
            "damaged" => {
                fs::write(t.object(0), b"damaged").unwrap();
                t.restore_manifest();
                let (mut reports, mut pending) = (Vec::new(), Vec::new());
                reset();
                let result =
                    classify_prepared(&t.store, true, t.prepared(0), &mut reports, &mut pending);
                t.require_error(outcome, result, "gate-evidence::receipt-digest-mismatch");
                assert!(reports.is_empty() && pending.is_empty());
                let bill = take(outcome);
                assert_eq!(bill[meter::INDEX].validations, 1);
                assert_eq!(bill[meter::RECEIPT], count(1, b"damaged".len(), 1));
                fs::write(t.object(0), t.passes[0].encode().unwrap()).unwrap();
                t.classify(&[0, 2], "retry after repair");
            }
            _ => unreachable!(),
        }
    }
    for hits in [&[0, 1][..], &[1, 2], &[0, 1, 2]] {
        let t = Trial::new();
        t.seed_manifest();
        t.publish(hits);
        t.exact("other hole or full", hits);
        t.fingerprint("other hole or full", hits);
        reset();
        let pass = t.store.lookup(t.passes[1].action()).unwrap().unwrap();
        assert_eq!(pass.id().unwrap(), t.passes[1].id().unwrap());
        t.bill("single hit", &[1], ordinary_factor(), false);
        reset();
        let index = t
            .store
            .with_lock(|layout| read_index(layout, t.passes[1].action()))
            .unwrap()
            .unwrap();
        assert_eq!(index.receipt, pass.id().unwrap());
        t.bill("index only", &[1], 1, false);
    }
}

fn authority_refusals(t: &Trial) {
    let incorrect = Digest::compute(Domain::GatePolicy, b"another authority");
    for (label, spec, manifest) in [
        ("spec", &incorrect, t.passes[0].input_manifest()),
        ("manifest", t.passes[0].action_spec(), &incorrect),
    ] {
        let mut expected = t.expected.clone();
        expected[0] = ReceiptExpectation::new(
            ACTIONS[0],
            t.passes[0].action().clone(),
            spec.clone(),
            manifest.clone(),
        )
        .unwrap();
        reset();
        t.require_error(
            label,
            t.store.lookup_batch_exact(&expected),
            INVALID_AUTHORITY,
        );
        t.bill(label, &[0], ordinary_factor(), false);
    }
}

fn refusals() {
    let t = Trial::new();
    t.seed_manifest();
    t.publish(&[0, 1, 2]);
    authority_refusals(&t);
    // A different bad record later in the vector must not replace the first error.
    fs::write(t.index(1), b"not an index").unwrap();
    let i = 0;
    let action = t.passes[i].action();
    let correct = ActionIndex::new(action.clone(), t.passes[i].id().unwrap());
    let wrong_object = ActionIndex::new(action.clone(), t.passes[2].id().unwrap());
    let wrong_body = ActionIndex::new(t.passes[2].action().clone(), correct.receipt.clone());
    for (label, index, reason, reads) in [
        (
            "index names wrong action",
            &wrong_body,
            "gate-evidence::index-action-mismatch",
            0,
        ),
        (
            "receipt names wrong action",
            &wrong_object,
            "gate-evidence::receipt-action-mismatch",
            1,
        ),
    ] {
        publish_json(&t.index(i), index).unwrap();
        reset();
        t.require_error(label, t.store.lookup_batch_exact(&t.expected), reason);
        let bill = take(label);
        assert_eq!(bill[meter::INDEX].validations, 1);
        assert_eq!(bill[meter::RECEIPT].reads, reads);
    }
    publish_json(&t.index(i), &correct).unwrap();
    reset();
    t.require_error(
        "malformed index",
        t.store.lookup_batch_exact(&t.expected),
        "gate-evidence::index-invalid",
    );
    let bill = take("malformed index");
    assert_eq!(bill[meter::INDEX].validations, 2);
    assert_eq!(bill[meter::RECEIPT].reads, ordinary_factor());
    fs::remove_file(t.object(i)).unwrap();
    reset();
    t.require_error(
        "missing object",
        t.store.lookup(action),
        "gate-evidence::record-missing",
    );
    let bill = take("missing object");
    assert_eq!(bill[meter::INDEX].validations, 1);
    assert_eq!(bill[meter::RECEIPT], meter::Count::default());
    let limit = ActionFingerprintManifest::MAX_READ_BYTES;
    fs::File::create(t.object(i))
        .unwrap()
        .set_len(limit)
        .unwrap();
    reset();
    t.require_error(
        "bounded refusal",
        t.store.lookup_fingerprint_receipts(&t.authority),
        "gate-evidence::fingerprint-read-budget-exceeded",
    );
    let bill = take("bounded refusal");
    assert_eq!(bill[meter::INDEX].validations, 1);
    assert_eq!(bill[meter::RECEIPT], count(1, limit as usize, 0));
}

fn recover_and_retry() {
    let t = Trial::new();
    t.publish(&[0]);
    let action = t.passes[0].action();
    let old = t.passes[0].id().unwrap();
    let newer = receipt(action, b"interrupted alternate");
    let interrupted = newer.id().unwrap();
    let path = t.store.layout.object_path(&interrupted);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, newer.encode().unwrap()).unwrap();
    publish_json(
        &t.index(0),
        &ActionIndex::new(action.clone(), interrupted.clone()),
    )
    .unwrap();
    publish_publication(
        &t.store.layout,
        &PublicationJournal {
            version: EVIDENCE_STORE_VERSION,
            entries: vec![PublicationJournalEntry {
                action: action.clone(),
                receipt: interrupted,
                previous: Some(ActionIndex::new(action.clone(), old.clone())),
                object_preexisting: false,
            }],
        },
    )
    .unwrap();
    reset();
    assert_eq!(t.store.lookup(action).unwrap().unwrap().id().unwrap(), old);
    assert!(!path.exists());
    let bill = take("publication rollback and hit");
    assert_eq!(bill[meter::INDEX].reads, 1);
    assert_eq!(bill[meter::RECEIPT].reads, 1 + ordinary_factor());
    println!("decision: rollback selected original {old}");
    reset();
    assert_eq!(t.store.lookup(action).unwrap().unwrap().id().unwrap(), old);
    t.bill("after rollback", &[0], ordinary_factor(), false);

    let start = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
    let ttl = Duration::from_secs(1);
    let action = t.passes[1].action();
    let LeaseAcquisition::Acquired {
        lease: stale,
        recovered: false,
    } = t.store.acquire_lease(action, "first", start, ttl).unwrap()
    else {
        panic!("initial lease")
    };
    let peer = t._fixture.store();
    assert!(matches!(
        peer.acquire_lease(action, "peer", start, ttl).unwrap(),
        LeaseAcquisition::Busy { .. }
    ));
    t.require_error(
        "expired lease",
        t.store
            .publish_batch_leased([(&t.passes[1], &stale)], start + ttl),
        "gate-evidence::lease-expired",
    );
    let LeaseAcquisition::Acquired {
        lease,
        recovered: true,
    } = peer
        .acquire_lease(action, "peer", start + ttl, ttl)
        .unwrap()
    else {
        panic!("recover expired lease")
    };
    peer.publish_batch_leased([(&t.passes[1], &lease)], start + ttl)
        .unwrap();
    t.exact("lease retry", &[0, 1]);
}

#[test]
fn compare_ordinary_and_bounded_receipts() {
    interleavings();
    refusals();
    recover_and_retry();
}
