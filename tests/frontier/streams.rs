// Generated input boundary: already decoded turns, one record per refill.
// Compare the read, filter and delivery trace even when the merge refuses.
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::num::NonZeroUsize;

type Refusal = (String, Option<String>, String);
fn refusal(reason: &str, observed: Option<String>, detail: &str) -> Refusal {
    (reason.into(), observed, detail.into())
}

struct Message {
    text: String,
}
struct TurnRecord {
    start_ts: String,
    last_activity_ts: String,
    end_ts: Option<String>,
    source: String,
    turn_id: Option<String>,
    tool_calls: BTreeMap<String, u64>,
    messages: Vec<Message>,
}

type ResolvedSource = usize;
type SessionWork = Vec<usize>;
type ResidueLedger = Vec<(usize, String)>;
struct WindowSource {
    id: usize,
    last: Option<String>,
    input: std::vec::IntoIter<TurnRecord>,
    ready: VecDeque<TurnRecord>,
}

impl WindowSource {
    fn advance(
        &mut self,
        seen: &mut ResidueLedger,
        reads: &mut SessionWork,
    ) -> Result<(), Refusal> {
        reads.push(self.id);
        if let Some(row) = self.input.next() {
            seen.push((self.id, row.start_ts.clone()));
            admit_source_order(&mut self.last, &row.start_ts)?;
            self.ready.push_back(row);
        }
        Ok(())
    }
}

fn turns(n: usize, regress: bool, refuse: Option<usize>, identical: bool) {
    let ids: Vec<_> = (0..n).collect();
    if let Err(error) = admit_sources(&ids) {
        assert_eq!(error.0, "session::aggregate-source-limit");
        println!("{error:?}");
        return;
    }
    let filters = Filters {
        start: Some("01".into()),
        end: Some("04".into()),
        tools: BTreeSet::from(["read".into()]),
        contains: Some("use".into()),
        ..Filters::default()
    };
    let mut inputs = Vec::new();
    let mut markers = Vec::new();
    for id in ids {
        let mut rows = Vec::new();
        let mut compactions = VecDeque::new();
        let len = if identical { 3 } else { (id + 5) % 8 };
        for j in 0..len {
            let source = format!("s{}", (n - id) % 3);
            let ts = if regress && id == 0 && j == 2 {
                "00".into()
            } else if identical {
                "01".into()
            } else {
                format!("{j:02}")
            };
            let label = format!("{id}:{j}");
            compactions.push_back(CompactionRecord {
                ts: ts.clone(),
                source: source.clone(),
                assistant_before: label.clone(),
                summary_after: j.to_string(),
                intent: source.clone(),
                user_after: id.to_string(),
            });
            rows.push(TurnRecord {
                start_ts: ts.clone(),
                last_activity_ts: ts,
                end_ts: None,
                source,
                turn_id: Some(label),
                tool_calls: BTreeMap::from([(if j == 2 { "skip" } else { "read" }.into(), 1)]),
                messages: vec![Message {
                    text: if j == 3 { "omit" } else { "USE" }.into(),
                }],
            });
        }
        inputs.push(WindowSource {
            id,
            input: rows.into_iter(),
            ready: VecDeque::new(),
            last: None,
        });
        markers.push(compactions);
    }
    let (mut seen, mut reads, mut offers, mut accepted) = (vec![], vec![], vec![], vec![]);
    let result = merge_ready_turns(&mut inputs, &mut seen, &mut reads, |turn| {
        let matched = filters.turn_matches(&turn);
        let label = turn.turn_id.unwrap();
        offers.push((label.clone(), matched));
        if refuse == Some(offers.len()) {
            return Err(refusal("delivery", Some(label), "stop"));
        }
        if matched {
            accepted.push(label);
        }
        Ok(())
    });
    if regress {
        assert_eq!(
            result.as_ref().unwrap_err().0,
            "session::source-order-regressed"
        );
        assert_eq!(reads.last(), Some(&0));
    } else if let Some(stop) = refuse {
        assert_eq!(result.as_ref().unwrap_err().0, "delivery");
        assert_eq!(reads.len(), n + stop - 1);
    } else {
        result.as_ref().unwrap();
        assert_eq!(reads.len(), n + offers.len());
        assert_eq!(offers.len(), seen.len());
    }
    println!("{reads:?} {seen:?} {offers:?} {accepted:?} {result:?}");
    if !regress {
        for limit in [0, 1, 7, MAX_FRONTIER_RESULTS, MAX_FRONTIER_RESULTS + 1] {
            for direction in [FrontierDirection::Oldest, FrontierDirection::Newest] {
                let output = merge_compactions(markers.clone(), limit, direction);
                assert_eq!(output.is_ok(), (1..=MAX_FRONTIER_RESULTS).contains(&limit));
                println!("{output:?}");
            }
        }
    }
}

pub fn drive() {
    for n in [0, 1, 3, 17, SOURCE_LIMIT, SOURCE_LIMIT + 1] {
        turns(n, false, None, false);
        turns(n, false, None, true);
    }
    turns(5, true, None, false);
    turns(5, false, Some(3), false);
}
