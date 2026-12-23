use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[allow(dead_code)]
mod support;
use support::{Scratch, kernel, run};

fn direct(
    spend: [usize; 2],
    held: Option<(usize, usize)>,
    limit: usize,
    eligible: [[bool; 2]; 2],
    price: i32,
) -> Result<[Option<usize>; 2], usize> {
    // Compare whole admissible choices, not the pruned resource rows.
    let reserved = held.map_or(0, |(_, spend)| spend);
    let room = limit
        .checked_sub(reserved)
        .ok_or_else(|| reserved - limit)?;
    let live = held.map(|(i, _)| i);
    let mut best = (0, [0, 0]);
    for (left, benefit, charge) in [(0, 0, 0), (1, 8, 2), (2, 5, 0)] {
        for (right, earn, fee) in [(0, 0, 0), (1, 5, 1), (2, 3, 1)] {
            let ids = [left, right];
            if ids
                .into_iter()
                .enumerate()
                .any(|(i, id)| id != 0 && (live == Some(i) || !eligible[i][id - 1]))
            {
                continue;
            }
            let used = usize::from(left != 0) * spend[0] + usize::from(right != 0) * spend[1];
            let net = benefit + earn - price * (charge + fee);
            if used <= room && (net > best.0 || (net == best.0 && ids < best.1)) {
                best = (net, ids);
            }
        }
    }
    Ok(best.1.map(Some))
}

// Check the packed files against the sources this test was built with, but
// run the packed bytes. A checkout-only copy would not test crate inclusion.
const CORE_SOURCES: &[(&str, &[u8])] = &[
    (
        "src/lib.rs",
        include_bytes!("../docs/clients/budget-caller/src/lib.rs"),
    ),
    (
        "src/decisions.rs",
        include_bytes!("../docs/clients/budget-caller/src/decisions.rs"),
    ),
    (
        "src/main.rs",
        include_bytes!("../docs/clients/budget-caller/src/main.rs"),
    ),
    (
        "tests/independent.rs",
        include_bytes!("../docs/clients/budget-caller/tests/independent.rs"),
    ),
    (
        "tests/paid_read.rs",
        include_bytes!("../docs/clients/budget-caller/tests/paid_read.rs"),
    ),
    (
        "tests/eligibility.rs",
        include_bytes!("../docs/clients/budget-caller/tests/eligibility.rs"),
    ),
    (
        "tests/search_horizon.rs",
        include_bytes!("../docs/clients/budget-caller/tests/search_horizon.rs"),
    ),
    (
        "tests/paired_projection/contrasts.rs",
        include_bytes!("../docs/clients/budget-caller/tests/paired_projection/contrasts.rs"),
    ),
    (
        "tests/paired_projection/switches.rs",
        include_bytes!("../docs/clients/budget-caller/tests/paired_projection/switches.rs"),
    ),
    (
        "tests/paired_projection.rs",
        include_bytes!("../docs/clients/budget-caller/tests/paired_projection.rs"),
    ),
    (
        "tests/paired_projection/removal.rs",
        include_bytes!("../docs/clients/budget-caller/tests/paired_projection/removal.rs"),
    ),
    (
        "tests/paired_projection/middle_marker.rs",
        include_bytes!("../docs/clients/budget-caller/tests/paired_projection/middle_marker.rs"),
    ),
    (
        "tests/paired_projection/sweeps.rs",
        include_bytes!("../docs/clients/budget-caller/tests/paired_projection/sweeps.rs"),
    ),
    (
        "tests/paired_projection/timed_sums.rs",
        include_bytes!("../docs/clients/budget-caller/tests/paired_projection/timed_sums.rs"),
    ),
    (
        "tests/paired_projection/cyclic.rs",
        include_bytes!("../docs/clients/budget-caller/tests/paired_projection/cyclic.rs"),
    ),
    (
        "tests/paired_projection/two_transfers.rs",
        include_bytes!("../docs/clients/budget-caller/tests/paired_projection/two_transfers.rs"),
    ),
];
const MACHINE_SOURCES: &[(&str, &[u8])] = &[(
    "src/main.rs",
    include_bytes!("../docs/clients/machine-caller/src/main.rs"),
)];

fn client(archive: &Path, name: &str, std: bool, sources: &[(&str, &[u8])]) -> PathBuf {
    let destination = archive.parent().unwrap();
    run(Command::new(env!("CARGO")).current_dir(destination).args([
        "new",
        "--offline",
        "--vcs",
        "none",
        "--edition",
        "2024",
        "--bin",
        name,
    ]));
    let project = destination.join(name);
    let packed = archive.join("docs/clients").join(name);
    for &(file, expected) in sources {
        let bytes = fs::read(packed.join(file)).unwrap();
        assert!(bytes == expected, "packed {name}/{file} differs");
        let target = project.join(file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, bytes).unwrap();
    }
    let mut add = caller_cargo(&project);
    add.args(["add", "--offline", "--path"])
        .arg(archive.canonicalize().unwrap())
        .arg("--no-default-features");
    if std {
        add.args(["--features", "std"]);
    }
    run(&mut add);
    project
}

fn caller_cargo(project: &Path) -> Command {
    let mut command = Command::new(env!("CARGO"));
    command
        .current_dir(project)
        .env("CARGO_TARGET_DIR", project.join("target"));
    command
}

fn run_cases(project: &Path, args: &[&str], cases: &[&str]) {
    let output = run(caller_cargo(project)
        .args(["test", "--offline", "--locked"])
        .args(args));
    for case in cases {
        let passed = format!("test {case} ... ok");
        assert!(output.lines().any(|line| line == passed), "{output}");
    }
    print!("{output}");
}

fn verify_resolution(project: &Path, archive: &Path, name: &str, features: &str) {
    let tree = run(caller_cargo(project).args([
        "tree",
        "--locked",
        "--offline",
        "-e",
        "normal",
        "--prefix",
        "none",
        "--format",
        "{p} features=[{f}]",
    ]));
    assert_eq!(
        tree,
        format!(
            "{name} v0.1.0 ({}) features=[]\nmorph v{} ({}) features=[{features}]\n",
            project.canonicalize().unwrap().display(),
            env!("CARGO_PKG_VERSION"),
            archive.canonicalize().unwrap().display(),
        )
    );
}

fn paired_cases(project: &Path) {
    run_cases(
        project,
        &["--test", "paired_projection"],
        &[
            "changed_projection_after_expiry",
            "contrasts::normalized_choices_outlive_absolute_reads",
            "switches::reprice_directed_switches_after_expiry",
            "switches::hold_prices_and_new_alphabets_need_more_evidence",
            "switches::successor_scores_use_a_declared_reference",
            "switches::repricing_refuses_stale_or_unrepresentable_evidence",
            "contrasts::late_normalized_ranks_match_direct_small_projections",
            "contrasts::late_normalized_ranks_resolve_full_width_ties_and_small_gaps",
            "incomplete_or_overflowed_window_cannot_decide",
            "equal_acceleration_energies_can_hide_sampled_jerk",
            "order_peak_and_calibrated_direction_survive_join_after_expiry",
            "refuses_unverified_motion_bindings_and_seams",
            "a_fixed_origin_box_can_preserve_or_refuse_a_turn",
            "sweeps::a_preferred_transfer_can_still_raise_squared_load",
            "sweeps::two_transfers::terminal_saving_does_not_clear_a_prefix",
            "sweeps::two_transfers::tied_terminal_bills_can_hide_different_endpoints",
            "sweeps::two_transfers::a_plan_and_its_saved_signal_need_verified_evidence",
            "bounded_sample_errors_can_reverse_a_turn",
            "ordered_capture_and_all_split_points_keep_signed_endpoints",
            "late_supplied_rotations_need_both_adjacent_scores",
            "equal_displacement_can_hide_a_different_rotation_choice",
            "late_rotation_does_not_guess_through_invalid_evidence",
            "linear_drift_reprices_step_energy_but_not_peak_after_expiry",
            "drift_corrected_peak_caps_can_be_certified_without_replay",
            "a_saved_direction_can_clear_a_cap_that_scalar_bounds_cannot",
            "a_scalar_success_does_not_depend_on_a_representable_direction",
            "removal::keeping_or_refitting_the_mean_can_reverse_removal",
            "removal::every_direction_matters_even_when_both_axes_pass",
            "middle_marker::a_verified_triple_can_settle_a_late_middle_threshold",
            "middle_marker::middle_threshold_withholds_when_saved_evidence_does_not_suffice",
            "middle_marker::a_verified_middle_threshold_survives_wide_coordinates",
            "sweeps::fixed_origin_sweep_cap_survives_only_with_the_right_bill",
            "sweeps::sweep_cap_refuses_unverified_rows_and_unrepresentable_bills",
            "sweeps::cyclic::a_cyclic_sweep_table_can_lose_odd_lag_distances",
            "sweeps::cyclic::three_closed_sweeps_and_one_bit_match_shifted_equality",
            "sweeps::cyclic::cyclic_gap_rejects_strictly_and_withholds_without_evidence",
            "timed_sums::timed_sweeps_restore_a_sum_that_untimed_motion_cannot",
            "timed_sums::untimed_steps_can_settle_one_move_without_restoring_the_sum",
        ],
    );
}

fn core_recipe(archive: &Path) {
    let project = client(archive, "budget-caller", false, CORE_SOURCES);
    verify_resolution(&project, archive, "budget-caller", "");
    run_cases(
        &project,
        &["--test", "paid_read", "paid_read", "--", "--exact"],
        &["paid_read"],
    );
    run_cases(
        &project,
        &["--test", "eligibility"],
        &[
            "changing_cap_keeps_possible_and_guaranteed_separate",
            "joint_read_before_cap",
            "a_folded_path_needs_a_two_sided_clock_reading",
        ],
    );
    run_cases(
        &project,
        &["--test", "search_horizon"],
        &["a_common_cut_table_outlives_its_share"],
    );
    paired_cases(&project);
    let commitment = project.join("commitment");
    assert!(!commitment.exists());
    run_cases(
        &project,
        &["--lib"],
        &[
            "decisions::address",
            "decisions::service",
            "decisions::grouping",
            "decisions::price_boundary",
            "decisions::search",
            "decisions::priced_search",
            "decisions::sampled_jerk",
            "decisions::settle",
            "decisions::grant_after_lost_credit",
        ],
    );
    run_cases(
        &project,
        &["--test", "independent"],
        &[
            "independent_menus_and_a_single_stream",
            "replay_after_restart",
        ],
    );
    let cargo = || caller_cargo(&project);

    let spend = [[2, 1], [1, 2], [1, 1]]
        .into_iter()
        .min_by_key(|&[a, b]| {
            let cost = |n| 3 + n * n;
            (
                cost(a) + cost(b) + if a + b == 2 { cost(1) } else { 0 },
                2 - a,
            )
        })
        .unwrap();
    let fresh = [[true; 2]; 2];
    let stale = [[false; 2]; 2];
    let start = direct(spend, None, 2, fresh, 1).unwrap();
    let invoke =
        |phase| run(cargo().args(["run", "--offline", "--locked", "--quiet", "--", phase]));
    assert_eq!(invoke("start"), format!("start {start:?}: 0..2\n"));
    let saved = fs::read_to_string(&commitment).unwrap();
    assert_eq!(saved, "proof-v1 seats-v1 0 2 1 2\n");
    let resume = |phase| {
        let output = invoke(phase);
        assert_eq!(fs::read_to_string(&commitment).unwrap(), saved);
        output
    };
    assert_eq!(
        resume("reordered"),
        "different proof input; no new launch\n"
    );

    let issued = Some((0, 2));
    let compatible = direct(spend, issued, 3, fresh, 1).unwrap();
    let mapped = direct(spend, Some((0, 3)), 3, fresh, 1).unwrap();
    let drain = direct(spend, issued, 1, stale, 1).unwrap_err();
    let stale_quote = direct(spend, issued, 3, stale, 1).unwrap();
    let one_seat = Some((0, 1));
    let prior = direct(spend, one_seat, 3, fresh, 1).unwrap();
    let lower = direct(spend, one_seat, 2, fresh, 1).unwrap();
    let mut eligible = fresh;
    eligible[1][0] = false;
    let fallback = direct(spend, one_seat, 2, eligible, 1).unwrap();
    let below = direct(spend, one_seat, 0, stale, 1).unwrap_err();
    let repriced = direct(spend, None, 2, fresh, 4).unwrap();
    assert_eq!(
        resume("resume"),
        format!(
            "reopened 0..2 option 1\n\
             compatible Ok({compatible:?})\n\
             unmapped unverified exposure; no new launch\n\
             mapped Ok({mapped:?})\n\
             drain Err(Overcommitted({drain}))\n\
             stale Ok({stale_quote:?})\n\
             before withdrawal Ok({prior:?})\n\
             ceiling only Ok({lower:?})\n\
             fallback in old rows: false\n\
             after withdrawal Ok({fallback:?})\n\
             below live spend Err(Overcommitted({below}))\n\
             repriced Ok({repriced:?})\n"
        )
    );
}

fn machine_recipe(archive: &Path) {
    let project = client(archive, "machine-caller", true, MACHINE_SOURCES);
    verify_resolution(&project, archive, "machine-caller", "std");
    assert_eq!(
        run(caller_cargo(&project).args(["run", "--locked", "--offline", "--quiet"])),
        concat!(
            "1 switch effect(s): opening 0, row 1; preflight allowed\n",
            "2 switch effect(s): opening 0, row 0; preflight refused\n",
            "preflight withheld: verified 0 of 3 effects\n",
            "preflight withheld: verified 2 of 3 effects\n",
            "preflight withheld: unknown effect tip\n",
            "3 switch effect(s): opening 0, row 1; preflight allowed\n",
        )
    );

    fs::create_dir(project.join("tests")).unwrap();
    fs::write(
        project.join("tests/workflow_preflight.rs"),
        include_str!("support/workflow_preflight.rs"),
    )
    .unwrap();
    run_cases(
        &project,
        &["--test", "workflow_preflight"],
        &["workflow_preflight"],
    );
}

#[test]
#[ignore = "packages and runs two standalone offline clients"]
fn documented_consumer_builds_from_the_archive() {
    let root = std::env::temp_dir().join(format!("morph-archive-caller-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let scratch = Scratch(root);
    run(Command::new(env!("CARGO"))
        .current_dir(kernel())
        .env("CARGO_TARGET_DIR", &scratch.0)
        .args([
            "package",
            "--allow-dirty",
            "--offline",
            "--locked",
            "-p",
            "morph",
        ]));
    let name = format!("morph-{}", env!("CARGO_PKG_VERSION"));
    let unpacked = scratch.0.join("unpacked");
    fs::create_dir(&unpacked).unwrap();
    run(Command::new("tar")
        .args(["-xf"])
        .arg(scratch.0.join("package").join(format!("{name}.crate")))
        .arg("-C")
        .arg(&unpacked));
    let archive = unpacked.join(name);
    assert!(archive.join("LICENSE").is_file());
    assert!(!archive.join("tests").exists());
    assert!(!archive.join("docs/proofs/lean").exists());
    assert!(!archive.join("control").exists());
    core_recipe(&archive);
    machine_recipe(&archive);
}
