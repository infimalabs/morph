use crate::cover;

#[test]
fn changing_turn_words_does_not_move_a_slices_height_or_rank() {
    const COUNT: u64 = 65_537;
    let seven = cover::real_rests([-1, -2, 1]).unwrap();
    let mut crystal = cover::crystal(COUNT);
    let mut walk = cover::rests(seven, COUNT).unwrap();
    let mut fixed_crystal = crystal.clone();
    let mut fixed_walk = walk.clone();
    fixed_crystal.turn.fill(0);
    fixed_walk.turn[1..].fill(0);

    for _ in 0..COUNT {
        let dot = crystal.next().unwrap();
        assert_eq!(walk.next(), Some(dot));
        let fixed = [0., dot[1], dot[2]];
        assert_eq!(fixed_crystal.next(), Some(fixed));
        assert_eq!(fixed_walk.next(), Some(fixed));
    }
    assert_eq!(crystal.next(), None);
    assert_eq!(walk.next(), None);
    assert_eq!(fixed_crystal.next(), None);
    assert_eq!(fixed_walk.next(), None);
}
