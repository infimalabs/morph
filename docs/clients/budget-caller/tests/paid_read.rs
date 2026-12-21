#![no_std]

use morph::paid_read::{ReadChoice, ReadError, ReadMenu, ReadPlan, prepare_read, price_read};

#[test]
fn paid_read() {
    // Each state has two units of mass: one timely label and one timeout.
    // The fee is paid even on timeout.
    let slow = [[0, 4], [4, 0], [4, 4]];
    let plan = prepare_read::<2, 3>(&slow, 4).unwrap();
    let (state, map) = plan.checkpoint();
    // The caller binds the model ID to the ordered replies, actions and losses,
    // including the deadline and mass. Restore checks shape, not that binding.
    let issuing_model = 1;
    let restore = |current_model| {
        (current_model == issuing_model).then(|| ReadPlan::<3>::restore(state, map, 2).unwrap())
    };
    let restored = restore(issuing_model).unwrap();
    assert_eq!(
        ReadPlan::<3>::restore(state, &[2], 2),
        Err(ReadError::InvalidCheckpoint)
    );
    let tie = restored.at_fee(1).unwrap();
    assert_eq!(price_read(&slow, 4, 1), Some(tie.quote()));
    assert_eq!((tie.quote().stop, tie.quote().informed), (4 + 4, 0 + 0 + 4));
    assert!(!tie.quote().buy);
    assert_eq!(tie.act(|| panic!("stop must not read")), Some(0));
    let cheaper = restored.at_fee(0).unwrap();
    assert!(cheaper.quote().buy);
    assert_eq!(cheaper.act(|| Some(1)), Some(1));
    assert_eq!(cheaper.act(|| Some(2)), Some(0)); // modeled timeout
    assert_eq!(cheaper.act(|| None), None); // unverified reply, not timeout

    // The new model swapped the timely reply meanings. The quote did not change.
    let reordered = [slow[1], slow[0], slow[2]];
    let current_model = 2;
    assert!(restore(current_model).is_none());
    let rebuilt = prepare_read::<2, 3>(&reordered, 4).unwrap();
    let priced = rebuilt.at_fee(0).unwrap();
    assert_eq!(priced.quote(), cheaper.quote());
    let reply = 0; // independently verified in current_model
    let [a, b] = reordered[reply];
    let direct = usize::from(b < a);
    assert_ne!(map[reply], direct); // the shape-valid old map would choose wrongly
    assert_eq!(priced.act(|| Some(reply)), Some(direct));

    // Same losses before reading. The faster channel always answers.
    let fast = [[0, 8], [8, 0]];
    let menu = ReadMenu::<2, 3>::prepare([&slow, &fast], 4).unwrap();
    // At fee one: slow costs 4 + 4, fast costs 0 + 4, stopping costs 8.
    let ReadChoice::Buy { channel, read, .. } = menu.select([Some(1); 2], 1).unwrap() else {
        panic!()
    };
    assert_eq!((channel, read.act(|| Some(1))), (1, Some(1)));
    assert_eq!(menu.select([Some(1), None], 1), Ok(ReadChoice::Stop(0)));

    // These models price the read identically and agree on every original
    // winner, but their second-best choices differ on reply zero.
    let left = [[0, 1, 2], [6, 0, 0], [0, 6, 6]];
    let right = [[0, 2, 1], [6, 0, 0], [0, 6, 6]];
    let issued = prepare_read::<3, 3>(&left, 3).unwrap();
    let rival = prepare_read::<3, 3>(&right, 3).unwrap();
    assert_eq!(issued.checkpoint(), rival.checkpoint());
    assert!(issued.at_fee(1).unwrap().quote().buy);
    let (_, original) = issued.checkpoint();
    // verified_reply is supplied only after binding the receipt to its
    // issuing model. Equal checkpoint payloads do not establish that binding.
    let choose = |losses: &[[u64; 3]], verified_reply: Option<usize>, legal: [bool; 3]| {
        let reply = verified_reply?;
        let winner = original[reply];
        if legal[winner] {
            return Some(winner);
        }
        (0..legal.len())
            .filter(|&i| legal[i])
            .min_by_key(|&i| losses[reply][i])
    };
    for (losses, fallback) in [(&left, 1), (&right, 2)] {
        let reply = Some(0);
        let row = losses[0];
        let direct = if row[1] <= row[2] { 1 } else { 2 };
        assert_eq!(direct, fallback);
        assert_eq!(choose(losses, reply, [true, false, true]), Some(0));
        assert_eq!(choose(losses, reply, [false, true, true]), Some(direct));
        assert_eq!(choose(losses, reply, [false; 3]), None);
        assert_eq!(choose(losses, None, [false, true, true]), None);
    }
}
