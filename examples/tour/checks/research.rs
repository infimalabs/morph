use super::{Check, check};

pub(super) const CHECKS: &[Check] = &[
    check(
        "cargo run --offline --release --example six_parts",
        &[
            (
                "rounding each step loses inputs; six whole coefficients restore them",
                &[
                    "\n÷ golden     returns 2531 of 4096                         4096 of 4096   first lost: 1 -> 1 -> 2\n",
                ],
            ),
            (
                "After 20 divisions the rounded sizes are one value and the six-part ones still 4,096",
                &["\n   20                         1        4096   4096   1\n"],
            ),
            (
                "111 bits after 160 golden steps",
                &["\n  160        110        111         64         32\n"],
            ),
            (
                "two of the six parts are seen by neither reading",
                &["\n  parts seen by neither, even side by side                              2\n"],
            ),
            (
                "read again after the quantity moves by the other ratio, either reading sees all 6 of 6",
                &[
                    "\n  golden reading, before and after one and two plastic steps  sees 6 of 6 parts\n",
                    "\n  plastic reading, before and after one golden step           sees 6 of 6 parts\n",
                ],
            ),
        ],
    ),
    // Identities sheet: each replay pins its entry's status and the figures or
    // named tests behind it.
    check(
        "cargo run --locked --offline --release --example identities",
        &[(
            "proved for both roots and all integer ticks; the replays check the four root shifts,",
            &[
                "golden + 1 = 2.6180339887 = golden to the power 2; golden - 1 = 0.6180339887 = golden to the power -1",
                "plastic + 1 = 2.3247179572 = plastic to the power 3; plastic - 1 = 0.3247179572 = plastic to the power -4",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example atlas -- LOCAL.REWRITE",
        &[(
            "proved for both roots; replay checks both regroupings.",
            &[
                "12 cuts as 9 + 3 or as 7 + 5",
                "The plastic pieces with exponents −3, −4, −5 regroup as (−1, −5) or (−3, −2)",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --lib reference_matrix_survives",
        &[(
            "proved for all $b>0$ (normalized at $f_0$), shortest lossless open stubs, one plane; replay checks four masks.",
            &[
                "test experimental::shunt::tests::reference_matrix_survives_four_masks_but_local_slopes_do_not ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --example joining_return -- first_differing_read launch_cost::report --nocapture &&
cargo run --locked --offline --release --features experimental --example atlas -- LOCAL.REWRITE",
        &[(
            r#"proved for integer tapes, $m,n\ge1$; replay checks orders 1 and 2, minima at $m=2,4$ and the joint indices."#,
            &[
                "test register_walk::first_differing_read ... ok",
                "test launch_cost::report ... ok",
                "2 matched reads, any span: minimum 3 changed launches",
                "4 matched reads, any span: minimum 25 changed launches",
                "same 2 arrivals; first differing derivative 1; parity -2 vs 0",
                "same 6 arrivals; first differing derivative 2; parity -2 vs 0",
                "with integer image index 23",
                "Golden paired with plastic has value index 1; paired with supersilver it has index 4, or 16 with the golden slope remainder",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --example identities family -- --nocapture &&
cargo test --locked --offline --test sheet_interpolation",
        &[(
            "the reflection and both rests in $q$, $x$ and $r$",
            &[
                "test family ... ok",
                "test the_sheets_rational_displays_hold_in_their_free_variables ... ok",
                "  -3 | 0.322185 | 3.103803 |",
                "  +3 | 1.879385 | 0.532089 |",
                "  +2 | 1.618034 | 0.618034 | -0.618034 and -1.000000",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --example pump_entry octonion::",
        &[(
            "proved on ordinary octonions; replay checks [fits](../../../examples/pump_entry/octonion.rs) and [six ticks per start](../../../examples/pump_entry/octonion/probes.rs).",
            &[
                "test octonion::probes::the_fitted_action_is_a_hopf_reading_of_the_start ... ok",
                "test octonion::the_unit_column_recovers_the_element_but_can_hide_four_sign_changes ... ok",
                "test octonion::ordinary_gray_scan_reads_signed_coordinates_and_returns_with_a_sign ... ok",
                "test octonion::probes::one_chosen_or_two_fixed_probes_can_be_fooled_but_three_fixed_cannot ... ok",
                "test octonion::trace::each_obstruction_alone_excludes_two_left_steps ... ok",
                "test octonion::probes::two_probes_chosen_from_c_expose_every_two_step_action ... ok",
                "test octonion::trace::products_through_three_axes_span_the_external_matrix_frame ... ok",
                "test octonion::trace::recover_two_left_steps_from_columns_and_price_the_unit_fit ... ok",
                "test octonion::probes::the_grouping_defect_is_a_scaled_isometry_off_the_quaternion_span ... ok",
                "test octonion::trace::nearest_two_steps_keep_one_rotation_block_not_one_coordinate ... ok",
                "test octonion::probes::one_orbit_always_fits_a_single_left_step ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --example atlas sphere_distances",
        &[(
            "proved for opposite null planes; [three probes](../../../examples/atlas/null_planes.rs) check the slice inverse and a phase tie.",
            &[
                "test frame::null_planes::sphere_distances_recover_the_line_but_not_its_phase ... ok",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example atlas -- FRAME.TURN",
        &[(
            "proved for all nonzero pairs; exact interpolation checks the metric, not the two classifications.",
            &[
                "the squared middle sine of the split planes agree at 1/6",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --example atlas sphere_phase",
        &[(
            "proved off zero; replay checks the tangent quadratics on axes and pair sums.",
            &[
                "test frame::null_planes::sphere_phase_is_a_unit_tangent_from_two_chosen_angles ... ok",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example stream_closure -- --fragments",
        &[(
            "proved for such affine models; replay includes incompatible reads and a changed target.",
            &[
                "row [1, 2] = 520; unresolved=0 forecast=Ok((9, 1))",
                "different units: target",
                "contradictory extra: target",
                "fresh dynamics change: target",
                "fixed echo: 14 reads, 1 correct, 0 wrong, 6 abstained",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example atlas -- --card SENSE.ALIAS",
        &[(
            "proved for integer starts; [SENSE.ALIAS](../../atlas/sense.md#sensealias--what-sampling-cannot-see) checks the linear inverse on a basis and a held-out read.",
            &[
                "Split scan 1213121: the bottom unit reads [0, 0, 0, 0, 0, -1, 0, 0]",
                "a held-out label-3 step reads 37, as forecast; closing instead restores [1, 2, 3, 4, 5, 6, 7, 8]",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --example pump_entry ordinary_gray_scan -- --nocapture",
        &[(
            "proved for every imaginary unit triple and unit probe",
            &[
                "test octonion::ordinary_gray_scan_reads_signed_coordinates_and_returns_with_a_sign ... ok",
                "test octonion::ordinary_gray_scan_volume_is_the_associator_to_the_fourth ... ok",
                "test octonion::ordinary_gray_scan_spectrum_separates_volume_from_worst_gain ... ok",
                "v=e4: squared error 19.53125, worst gain 2.08, condition 2.763",
                "v=e2: squared error 19.53125, worst gain 2.42, condition 3.759",
                "v=u: squared error 19.53125, worst gain 2.50, condition 4.000",
                "Fixed e1,e2,e4: probes along 1, 2+e3, 1+e3 give 25g = [0, 16, 25]",
                "1213121 on 1..8 reads [1, -2, -4, -3, -7, 8, -6, -5]",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --example pump_entry three_shortest_probes -- --nocapture",
        &[(
            "proved for this walk and each probe set named, all $m>1$; replays check the Gram determinant, both signed sections and each stated index, divisor and error except the bound 96.",
            &[
                "test hermitian_corner::half_product::three_shortest_probes_read_a_closed_walk_at_every_binary_precision ... ok",
                "test hermitian_corner::half_product::walk_repairs::three_shortest_probes_change_four_reads_without_changing_the_local_gram ... ok",
                "test hermitian_corner::half_product::walk_repairs::three_shortest_probes_plus_four_reads_need_one_from_each_pair ... ok",
                "test hermitian_corner::half_product::walk_repairs::three_shortest_probes_score_every_shortest_fourth_probe ... ok",
                "test hermitian_corner::half_product::prefix::three_shortest_probes_repair_each_failed_reading_by_its_defect ... ok",
                "test hermitian_corner::half_product::replacement::three_shortest_probes_lose_a_tetracode_of_middle_reads ... ok",
                "test hermitian_corner::half_product::replacement::three_shortest_probes_take_z_at_two_address_differences ... ok",
                "test hermitian_corner::half_product::replacement::three_shortest_probes_repair_every_non_mate_pair_by_ternary_reduction ... ok",
                "Wilson reading index 3969",
                "Smith: 20 ones then [3, 3, 21, 21]",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example atlas -- DIAL.ENTRY",
        &[(
            "the replay checks tangency and a negative landing",
            &[
                "from state 1 a charge of 2 is safe and lands at 3",
                "from 0.5 a charge of 2 lands at −1",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example pump_entry -- --mirror",
        &[(
            "the replay checks both orders from unity",
            &[
                "[1.0, 2.0] tick 1:            2.000000000            1.333333333",
                "[2.0, 1.0] tick 1:           -1.000000000            1.666666667",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example pump_entry -- --family",
        &[(
            r#"the replay checks all pairs from $\{1,\ldots,6\}$"#,
            &[
                "resets 2 and 3: nonzero collision at forward 379/67, outside the dial",
                "Reciprocal    -9/8      5/3       359/162    Reciprocal -9/8",
                "Forward        9/5      5/3       275/126    Forward 9/5",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --example pump_entry shared_landing -- --nocapture",
        &[(
            "the replay contrasts a fixed and a moving collision with a shared refusal",
            &[
                "test mirror::shared_landing_is_not_a_shared_refusal ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --example pump_swap residual_balance",
        &[(
            "the replay checks the double root and both sides",
            &[
                "test residual_balance_is_not_a_sequence_of_ticks ... ok",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example pump_entry -- --encounter",
        &[(
            "the replay checks the swap and its aftermath",
            &[
                "q=1 gives [1.5, 0.8]; q=-3/4 gives [0.8, 1.5]",
                "same 6/5 product, swapped ports",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --example pump_entry serial_returns -- --nocapture",
        &[(
            "the replay repeats each order eight times",
            &[
                "test mirror::serial_returns ... ok",
                "[Forward, Reciprocal], q=0.911578566: 1 -> 1.436491673 -> 1.000000000",
                "[Reciprocal, Forward], q=-0.687197203: 1 -> 1.422733046 -> 1.000000000",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --example pump_entry three_starts -- --nocapture",
        &[(
            r#"the branches at $q=-1,y=2$ carry $\sqrt{33}$"#,
            &[
                "test mirror::three_starts_reach_the_same_supergolden_landing ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --example pump_entry prescaled_orbits -- --nocapture",
        &[(
            "checks five integer charges and a reciprocal pair",
            &[
                "test mirror::prescaled_orbits ... ok",
                "reciprocal pairing edge 1.541229264 maps to -2.000000000",
                "paired reciprocal charges 1 and -1.054901661: four signed ticks agree after the affine change",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example pump_entry -- --locks",
        &[(
            r#"proved for $n\ge2$, $0<q<3/\sqrt[3]4$, predecessors left of $-\sqrt{q/3}$; replay estimates the limit and checks $n=2,\ldots,12$."#,
            &[
                "2   1.259921050",
                "12  0.017094154    1.502452     2.217904",
                "K = 1.0177541735, 9/(4K) = 2.2107500",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --release --features experimental --lib rank::clock::tests",
        &[(
            "proved for every companion $L_{-a,b}$; replay checks nine clocks and their strides.",
            &[
                "test experimental::rank::clock::tests::powered_clocks_match_dense_samples_and_compose ... ok",
                "test experimental::rank::clock::tests::nine_clocks_step_and_undo_the_same_words ... ok",
                "test experimental::rank::clock::tests::coarse_words_do_not_reveal_hidden_phases_or_license_another_grid ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --example dimension_dial forward_switches
cargo test --locked --offline --features experimental --example atlas hankel_face",
        &[
            (
                "Exact search certifies the shortest nonempty return and all twelve spellings",
                &["test area::forward_switches_return_the_frame_and_generate_a_shear_and_cycle ... ok"],
            ),
            (
                "the face replay compares carrying with restarting",
                &["test frame::hankel_face_carries_the_cubic_through_both_zorn_bracketings ... ok"],
            ),
        ],
    ),
    check(
        "cargo test --locked --offline --features experimental --example atlas plastic_planes",
        &[(
            "both signs and two starts with identical lengths and initial reading but different next readings",
            &["test frame::plastic_layers::plastic_planes_multiply_onto_their_faster_lines ... ok"],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example atlas volume_tape::
cargo test --locked --offline --features experimental --example atlas seven_volumes",
        &[(
            "proved for exact gains. The tests check the ten- and six-row rank certificates and separation of the last signed candidates.",
            &[
                "test frame::volume_tape::fixed::fixed_gains_separate_after_ten_plastic_ticks ... ok",
                "test frame::volume_tape::adaptive::moving_plane_six_gains_leave_at_most_sixteen_dyad_pairs ... ok",
                "test frame::null_planes::seven_volumes_separate_the_last_signed_completions ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example frame_rulers stripe_indices_and_shifted_plastic_endpoints",
        &[(
            "the plastic difference indices at strides 1–5 and the four shifts on basis seeds.",
            &[
                "test interval::sums::tests::stripe_indices_and_shifted_plastic_endpoints ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example frame_rulers any_five_words_reconstruct",
        &[(
            r#"proved for every sum of the two histories on the same clock; the replay reconstructs every five-word window over $\{-1,0,1\}$."#,
            &[
                "test demix::tests::any_five_words_reconstruct_before_the_next_reveal ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example frame_rulers balances_every_window",
        &[(
            r#"proved on every finite interval, including the empty one; the replay compares both signs with direct sums for $0\le l\le r\le8$ on basis histories."#,
            &[
                "test interval::sums::tests::balances_every_window_and_prices_the_actual_defects ... ok",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --example identities",
        &[(
            r#"proved for positive odds by substituting $M(x)=\tanh((\log x)/2)$ in the addition law; the replay composes golden and plastic."#,
            &[
                "first share less second: one 0, golden +0.236068, plastic +0.139681",
                "golden then plastic +0.181877",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --lib presets_equal_and_custom_weights",
        &[(
            "proved for every such budget and weight list; the replay checks monotone ends and the final total on four lists, including zero weights.",
            &[
                "test split::integer::tests::presets_equal_and_custom_weights_share_one_entry_point ... ok",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --features experimental --example atlas -- FRAME.BALL",
        &[(
            "proved for every central cylindrical cut of a uniform ball; the replay reads $t=3/4$ and $15/16$.",
            &[
                "a cut at disk fraction 3/4 reads skin 1/2 and bulk 7/8, and 15/16 reads 3/4 and 63/64",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib a_disk_of_any_curvature",
        &[(
            r#"proved through the first antipode, with no cutoff for $K\le0$; independent polar integration checks both signs at seven radii up to $\pi$ for $K=-1,-1/4,0,1/2,1$ within $10^{-9}$."#,
            &[
                "test experimental::dial::tests::a_disk_of_any_curvature_has_the_conic_for_its_rim_and_area ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib curved_readings_match_a_sampled_surface",
        &[(
            "proved for any pair on the simply connected constant-curvature surface; the replay compares 64 cell radii with surface samples at $K=-1,2$ within $0.02$.",
            &[
                "test experimental::fill::tests::curved::curved_readings_match_a_sampled_surface ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example frame_rulers curved_cut",
        &[(
            "proved for every finite frontier under the stated edits; the replay integrates two mixed frontiers, tries a stale CDF and checks the half-radius and address figures.",
            &[
                "test curved_cut::curved_cut_direct_and_inverse_bulk_odds_have_different_domains ... ok",
                "test curved_cut::curved_cut_single_constraint_controls_fail_the_other_measure ... ok",
                "test curved_cut::curved_cut_stale_ancestor_preserves_skin_but_loses_bulk ... ok",
                "test curved_cut::curved_cut_equal_moments_separate_at_half_radius ... ok",
                "test curved_cut::curved_cut_address_error_from_skin_or_bulk ... ok",
                "test curved_cut::curved_cut_disjoint_edits_keep_mixed_frontier_shares ... ok",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --features experimental --example atlas -- HARM.READ",
        &[(
            r#"proved for every held unit gain with compatible oriented samples; the replay recovers a turn and its reverse at $20^\circ$ despite equal scalar readings."#,
            &[
                "at 20 degrees the reading 2·cos(20°) = 1.8794 is the dial's rest at charge 3, and the turn and its mirror image give the same reading",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib hidden_path_modes_match_all_pickup_masks",
        &[(
            "proved for every uniform open path with the stated hopping; the replay checks every pickup mask through eight sites.",
            &[
                "test experimental::star::tests::hidden_path_modes_match_all_pickup_masks ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib experimental::binary_port::",
        &[(
            "proved for every fixed binary qubit effect; the replay checks contrast bounds and shared-sum feasibility, not junction dynamics.",
            &[
                "test experimental::binary_port::tests::a_quiet_hub_and_a_constant_background_have_no_contrast ... ok",
                "test experimental::binary_port::tests::a_fixed_effect_can_require_off_grid_probabilities ... ok",
                "test experimental::binary_port::tests::maximum_denominator_keeps_the_physical_contrast_cap_exact ... ok",
                "test experimental::binary_port::tests::interval_data_distinguish_a_guaranteed_contrast_from_unresolved ... ok",
                "test experimental::binary_port::tests::rejects_invalid_or_incompatible_data_instead_of_certifying_blindness ... ok",
                "test experimental::binary_port::tests::strongest_direction_can_lie_between_axes ... ok",
                "test experimental::binary_port::tests::shared_sum_can_force_an_impossible_contrast_or_an_interior_tangency ... ok",
                "test experimental::binary_port::tests::agrees_with_enumerated_physical_effects_on_small_boxes ... ok",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --features experimental --example atlas -- FRAME.EXT",
        &[(
            r#"proved for every invertible complex $M$; [FRAME.EXT](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) checks the sharp three-step example $z\mapsto2iz$ on a real basis."#,
            &[
                "Three left steps send z to 2iz; in four rounds from 1 the squared chordal distance to infinity falls from 1/2 to 1/257",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example harmonic_read strain::",
        &[(
            "the replay checks the neutral tick, pure endpoints and equal coefficients",
            &[
                "test strain::equal_coefficients_forget_direction_in_energy_not_stress ... ok",
                "test strain::zero_charge_ticks_read_both_invariants ... ok",
                "test strain::pure_endpoints_hold_the_native_rests ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example pump_entry old_cusp_dates",
        &[(
            "the replay checks the two chart poles, the distance ratios in both directions and a second rational ray at time zero",
            &["test salem::rung_detector::the_old_cusp_dates_a_salem_tick_but_not_its_orbit ... ok"],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example pump_entry -- the_blend_of_the_dual finite_rungs_rotate the_cartan_determinant",
        &[(
            "the replay checks reciprocity through rank 15, the finite half-turns and the coefficients at rank 10",
            &[
                "test salem::the_blend_of_the_dual_plastic_laws_is_the_palindromic_coxeter_polynomial ... ok",
                "test salem::the_cartan_determinant_is_the_ladder_at_unity ... ok",
                "test salem::finite_rungs_rotate_and_only_e7_and_e8_invert_at_half_period ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example pump_entry -- adjacent_rank_gcd neighbour_trial_tolerance",
        &[(
            r#"proved for adjacent ranks $n,n+1$ with $n\ge3$; the replay checks the recurrence and coprimality for $3\le n\le60$ and both residual bounds at ranks 9 and 10."#,
            &[
                "test salem::adjacent::neighbour_trial_tolerance_rejects_but_cannot_certify_a_step_down ... ok",
                "test salem::adjacent::adjacent_rank_gcd_and_three_residuals ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example pump_entry -- the_blend_is_the_weyl every_salem_rung_splits_off",
        &[(
            r#"proved for the form split at every $n\ge10$, not a split of the tick; the replay checks the tails at ranks 11–24 and the unimodular orbit basis only at ranks 3–15."#,
            &[
                "test salem::the_blend_is_the_weyl_coxeter_element_on_a_lattice_whose_signature_decides ... ok",
                "test salem::every_salem_rung_splits_off_its_unimodular_rank_ten_block ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example pump_entry -- forward_and_reciprocal_laws_close the_tick_marks_infinity",
        &[(
            "the replay checks integer charges $-6$ through $6$ for the cubic and $-3$ through $3$ for the fixed point at infinity",
            &[
                "test salem::the_tick_marks_infinity_and_does_not_commute_with_inversion ... ok",
                "test salem::forward_and_reciprocal_laws_close_into_one_trace_cubic ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib identities_hold_exactly_at_whole_coefficients",
        &[(
            "the replay checks reversal, both endpoint values and the slope at 2",
            &[
                "test experimental::unified::tests::identities_hold_exactly_at_whole_coefficients ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib folded_history",
        &[(
            "the replay checks recovery of both slots from six top-coefficient reads",
            &[
                "test experimental::unified::tests::folded_history_is_six_words_read_back_from_six_top_coefficients ... ok",
                "test experimental::unified::tests::folded_history_trace_reader_pays_the_trace_discriminant_squared ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib -- hessian_is_the_ laguerre_tick_is_its_own_mirror unity_square_is_scale_invariant",
        &[(
            r#"the replay checks the radicand for integers $|a|,|b|\le6$, $|x|\le4$"#,
            &[
                "test experimental::unified::tests::hessian_is_the_laguerre_radicand_and_reverses_with_the_law ... ok",
                "test experimental::unified::tests::unity_square_is_scale_invariant_but_its_signed_root_need_not_be_positive ... ok",
                "test experimental::unified::tests::laguerre_tick_is_its_own_mirror ... ok",
                "test experimental::unified::tests::hessian_is_the_squared_margin_at_every_rest ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example pump_entry every_three_armed_star_blends",
        &[(
            "the star blend for seven arm pairs through $r=20$",
            &[
                "test salem::every_three_armed_star_blends_its_short_arm_law_with_the_reversal ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example frame_rulers two_speed",
        &[(
            r#"proved for every record pair; the tests check $\Delta$, a fit, a refusal and the routed box."#,
            &[
                "test two_speed::determinant_starts_at_delay_four ... ok",
                "test two_speed::changed_launches_fit_or_refuse_but_never_certify_repeats ... ok",
                "test two_speed::collision_ties_once_and_separates_at_doubled_transit ... ok",
                "test two_speed::routed_box_is_recovered_only_with_the_second_run ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib three_affine_floors_and_one_shared_stretch",
        &[(
            "proved for every star; the test checks the three floor families through rank 18 or 21 and the $k=3$ laws.",
            &[
                "test experimental::star::tests::three_affine_floors_and_one_shared_stretch ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example pump_entry common_hub_weight_tunes_a_parabolic_star",
        &[(
            r#"proved for every star. On arms $(1,1,1)$, $(1,2,5)$ and $(2,3,5)$ the test checks the fixed profile and four-lap shear to $10^{-12}$. At $g_* \pm 10^{-5}$ the squared onset ratios differ from one by less than $2\times10^{-4}$."#,
            &[
                "test salem::common_hub_weight_tunes_a_parabolic_star ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example frame_rulers prefix_counts -- --nocapture",
        &[(
            "proved for the listed words; the 900-pair binary scan is a finite measurement.",
            &[
                "test prefix_counts::tests::neutral_alternating_word_stays_balanced ... ok",
                "test prefix_counts::tests::million_prefix_peaks_match_independent_counts ... ok",
                "test prefix_counts::tests::block_extrema_match_every_short_prefix ... ok",
                "test prefix_counts::binary_balance::all_short_binary_rules_against_prefix_extrema ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib closed_forms_match_the_ordered_cartan_law_and_determinant
cargo test --locked --offline --features experimental --example shell_growth closing_a_mirror_pair",
        &[(
            r#"proved for every star; the tests check all sorted arms with $a\le4$, $b\le5$, $c\le8$ and $D_r$ at $r=7,9$."#,
            &[
                "test experimental::star::tests::closed_forms_match_the_ordered_cartan_law_and_determinant ... ok",
                "test chambers::closing_a_mirror_pair_removes_its_first_chamber_at_the_braid_length ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --test gate_rows one_hidden_reading_keeps_the_sheets_and_costs_spacing",
        &[(
            "proved for the norm in every number field and for spacing in totally real fields (degree four for the window). The test checks the floors $0.905$ for the heptagon ($D=49$) and $0.578$ for the window ($D=725$).",
            &[
                "test one_hidden_reading_keeps_the_sheets_and_costs_spacing ... ok",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example frame_rulers -- --diffraction",
        &[(
            "proved for the displayed identities; pure-point diffraction is cited above; the replay asserts each finite-$N$ comparison.",
            &[
                "complete labeled block: 60 tiles; parent recovery, reflection and contraction pass",
                "complete labeled block: 3809 tiles; parent recovery, reflection and contraction pass",
                "homometric nonreflected specimens: exact pair-separation multiset and equal sampled intensity",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example joining_return -- --register-walk",
        &[(
            "the replay asserts the divisions and the ten-turn counts",
            &[
                "nested and disjoint edits preserve the root discounted total",
                "rank 4, k=1: 10 reachable residues",
                "rank 4, k=2: 51 reachable residues",
                "rank 4, k=3: 180 reachable residues",
                "rank 4, k=4: 501 reachable residues",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --example joining_return super_ratio",
        &[(
            "proved for $p=1,2$; the tests check both sign reads and the step's undo.",
            &[
                "test super_ratio::super_ratio_mirror_clock_restores_signed_seed ... ok",
                "test super_ratio::golden_pair_schedules ... ok",
                "test super_ratio::super_ratio_pulses_separate_fixed_reads_from_free_modes ... ok",
                "test super_ratio::supersilver_reading_separates_three_slots_at_inverse_square_spacing ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib star::witness
cargo test --locked --offline --features experimental --test cubic_stretches",
        &[(
            "proved in general; the tests check the named trees, each refusal, the pivot slope and the $(17,49,15)$ obstruction; exhaustive searches run only with `--release -- --ignored`.",
            &[
                "test experimental::star::witness::tests::every_center_row_builds_back_its_own_certified_tree ... ok",
                "test experimental::star::witness::tests::the_named_stretches_have_their_level_trees ... ok",
                "test experimental::star::witness::tests::a_hub_root_gives_real_expansion_only_above_four ... ok",
                "test experimental::star::witness::tests::each_failing_condition_is_named ... ok",
                "test the_center_pivots_slope_is_the_squared_length_of_the_mode ... ok",
                "test no_level_tree_carries_seventeen_forty_nine_fifteen ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --test cubic_stretches clock_structure
cargo test --locked --offline --features experimental --test cubic_stretches pivots_slope",
        &[(
            "proved for every simply laced forest; the tests check the unfolding, its limits and the nine-node weights.",
            &[
                "test clock_structure_has_limits ... ok",
                "test clock_structure_reads_the_whole_law ... ok",
                "test the_center_pivots_slope_is_the_squared_length_of_the_mode ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --test cubic_stretches tree_determinant",
        &[(
            "interpolation in $u$ decides each determinant on every tree through eight nodes and its class matrix",
            &[
                "test the_tree_determinant_bars_both_triangles_once_connectors_have_classes ... ok",
                "test the_three_type_tree_has_the_tree_determinant ... ok",
                "test the_tree_determinant_decides_small_class_matrices ... ok",
                "test every_small_tree_has_the_tree_determinant ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib leaves_and_branch_points
cargo test --locked --offline --features experimental --lib leaf_at_infinity",
        &[(
            "the tests check both displays exactly on every tree through nine nodes",
            &[
                "test experimental::star::tests::a_trees_law_is_one_determinant_on_its_leaves_and_branch_points ... ok",
                "test experimental::star::tests::a_leaf_at_infinity_drops_out_and_leaves_the_ceiling ... ok",
                "test experimental::star::tests::a_leaf_at_infinity_leaves_one_factor_in_the_law ... ok",
            ],
        )],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example atlas -- FRAME.EXT",
        &[(
            r#"proved in general; the replay checks products, paired clocks, integer probe pairs at $k=1,\ldots,6$ and [cell gains]"#,
            &[
                "After 12 plastic ticks, the predicted Euclidean four-volume relative to the start is 5895/14 for padded golden then plastic versus 4902/14 for two more plastic ticks. Both match the moved edges.",
                "On the eight even slots plastic and padded golden keep Zorn's split octonion product on all 64 basis pairs; bare golden keeps its (4,4) norm and breaks 12",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib the_identity_catalog_reads_on_the_ladder",
        &[(
            r#"proved; `the_identity_catalog_reads_on_the_ladder` checks the $\Phi_4$ and $\Phi_6$ factorizations, the delay-zero blend, the values at $2$ that keep supersilver off the ladder for arms up to $20$, and $(x-1)P_{1,b}-x^bM_2=1$ for $b\le30$ with a window determinant $\pm1$ for $b\le12$. The quartic count is cited from the linked census, not checked here."#,
            &[
                "test experimental::star::tests::the_identity_catalog_reads_on_the_ladder ... ok",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --features experimental --lib unit_law::tests
cargo test --release --locked --offline --features experimental --lib no_thirty_node -- --ignored",
        &[(
            r#"proved for the reader's certificates; the star census is an exhaustive measurement over $a+b+c\le64$."#,
            &[
                "test experimental::unit_law::tests::log_mahler_digits_need_a_root_bracket_inside_one_rounding_bin ... ok",
                "test experimental::unit_law::tests::period_is_the_least_common_multiple_of_turn_orders ... ok",
                "test experimental::unit_law::tests::two_star_laws_with_different_turns_share_one_residual_factor ... ok",
                "test experimental::unit_law::tests::clock_spectra_distinguish_turns_stretch_and_reducible_growth ... ok",
                "test experimental::unit_law::tests::residual_factors_tell_a_new_factor_a_pure_turn_and_a_repeat_apart ... ok",
                "test experimental::unit_law::tests::backward_star_directions_count_only_the_pisot_conjugates ... ok",
                "test experimental::unit_law::tests::degree_bound_keeps_high_order_turns ... ok",
                "test experimental::unit_law::tests::no_pair_of_short_arms_has_a_reciprocal_ceiling ... ok",
                "test experimental::unit_law::tests::backward_stars_never_expand_beyond_the_ceilings_inner_conjugates ... ok",
                "test experimental::unit_law::tests::sorted_star_law_census_separates_refusal_from_growth ... ok",
                "test experimental::star::tests::no_thirty_node_tree_has_a_quintic_stretch ... ok",
            ],
        )],
    ),
];
