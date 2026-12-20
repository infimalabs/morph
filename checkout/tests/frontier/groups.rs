fn package(name: &str, weights: impl IntoIterator<Item = u64>) -> PackageInventory {
    let mut targets = weights
        .into_iter()
        .enumerate()
        .map(|(id, source_bytes)| TargetIdentity {
            package: name.into(),
            kind: "test".into(),
            name: format!("t{id:03}"),
            source: PathBuf::from(format!("{name}/{id}.rs")),
            declared_path_sources: vec![],
            required_features: vec![name.into()],
            source_bytes,
        })
        .collect::<Vec<_>>();
    targets.reverse();
    PackageInventory {
        name: name.into(),
        id: format!("{name} 0.1.0"),
        root: PathBuf::from(name),
        dependencies: vec![],
        namespace_context: name.into(),
        compile_time_authority: None,
        declared_targets: targets.clone(),
        removed_targets: vec![],
        targets,
        data_roots: vec![],
    }
}

pub fn drive() {
    for n in [0, 1, 3, 17, 33, 136, 512] {
        let inventory = Inventory {
            packages: vec![
                package("b", (0..n).map(|i| (i % 7 + 1) as u64)),
                package("a", std::iter::repeat_n(1, n)),
                package("c", [9, 8, 7, 5, 4, 1, 1]),
            ],
        };
        for limit in [1, 3, PROOF_TARGETS_PER_SHARD] {
            let groups = partition_with_target_limit(&inventory, limit);
            for g in &groups {
                assert!(g.targets.iter().all(|t| t.package == g.name));
                assert!(g.targets.is_sorted() && g.targets.len() <= limit);
                println!("{} {:?}", identity(g), g.targets);
            }
            validate_partition_with_target_limit(&inventory, &groups, limit).unwrap();
            let error =
                validate_partition_with_target_limit(&inventory, &groups[1..], limit).unwrap_err();
            println!("{}", error.0);
        }
    }
    // Exercise saturated balancing directly. The outer package sorter sums
    // source lengths with ordinary addition, not saturating addition.
    let huge = package("huge", [u64::MAX, u64::MAX, u64::MAX - 1, 5, 3, 2, 1, 1]);
    for group in partition_package(&huge, 3) {
        println!("{}", identity(&group));
    }
}
