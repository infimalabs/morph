use super::*;
use crate::room_command::{Content, Named, Record, Route, git_source};
use spice::rooms::LaneAvailability;
use std::{fs, path::Path, process::Command};
use wire::Disposition;
use wire::rooms::{
    RoomAuthorityStamp, RoomContributionKind, RoomSource, RoomSourceUnavailable, RoomSourceView,
};

const START: i64 = 1_760_000_000_000_000;
const REJOIN: u64 = 12;
const LARGE: usize = 2800;

fn uuid(id: u64) -> CanonicalUuid {
    format!("018f82d4-6f59-7d06-92e3-{id:012x}")
        .parse()
        .unwrap()
}

fn pos(n: u64) -> Seq {
    Seq::new(n).unwrap()
}

fn stamp(room: u8) -> TaskStamp {
    TaskStamp::for_micros(START + i64::from(room)).unwrap()
}

fn citation(root: &Path) -> RoomSource {
    fs::create_dir(root).unwrap();
    let git = |args: &[&str]| {
        let result = Command::new("git")
            .current_dir(root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .args([
                "-c",
                "user.name=Reader",
                "-c",
                "user.email=reader@example.invalid",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        String::from_utf8(result.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q", "--object-format=sha1"]);
    fs::write(root.join("reading"), "wire\n".repeat(200)).unwrap();
    git(&["add", "reading"]);
    git(&["commit", "-qm", "Generate a readable citation"]);
    let repo = git_source::open(root).unwrap();
    RoomSource::Git(
        git_source::link(
            &repo,
            git(&["rev-parse", "HEAD"]).parse().unwrap(),
            "reading",
            None,
        )
        .unwrap(),
    )
}

#[derive(Clone, Copy, PartialEq)]
enum RouteTo {
    Everyone,
    Myself,
    Direct,
    Broken,
}

#[derive(Clone, Copy)]
struct Post {
    n: u64,
    room: u8,
    text: usize,
    route: RouteTo,
}

fn posts(rooms: &[u8], text: usize) -> Vec<Post> {
    rooms
        .iter()
        .enumerate()
        .map(|(i, &room)| Post {
            n: i as u64 + 10,
            room,
            text,
            route: RouteTo::Everyone,
        })
        .collect()
}

impl Post {
    fn row(self, link: &RoomSource) -> Row {
        let named = |id| Named {
            actor: Actor::Lane(uuid(id)),
            code: None,
        };
        let directed = match self.route {
            RouteTo::Direct | RouteTo::Broken => vec![Route {
                directive: uuid(500 + self.n),
                receipt: if self.route == RouteTo::Broken {
                    Receipt::Missing
                } else {
                    Receipt::Steering {
                        key: format!("key{}", self.n),
                        recipient: named(1),
                        disposition: Disposition::Live,
                        line: None,
                        answer: None,
                    }
                },
            }],
            _ => vec![],
        };
        Row {
            seq: pos(self.n),
            publication: RoomAuthorityStamp::for_micros(START + self.n as i64).unwrap(),
            actor: named(if self.route == RouteTo::Myself { 1 } else { 2 }),
            at: "2026-08-10T05:00:00.000Z".parse().unwrap(),
            directed,
            body: Record::Contributed {
                kind: RoomContributionKind::Question,
                question: None,
                text: "x".repeat(self.text),
                sources: vec![link.clone()],
            },
            closed: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Listening {
    All,
    Left,
    Rejoined,
}

struct Snapshot<'a> {
    owners: SourceOwners<'a>,
    link: &'a RoomSource,
    posts: &'a [Post],
    after: Option<Seq>,
    listening: Listening,
}

impl Snapshot<'_> {
    fn gathered(&self) -> Gathered {
        let mut rooms = Vec::new();
        for id in 0..=2 {
            let rows: Vec<_> = self
                .posts
                .iter()
                .filter(|p| p.room == id && self.after.is_none_or(|s| p.n > s.get()))
                .map(|p| p.row(self.link))
                .collect();
            if rows.is_empty() {
                continue;
            }
            let listen = if id == 1 {
                self.listening
            } else {
                Listening::All
            };
            let room = stamp(id);
            let attention = RoomLaneAttention {
                lane: uuid(1),
                availability: LaneAvailability::Occupied,
                participation: vec![],
                left: None,
                attention: match listen {
                    Listening::Left => vec![],
                    Listening::All => vec![AttentionReason::Work {
                        task: room.clone(),
                        since: pos(1),
                    }],
                    Listening::Rejoined => vec![AttentionReason::Asked {
                        source: "return".into(),
                        since: pos(REJOIN),
                    }],
                },
                leave_intervals: if listen == Listening::Rejoined {
                    spice::rooms::trial_gap(pos(9), pos(REJOIN))
                } else {
                    vec![]
                },
            };
            rooms.push(Room {
                task: entry(room.clone()),
                attention: RoomAttention {
                    room,
                    lanes: vec![attention],
                },
                rows,
            });
        }
        Gathered {
            after: self.after,
            work: None,
            rooms,
        }
    }

    // Independent journal-order oracle. No candidate list, cloned zero-byte
    // sources or host admission. Only the publication renderer is shared.
    fn oracle(&self) -> (Vec<Seq>, Option<Seq>, Option<Seq>) {
        let mut passed = None;
        let mut ids = vec![];
        let mut bytes = 0;
        for post in self.posts {
            let seq = pos(post.n);
            if self.after.is_some_and(|s| seq <= s) {
                continue;
            }
            let hidden = post.room == 1
                && match self.listening {
                    Listening::All => false,
                    Listening::Left => true,
                    Listening::Rejoined => post.n <= REJOIN,
                };
            if post.route != RouteTo::Everyone || hidden {
                passed = Some(seq);
                continue;
            }
            let room = stamp(post.room);
            let mut reader = RoomSources::new(Some(self.owners), &room);
            let width = post
                .row(self.link)
                .project(self.owners.tape, &mut reader)
                .to_string()
                .len();
            if ids.len() == MAX_CATCH_UP_ITEMS
                || (!ids.is_empty() && bytes + width > MAX_CATCH_UP_BYTES)
            {
                return (ids, passed, Some(seq));
            }
            ids.push(seq);
            bytes += width;
            passed = Some(seq);
        }
        if ids.is_empty() {
            passed = None;
        }
        (ids, passed, None)
    }

    fn read(&self, plan: Plan) -> (Page, Bill) {
        let lane = uuid(1);
        bill();
        let owed = owed_at(self.gathered(), lane).unwrap();
        let check = bill();
        assert_eq!(
            (check.opens, check.projections, check.bytes, check.renders),
            (0, 0, 0, 0)
        );
        let (continuation, body) = project_page(self.gathered(), self.owners, lane, plan)
            .unwrap_or_else(|e| panic!("{}", e.guard()));
        let mut cost = bill();
        assert_eq!(cost.projections, cost.renders);
        assert_eq!(cost.order.len(), cost.citations.len());
        for (&s, (room, cited)) in cost.order.iter().zip(&cost.citations) {
            assert_eq!(s, *cited);
            assert_eq!(
                room,
                &stamp(self.posts.iter().find(|p| p.n == s.get()).unwrap().room)
            );
        }
        let text = body.to_string();
        cost.renders += bill().renders;
        let landed = delivery(&text, lane).map(|(s, span)| {
            assert_eq!(
                &text[span],
                format!("room-delivery lane={lane} through={}", s.get())
            );
            s
        });
        assert_eq!(landed, body.through);
        assert_eq!(owed, landed.is_some());
        assert_eq!(body.more, continuation.is_some());
        let mut shown = vec![];
        for item in &body.items {
            let seq = item.publication.seq;
            shown.push(seq);
            let room = stamp(self.posts.iter().find(|p| p.n == seq.get()).unwrap().room);
            assert_eq!(item.anchor, room);
            assert_eq!(item.room.born().unwrap(), room);
            let Content::Contribution { sources, .. } = &item.publication.content else {
                panic!()
            };
            if self.owners.git.exists() {
                assert!(matches!(&sources[..], [RoomSourceView::Available { .. }]));
            } else {
                assert!(matches!(
                    &sources[..],
                    [RoomSourceView::Unavailable {
                        unavailable: RoomSourceUnavailable::Unreadable {},
                        ..
                    }]
                ));
            }
        }
        assert_eq!((shown, landed, continuation), self.oracle());
        (
            Page {
                text,
                json: serde_json::to_string(&body).unwrap(),
                landed,
                continuation,
            },
            cost,
        )
    }
}

#[derive(Debug, PartialEq)]
struct Page {
    text: String,
    json: String,
    landed: Option<Seq>,
    continuation: Option<Seq>,
}

const PLANS: [Plan; 3] = [Plan::Original, Plan::Journal, Plan::Ordered];

fn compare_page(snapshot: &Snapshot<'_>) -> (Page, [Bill; 3]) {
    let [(original, eager), (direct, journal), (candidate, ordered)] =
        PLANS.map(|p| snapshot.read(p));
    assert_eq!(original, direct);
    assert_eq!(original, candidate);
    let mut reads = eager.citations.iter();
    for required in &ordered.citations {
        assert!(reads.any(|r| r == required));
    }
    for cost in [&journal, &ordered] {
        assert!(
            cost.opens <= eager.opens && cost.bytes <= eager.bytes && cost.renders <= eager.renders
        );
        assert!(cost.order.iter().all(|s| eager.order.contains(s)));
    }
    assert!(journal.projections <= ordered.projections);
    (original, [eager, journal, ordered])
}

fn trace(name: &str, mut snapshot: Snapshot<'_>) -> [Bill; 3] {
    let mut total = PLANS.map(|_| Bill::default());
    let mut pages = 0;
    loop {
        let (page, costs) = compare_page(&snapshot);
        let retry = compare_page(&snapshot);
        assert_eq!(page, retry.0);
        assert_eq!(costs, retry.1);
        if pages == 0 {
            println!(
                "{name} first: {:?}",
                costs.each_ref().map(|b| b.projections)
            );
        }
        for (sum, cost) in total.iter_mut().zip(costs) {
            sum.add(&cost);
            sum.add(&cost);
        }
        let Some(through) = page.landed else { break };
        assert!(Some(through) > snapshot.after);
        snapshot.after = Some(through);
        pages += 1;
    }
    println!("{name} drain: {pages} deliveries plus empty, each read twice");
    for (plan, cost) in PLANS.into_iter().zip(&total) {
        println!("{plan:?} {cost:?}");
    }
    total
}

#[test]
fn drain() {
    let root = std::env::var_os("INBOX_SCRATCH").unwrap();
    let root = Path::new(&root);
    let repo = root.join("citations");
    let absent = root.join("absent");
    let link = citation(&repo);
    let artifacts = artifact::Store::new(root.join("artifacts"), root.join("lock"));
    let owners = SourceOwners {
        tape: root,
        git: &repo,
        artifacts: &artifacts,
    };
    let snapshot = |posts| Snapshot {
        owners,
        link: &link,
        posts,
        after: None,
        listening: Listening::All,
    };
    let empty = snapshot(&[]);
    assert!(compare_page(&empty).0.landed.is_none());
    let small = posts(&[0; MAX_CATCH_UP_ITEMS + 2], 1);
    let full = trace("item limit", snapshot(&small));
    assert_eq!(full[0].projections, full[2].projections);
    assert_eq!(
        compare_page(&snapshot(&small)).0.continuation,
        Some(pos(small[MAX_CATCH_UP_ITEMS].n))
    );
    let heavy = posts(&[0; MAX_CATCH_UP_ITEMS], LARGE);
    let busy = trace("byte limit", snapshot(&heavy));
    assert!(busy[2].projections < busy[0].projections && busy[2].bytes < busy[0].bytes);
    assert_eq!(busy[2].projections, busy[1].projections);
    let mixed = posts(&[1, 1, 0, 0, 0, 2, 1, 2], 2300);
    let (page, costs) = compare_page(&snapshot(&mixed));
    assert_eq!(costs[2].stops, [4, 3, 2]);
    assert_eq!(costs[2].order, [2, 3, 0, 1].map(|i| pos(mixed[i].n)));
    assert_eq!(page.continuation, Some(pos(mixed[1].n)));
    trace("holes", snapshot(&mixed));
    let mut edge = posts(&[0, 1, 2], 1);
    let room = stamp(0);
    let mut reader = RoomSources::new(Some(owners), &room);
    let base = edge[0]
        .row(&link)
        .project(root, &mut reader)
        .to_string()
        .len();
    edge[0].text += MAX_CATCH_UP_BYTES - base;
    for expected in [2, 1] {
        let (page, costs) = compare_page(&Snapshot {
            posts: &edge,
            ..empty
        });
        assert_eq!(page.landed, Some(pos(edge[0].n)));
        assert_eq!(costs[2].projections, expected);
        edge[0].text += 1;
    }
    let mut skipped = posts(&[0, 1, 1, 0, 1], LARGE);
    skipped[1].route = RouteTo::Myself;
    skipped[2].route = RouteTo::Direct;
    let (passed, _) = compare_page(&snapshot(&skipped));
    assert_eq!(passed.landed, Some(pos(skipped[2].n)));
    assert_eq!(passed.continuation, Some(pos(skipped[3].n)));
    assert!(compare_page(&snapshot(&skipped[1..3])).0.landed.is_none());
    trace("skipped", snapshot(&skipped));
    changes(snapshot(&mixed), &absent);
    volatile(snapshot(&mixed), root);
    invalid(snapshot(&small));
    println!(
        "window {} bytes, reader {} bytes, row {} bytes, cap {}",
        size_of::<bound::Window>(),
        size_of::<RoomSources<'_>>(),
        size_of::<Row>(),
        MAX_CATCH_UP_ITEMS
    );
}

// On a source that changes just before the fourth projection, merely
// keeping the relative order of surviving reads is not sufficient.
fn volatile(snap: Snapshot<'_>, root: &Path) {
    let read = |plan| {
        bill();
        HIDE_ON.set(4);
        let (continuation, body) = project_page(snap.gathered(), snap.owners, uuid(1), plan)
            .unwrap_or_else(|e| panic!("{}", e.guard()));
        fs::rename(root.join("hidden"), snap.owners.git).unwrap();
        let page = Page {
            text: body.to_string(),
            json: serde_json::to_string(&body).unwrap(),
            landed: body.through,
            continuation,
        };
        (page, bill())
    };
    let original = read(Plan::Original);
    assert_eq!(read(Plan::Volatile), original);
    assert!(original.0.text.contains("unavailable: unreadable"));
    assert!(
        !read(Plan::Ordered)
            .0
            .text
            .contains("unavailable: unreadable")
    );
}

fn changes<'a>(mut snap: Snapshot<'a>, absent: &'a Path) {
    let repo = snap.owners.git;
    snap.owners.git = absent;
    let failed = compare_page(&snap).0;
    assert!(failed.text.contains("unavailable: unreadable"));
    snap.owners.git = repo;
    let restored = compare_page(&snap).0;
    assert_eq!(failed.landed, restored.landed);
    assert_ne!(failed.json, restored.json);
    // No accounting: a different set of listeners can now see another page.
    snap.listening = Listening::Left;
    let left = compare_page(&snap).0;
    assert_eq!(left.landed, Some(pos(snap.posts[2].n)));
    snap.listening = Listening::Rejoined;
    assert_eq!(compare_page(&snap).0.landed, left.landed);
    snap.after = left.landed;
    trace("return", snap);
}

fn invalid(snap: Snapshot<'_>) {
    for broken in [true, false] {
        let mut posts = snap.posts.to_vec();
        let tail = posts.len() - 1;
        if broken {
            posts[tail].route = RouteTo::Broken;
        } else {
            posts[tail].n = posts[tail - 1].n;
        }
        let bad = Snapshot {
            posts: &posts,
            ..snap
        };
        let error = owed_at(bad.gathered(), uuid(1)).unwrap_err();
        assert!(error.contains(if broken {
            "room::route-invalid"
        } else {
            "room::unread-authority-invalid"
        }));
        for plan in PLANS {
            bill();
            let failure = project_page(bad.gathered(), bad.owners, uuid(1), plan)
                .err()
                .unwrap();
            assert_eq!(failure.guard().to_string(), error);
            let b = bill();
            assert_eq!((b.opens, b.projections, b.renders), (0, 0, 0));
        }
    }
}
