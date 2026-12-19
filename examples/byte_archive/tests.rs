use super::*;

#[test]
fn a_busy_stream_and_markers_cannot_buy_space_from_another_floor() {
    assert_eq!(handoff(), (47, 50, 57));
    let (mut reader, cold) = setup(Policy::FloorsAndPool);
    let generation = reader.generation();
    let used = reader.used();
    assert_eq!(
        reader.set_cap(FLOOR - 1, Policy::FloorsAndPool),
        Err(usize::from(FLOOR))
    );
    assert_eq!((reader.generation(), reader.used()), (generation, used));
    reader.set_cap(FLOOR, Policy::PinnedLru).unwrap();
    assert_eq!(reader.used(), usize::from(FLOOR));
    let mut reader = Reader::restart(reader.save());
    assert_eq!(replay(&mut reader, &cold, &WARM), [Verdict::OnTime; 4]);
    assert_eq!(reader.bill.cold_read, 0);
}

#[test]
fn changed_requests_do_not_select_the_survivors() {
    use Verdict::{Late, OnTime, Unavailable};
    let expected = [
        (
            67,
            [OnTime, OnTime, Late, Unavailable, Unavailable, OnTime],
            40,
            6,
            3,
        ),
        (
            68,
            [Late, OnTime, Late, Unavailable, Unavailable, OnTime],
            43,
            12,
            4,
        ),
        (
            69,
            [OnTime, Late, OnTime, Unavailable, Unavailable, OnTime],
            40,
            8,
            3,
        ),
        (
            59,
            [Late, Late, Late, Unavailable, Unavailable, OnTime],
            46,
            20,
            5,
        ),
    ];
    for (policy, (hot, answers, read, cold_read, misses)) in POLICIES.into_iter().zip(expected) {
        let (reader, cold) = setup(policy);
        assert_eq!((reader.used(), cold.len()), (hot, 68));
        let mut reader = Reader::restart(reader.save());
        reader.set_cap(RELAXED, policy).unwrap();
        assert_eq!(reader.used(), hot);
        reader.bill = Bill::default();
        assert_eq!(replay(&mut reader, &cold, &WARM), [OnTime; 4]);
        assert_eq!((reader.bill.read, reader.bill.cold_read), (33, 0));
        reader.bill = Bill::default();
        assert_eq!(replay(&mut reader, &cold, &CHANGED), answers);
        assert_eq!(
            reader.bill,
            Bill {
                read,
                cold_read,
                requests: 6,
                misses,
                ..Bill::default()
            }
        );
    }
}

#[test]
fn equal_payloads_do_not_authorize_the_wrong_id_or_generation() {
    let (reader, mut cold) = setup(Policy::Direct);
    let mut reader = Reader::restart(reader.save());
    let old = request(1, reader.generation(), 5);
    let in_flight = reader.begin_cold(&cold, old).unwrap();
    assert_eq!(in_flight.bytes, b"dup");
    let wrong_id = reader.begin_cold(&cold, request(0, old.generation, old.due));
    assert_eq!(judge(old, old.generation, 5, wrong_id), Verdict::Wrong);
    reader.set_cap(RELAXED, Policy::Direct).unwrap();
    let now = reader.generation();
    assert_eq!(judge(old, now, 5, Some(in_flight)), Verdict::Stale);

    let req = request(1, now, 10);
    let fresh = reader.begin_cold(&cold, req);
    assert_eq!(judge(req, now, 10, fresh), Verdict::OnTime);
    assert_eq!(judge(req, now, 11, fresh), Verdict::Late);
    let short = Request { limit: 5, ..req };
    let denied = reader.lookup(&cold, short);
    assert_eq!(judge(short, now, 10, denied), Verdict::Unavailable);

    // First cold record is 3 header bytes and 3 payload bytes.
    let second = 6;
    cold[second + 3] ^= 1;
    let altered = reader.lookup(&cold, req);
    assert_eq!(judge(req, now, 10, altered), Verdict::Wrong);
    cold[second] = 0;
    let bad_address = reader.lookup(&cold, req);
    assert_eq!(judge(req, now, 10, bad_address), Verdict::Unavailable);
}
