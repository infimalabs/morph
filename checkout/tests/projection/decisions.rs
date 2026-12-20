#[test]
fn projection_trial_decisions() {
    let fixture = Returnable::new("projection-decision", 1);
    assert_committed(fixture.decide(fixture.rejected()));
    let root = fixture.root.as_ref();
    let words = vec![
        "room".to_owned(),
        "history".to_owned(),
        fixture.design.to_string(),
    ];
    let page = super::contribution::projection_read(root, root, "decision", &words);
    assert_eq!(page["decisions"]["rows"].as_array().unwrap().len(), 1);
    fixture.finish();
}
