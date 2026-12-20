use super::{Check, check};

pub(super) const CHECKS: &[Check] = &[
    check(
        "demo aligned_splits",
        &[
            (
                "the second read places its excess in `[8,9)`",
                &["[0,8): -1 events", "[8,9): +1 events"],
            ),
            (
                "A move from 0 to 1 is invisible to both",
                &["0 -> 1: both bin counts unchanged: true"],
            ),
            (
                "Forget the fine receipt",
                &[
                    "plastic refuses without released crossing detail, answers [1, 0] vs [0, 1] with it",
                ],
            ),
        ],
    ),
    check(
        "demo progressive_palette",
        &[
            (
                "**5,386.216553**, below all four ordinary progressive streams",
                &[
                    "summary clusters morph 5386.216553 2 clusters",
                    "gate family=clusters strict_all_rivals=pass",
                ],
            ),
            (
                "octree and dyadic won the gradient and edge families",
                &[
                    "summary gradient octree 3473.394368",
                    "summary gradient morph 3602.597005",
                    "summary edges dyadic 6451.889567",
                    "summary edges morph 6923.295817",
                ],
            ),
        ],
    ),
    check(
        "demo scratch_layout",
        &[
            (
                "beat balanced random on every worst-loss row",
                &[
                    "beat balanced random on 8 rows",
                    "beat balanced random on 8 rows",
                ],
            ),
            (
                "Plastic beat `x+2y` once, tied once and lost six times",
                &["plastic-turn worst loss vs x+2y: 1 wins 1 ties 6 losses"],
            ),
            (
                "golden/root-two tied once and lost seven times",
                &["golden-root2-turn worst loss vs x+2y: 0 wins 1 ties 7 losses"],
            ),
            (
                "The fixed `x+7y` layout matched plastic's one win",
                &[
                    "summary 53 no 36 lattice-x+7y 2 ",
                    "summary 53 no 36 plastic-turn 2 ",
                    "summary 53 no 36 lattice-tuned 3 ",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --shared",
        &[
            (
                "**All eight signs agree in 2/256 independent patterns, versus 256/256 aligned.**",
                &["All signs agree: 2/256 independent vs 256/256 aligned."],
            ),
            (
                "**256 common slowdowns but also rings on all 256 staggered slowdowns**",
                &[
                    "Slow readiness: 256 timely, 256 notices,",
                    "StaggerSlow readiness: 0 timely, 256 notices,",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example phase_leftovers",
        &[
            ("**1/64**", &["wrap pulse | raw fraction | 1/64 hits"]),
            (
                "**both caught 64/64**",
                &[
                    "wrap pulse | wrapped fraction | 64/64 hits | mean delay 0",
                    "wrap pulse | unit vector | 64/64 hits | mean delay 0",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example curved_ball",
        &[
            (
                "**1.776467 at radius 1 and 2.354134 at radius 4**",
                &["1 | rim 1.776467 |", "4 | rim 2.354134 |"],
            ),
            (
                "**even odds at R = 3.352032**",
                &["Tube, bulk: even odds at R = 3.352032"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --depth",
        &[
            (
                "**four levels beat three in 18 of 64 cases; five beat four in 11**",
                &[
                    "3 to 4: cheaper/tied/dearer service [38, 14, 12], including alteration fee [18, 0, 46]",
                    "4 to 5: cheaper/tied/dearer service [24, 32, 8], including alteration fee [11, 0, 53]",
                ],
            ),
            (
                "**630 minutes**",
                &[
                    "Resolution persist: same 201600 whole jobs for both sensors; 630 input minutes differ",
                    "Resolution cancel: same 201600 whole jobs for both sensors; 0 input minutes differ",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --shapes",
        &[
            (
                "**60, 240 and 1,440 minutes each match or beat the chooser’s worst gap**",
                &[
                    "chooser: +150355/207694, +72.393% on step-up warm 1 price 1",
                    "Single windows with worst gap no larger than chooser (minutes): 60 240 1440",
                ],
            ),
            (
                "**every single window loses somewhere**",
                &["6/6 windows lose to the chooser by at least one percentage point somewhere."],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --history",
        &[
            (
                "six is cheapest after late growth, ten after shrinking",
                &[
                    "inherited, grew late, fee 1: bills [52, 54, 56, 62, 68], least 52 at 6\n",
                    "inherited, shrank, fee 1: bills [52, 36, 20, 26, 32], least 20 at 10\n",
                    "inherited, grew early, fee 1: bills [52, 48, 44, 50, 56], least 44 at 10\n",
                ],
            ),
            (
                "holding costs 20 on every path",
                &[
                    "matched, grew late, fee 1: bills [52, 36, 20, 26, 32], least 20 at 10\n",
                    "matched, shrank, fee 1: bills [52, 36, 20, 26, 32], least 20 at 10\n",
                    "matched, grew early, fee 1: bills [52, 36, 20, 26, 32], least 20 at 10\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example notice -- --scales",
        &[
            (
                "47 block updates versus 90 with one global switch",
                &[
                    "Local | 382 (+10) | 78 (-198) | 22 | 11 | 94/94/47 | 4/3/12",
                    "Global | 379 (+7) | 127 (-149) | 24 | 11 | 94/94/90 | 4/2/12",
                ],
            ),
            (
                "382 jobs with 78 job-ticks waiting",
                &["Shallow | 382 (+10) | 78 (-198) | 22 | 11 | 0/94/0 | 0/0/0"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example notice -- --battery",
        &[
            (
                "10 jobs either way",
                &["[3, 7, 0, 0] becomes [3, 0, 0, 7]. Count everything: 10 either way."],
            ),
            (
                "4, 5, 7 and 8 minutes",
                &["priced: [4, 3, 2, 2] | 4 5 7 8 | 6007 bits"],
            ),
            (
                "3, 0, 1 and 4 slots",
                &["minute 39: [3, 3, 2, 0] without the swap, [3, 0, 1, 4] with it"],
            ),
            (
                "324 jobs versus 293 for holding",
                &[
                    "Same 742 jobs offered: priced serves 324, always 341, hold 293, local 356.",
                    "hold: [0, 0, 0, 0] | – – – – | 5936 bits",
                ],
            ),
            (
                "356 without notices",
                &[
                    "local: [0, 0, 0, 0] | 1 1 1 1 | 5000 bits",
                    "Local: first different assignment at minute 33",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example notice -- --guide",
        &[
            (
                "1, 13, 1 and 1 parts out of 16",
                &[
                    "[1, 13, 1, 1] parts out of 16",
                    "16.00 bits, your forecast 2.40",
                ],
            ),
            (
                "41.83 bits against 44.00 for holding",
                &["Notice price (bits): 1. Rule says send. Hold 44.00 bits; send once 41.83 bits."],
            ),
            (
                "56.83 bits",
                &[
                    "Notice price (bits): 16. Rule says hold. Hold 44.00 bits; send once 56.83 bits.",
                ],
            ),
        ],
    ),
    check(
        "cargo run --locked --offline --release --features experimental --example demand_split",
        &[
            (
                "the forecast served 386 jobs against 244",
                &[
                    "Forecast 16   served     386",
                    "Last          served     244",
                ],
            ),
            (
                "sharing one method across queues served more jobs with fewer transfers",
                &[
                    "Count 16      served   93060",
                    "Local 16      served   90853",
                    "units reassigned: Count 47038, Local 52038",
                ],
            ),
            (
                "gave the fourth queue nothing",
                &["frozen at 1440: [6, 5, 4, 0]; hindsight [6, 5, 4, 0]"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --soaked",
        &[(
            "5,120,896 under capped clearance and 6,002,919 under the external range",
            &["3    4 | 235162 248197 237395 | (5120896, 5120896) | (6002919, 6002919)"],
        )],
    ),
    check(
        "cargo run --offline --release --example follow -- --soaked",
        &[(
            "Compare rent only after matching waiting, refusals and outstanding work in open service",
            &[
                "Follow vs matched fixed, open worker-ticks:",
                "Fixed request clipped to same grant.",
            ],
        )],
    ),
    check(
        "cargo run --offline --release --example matched -- --soaked",
        &[
            (
                "84,960 each",
                &[
                    "open warm 3: whole week (follower rent, fixed rent, service matched) Some((84960, 84960, true))",
                ],
            ),
            (
                "five of six",
                &["rent [72900, 72120], 6/6 priced and 5/6 matched on the judged day"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example day_ahead -- --soaked",
        &[
            (
                "100,801 supplied jobs",
                &["Supplied starting stock: 100801 queued jobs per stream, not observed arrivals."],
            ),
            (
                "generated minute counts",
                &["Generated minute counts: four classes, seven days."],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example restraint -- --soaked",
        &[(
            "131/264 finite and 264/264 open",
            &[
                "finite move price 16: yesterday 3061979, least held 2965498, exact in 131/264",
                "open move price 16: yesterday 26541526387, least held 26541526387, exact in 264/264",
            ],
        )],
    ),
    check(
        "cargo run --offline --release --example restraint -- --soaked-pairs",
        &[(
            "one finite pair was cheapest and all 100 open pairs tied",
            &[
                "finite picked warm 10 price 16: min 267824, 1 least",
                "open picked warm 10 price 16: min 874343334, 100 least",
            ],
        )],
    ),
    check(
        "cargo run --offline --release --example flux -- --soaked-flows",
        &[
            (
                "Immediate release costs **6,924,606**",
                &[
                    "0 3 4 | 286391 6924606 | 84873 65466 292 0",
                    "64 3 4 | 2234780 8830101 | 84873 65244 292 222",
                ],
            ),
            (
                "5,759,759 vs 6,002,919",
                &[
                    "warm 3 move 4: chooser 235162/6002919",
                    "peak hour: 282620/5759759",
                ],
            ),
            (
                "zero jerk and 4,788",
                &[
                    "hold                 4788       0       0       0",
                    "least bill           4788       0       0       0",
                    "least jerk           4788       0       0       0",
                ],
            ),
        ],
    ),
    check(
        "demo sample",
        &[(
            "A 55-event pattern overestimates by 119,040 bytes even with exactly 1,024 keeps in 4,096 events",
            &[
                "block golden: worst absolute error with 0 or 64 bytes, 4096 events, periods 1..64: period 55, mask 0x0012496d24925b69, signed error +119040 bytes\n",
                "block golden  1024:1024.000:+119040  1024:1024.000:+119040\n",
            ],
        )],
    ),
    check(
        "demo pool",
        &[(
            "six fixed workers finish all 640 calls and discard 2,944 units",
            &[
                "Fixed hindsight 1..=24: size 6, finished 640, minimum waste 2944; bank holds 8 simultaneous reservations.",
            ],
        )],
    ),
    check(
        "demo rates",
        &[
            (
                "first gets more slots at tick 5 with 16 slots, tick 4 with one",
                &[
                    "16 slots tick 5; one slot tick 4 (tie owned by second)",
                    "crossing tick 4: exact demand=16:16, slots=8:8",
                    "crossing tick 5: exact demand=16:32, slots=5:11",
                ],
            ),
            (
                "changes 31 owners instead of one",
                &["one slot transferred: row changes 31 owners; free placement changes 1\n"],
            ),
        ],
    ),
    check(
        "cargo build --locked --offline --release --example clock_packet --example summary_basis &&
cargo run --locked --offline --release --example relay -- examples/support/routing.txt &&
cargo run --locked --offline --release --example relay -- examples/support/routing.txt plastic",
        &[
            (
                "**`[599, 338, 635, 352, 671, 316, 635, 302]`**",
                &[
                    "recovered sums [599, 338, 635, 352, 671, 316, 635, 302]",
                    "recovered sums [599, 338, 635, 352, 671, 316, 635, 302]",
                ],
            ),
            (
                "`Negative control: Error: \"invalid or unused word\"`",
                &[
                    "Negative control: Error: \"invalid or unused word\"",
                    "Negative control: Error: \"invalid or unused word\"",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example branch_capacity -- 30
cargo run --offline --release --example branch_capacity -- 13
cargo run --offline --release --example governor
cargo run --offline --release --example common_dial -- 2
cargo run --offline --release --example common_dial -- 8",
        &[
            (
                "request `[8,24,4]` while retaining `[6,6,2]`",
                &["cap 30, before [16, 12, 4], held [6, 6, 2], requested [8, 24, 4]"],
            ),
            ("receive `[7,20,3]`", &["admitted [7, 20, 3], unused 0"]),
            (
                "the 14 committed slots cannot fit",
                &[
                    "cap 13, before [16, 12, 4], held [6, 6, 2], requested [8, 24, 4]\n  refused OverCapacity(14)",
                ],
            ),
            (
                "exchange all four slots forever",
                &["[4, 0] -> [0, 4] -> [4, 0]; total fixed, shares oscillate"],
            ),
            (
                "At 64 active slots the widths are `[32,16,16]`; at 128 they are `[111,14,3]`",
                &["at 64 active [32, 16, 16]; at 128 active [111, 14, 3]"],
            ),
            (
                "cuts overshoot from 9.7% to 1.2%",
                &[
                    "governor      settling=None  overshoot=  9.7%",
                    "observe effect settling=Some(33)  overshoot=  1.2%",
                ],
            ),
            (
                "(13 versus 33 ticks)",
                &[
                    "proportional  settling=Some(13)",
                    "observe effect settling=Some(33)",
                ],
            ),
            (
                "wrong output of 24 against a target of 64",
                &[
                    "response reverses; sensing delay 2, goal 64",
                    "governor      settling=None  overshoot=  0.0%  tail swing=  0.0  last service= 24.0",
                    "observe effect settling=None  overshoot=  0.0%  tail swing=  0.0  last service= 24.0",
                    "AIMD          settling=None  overshoot=  0.0%  tail swing=  0.0  last service= 24.0",
                    "proportional  settling=None  overshoot=  0.0%  tail swing=  0.0  last service= 24.0",
                ],
            ),
            (
                "send `[16,4]` to `[64,16]`",
                &["targets [64.0, 16.0], initial [16.0, 4.0]"],
            ),
            (
                "send `[2,8]` to `[8,32]` with the same measured error",
                &[
                    "blind spot: initial [2,8] yields the same e0=-1.3863e0, targets [64.0, 16.0], actual [8.00000,31.99999]",
                ],
            ),
            (
                "from `2` to `8` and watch the critical gain fall",
                &[
                    "delay 2, critical gain 0.61803399",
                    "delay 8, critical gain 0.18453672",
                ],
            ),
        ],
    ),
    check(
        "cargo run --locked --offline --release --example fork_views -- examples/support/routing.txt",
        &[
            (
                "finish in order `3,1,0,2`",
                &["completion order [3, 1, 0, 2]"],
            ),
            (
                "All 64 bytes and 18 repeat tags",
                &[
                    "64 source bytes",
                    "all bytes and 18 repeat tags agree with source order",
                ],
            ),
            (
                "`a!` and `!a` become indistinguishable",
                &["counts-only collision: a! and !a give identical worker streams and shares"],
            ),
        ],
    ),
    check(
        r#"packet() { cargo run -q --locked --offline --release --example clock_packet -- "$@"; }
meter() { cargo run -q --locked --offline --release --example grant_ticks -- "$@"; }

grant=2                              # try 0, 1, 2 or 3
word=$(packet --encode golden 2 "$grant")
printf 'on the wire: %s\n' "$word"
received=$(packet --decode golden 2 "$word")
meter "$received" 8@1:3 4@0:1 2@1:0
meter "$received" 8@3:1 4@0:1 2@1:0  # control: wrong history
packet 2 "$grant"                    # ticks to send the grant number
packet 4 12                          # ticks to send the source tick directly"#,
        &[
            ("carries **`ABA`**", &["on the wire: ABA"]),
            (
                "**`grant 2: tick 12, prefix 2 -> 3`**",
                &["grant 2: tick 12, prefix 2 -> 3"],
            ),
            ("reports **tick 3**", &["grant 2: tick 3, prefix 2 -> 3"]),
            (
                "**seven** golden wire ticks instead of four",
                &[
                    "golden: 7 ticks, 21 words, 5 unused; ABBB -> 12",
                    "golden: 4 ticks, 5 words, 1 unused; ABA -> 2",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example clock_packet -- 8 65",
        &[
            (
                "in **13, 23 and 14 ticks**",
                &[
                    "golden: 13 ticks, 377 words",
                    "plastic: 23 ticks, 265 words",
                    "golden-block: 14 ticks, 378 words",
                ],
            ),
            (
                "three distinct words decode to `65`",
                &["AAABAABABA -> 65", "AABABABBB -> 65", "ABABAAA -> 65"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example recouple -- 2 -1 3 5
cargo run --offline --release --example recouple -- 3 0 4 6",
        &[
            (
                "Adding one to every level raises the total from **96 to 160**",
                &[
                    "levels=[2, -1, 3, 5] total=96",
                    "levels=[3, 0, 4, 6] total=160",
                ],
            ),
            (
                "Both rotation paths still take `[35,-18,-21]` to `[14,-42,-7]`",
                &[
                    "total=96 left=[35, -18, -21] right=[14, -42, -7]",
                    "total=160 left=[35, -18, -21] right=[14, -42, -7]",
                ],
            ),
            (
                "50,625 signed cases",
                &["50625 signed four-cell cases: both paths, reverse, and all direct shapes agree"],
            ),
        ],
    ),
    check(
        "cargo run --offline --example anchored_zoom",
        &[
            (
                "world position `175.3` at **225.900** or **125.900** pixels",
                &["maps world 175.3 to 225.900 px", "gives 125.900 px"],
            ),
            (
                "rounded pixel `226` instead yields **175.333333**",
                &["Rendered pixel 226 maps back to world 175.333333"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example intersect_views",
        &[
            (
                "find **22** matches between every third rank and the newest 64",
                &["every third rank and newest 64: n=256, runs=86/1, count=22,"],
            ),
            (
                "**22 through 32**",
                &["uncertain eligibility: 22..=32 matches"],
            ),
        ],
    ),
    check(
        "cargo run --offline --example ladder_ranges",
        &[
            (
                "**1,306,919** excess pages versus **2,794,155** for doubling",
                &[
                    "Padovan: 1306919 excess pages over independent requests 1..=4096",
                    "binary: 2794155 excess pages over independent requests 1..=4096",
                ],
            ),
            (
                "Padovan proposes 314 additional pages and commits **none**",
                &[
                    "16 MiB at top / Padovan: proposed +314 pages; committed 0 blocks, 0 pages",
                    "16 MiB at top / binary: proposed +0 pages; committed 1 blocks, 4096 pages",
                ],
            ),
            (
                "cannot bridge two disjoint holes",
                &["8 MiB contiguous / root ends: proposed +0 pages; committed 0 blocks, 0 pages"],
            ),
        ],
    ),
    check(
        "demo evidence",
        &[(
            "from 0.78% to 7.11%",
            &[
                "independent results, true rate 0.10             0.0078",
                "  counted in full                               0.0711",
            ],
        )],
    ),
    check(
        "demo drift",
        &[(
            "At a share of 0.01, the angle coordinate gives a null alarm near 1% at 10,000 draws; a fixed log-odds distance alarms over 60% of the time",
            &[
                "10000 random draws per look",
                "0.01       0.0000   0.6166   0.0091",
            ],
        )],
    ),
    check(
        "demo learned_router",
        &[
            ("On 60,000 jobs", &["60000 units of work"]),
            (
                "fewer failures than even weights",
                &[
                    "learned, most owed               13406",
                    "even shares, most owed           33214",
                ],
            ),
            (
                "every deterministic assignment fails; randomized routing no longer shares that fate",
                &[
                    "learned, most owed               60000   60000..60000    1.000",
                    "learned, golden turn             60000   60000..60000    1.000",
                    "learned, random draw             11270",
                ],
            ),
        ],
    ),
    check(
        "demo summary_basis",
        &[(
            "On the moving edge the paid tree beats the best fixed tree but loses to the adjacent predictor",
            &[
                "64 samples, fixed ends [10, 16, 26, 32, 42, 48, 58, 64]",
                "moving edge: 252 frames; raw 3024 B, delta 1512 B, best fixed 2448 B, adaptive free 1512 B, adaptive paid 1764 B",
                "unrelated cell levels: 256 frames; raw 3072 B, delta 4852 B, best fixed 4622 B, adaptive free 4116 B, adaptive paid 4372 B",
            ],
        )],
    ),
    check(
        "demo mixed_moment",
        &[
            (
                "Retaining the mixed moment made 0 wrong decisions versus 5 for total energy, the cheapest summary; two marginals made 4",
                &[
                    "Verdict: retain a cross term: pass, 0 wrong versus 5 for the cheapest no-cross arm total only.",
                    "No-cross controls: total 5 wrong; marginals 4 wrong.",
                ],
            ),
            (
                "Complex, real Gram and fixed-projection packages tie at 48 bytes and 3 reads",
                &[
                    "Complex preference: fail. Complex T,S, real Gram A,B,C and fixed 0/45/90 use the same 48 bytes, 3 query reads and make identical exact decisions.",
                ],
            ),
        ],
    ),
    check(
        "demo joint_alert",
        &[
            (
                "An ordinary joint table exactly identified planted lagged XOR and reduced 4,096 intermittent-coupling decisions to 519 errors",
                &[
                    "ordinary joint cross-lag table | 4096 | 0 0 0 | 0",
                    "ordinary joint cross-lag table | 4096 | 265 254 0 | 519",
                ],
            ),
            (
                "The split and raw tables agreed on every prediction",
                &[
                    "Morph-specific verdict: DROP. Raw joint and exactly invertible labelled-split tables tied on all 8 families",
                ],
            ),
        ],
    ),
    check(
        "demo plastic_selector",
        &[
            (
                "Halton detected 160 of 1,308 held-out channel/lag episodes; the plastic pair detected 141",
                &[
                    "Verdict: plastic selector fails. Plastic 141/1308 correct versus 160/1308 for Halton 2/3;",
                ],
            ),
            (
                "left 2 moving-cut cells dark",
                &["moving-cut 6x5 | plastic pair | 2 | - | 142"],
            ),
        ],
    ),
    check(
        "demo plastic_selector --onsets",
        &[(
            "Two schedules reach the same maximum expected detections, but one misses every odd static target on even grids.",
            &[
                "(156.000)",
                "(156.000)",
                "| 119/119 | 1 3 5 7 9 11 13 15 17 19 21 23 25 27 29 31\n",
                "| 119/119 | 1 3 5 7 9 11 13 15 17 19 21 23 25 27 29\n",
                "Choose back one: every target reachable.",
            ],
        )],
    ),
    check(
        "demo plastic_selector --drifting",
        &[
            (
                "the plastic pair left up to 99 cells unread under integer drift versus 33 for Sobol",
                &[
                    "Best conventional comparator: Sobol (worst drift 62, static worst 6, static total 8).",
                    "summary,commensurate,plastic,7744,99,",
                    "summary,commensurate,Sobol,7744,33,",
                ],
            ),
            (
                "worst moving darkness of 59 was matched by a doubling ladder with the same first span",
                &[
                    "plastic-ladder: worst drift 59 vs comparator 62 and twin 64 (supergolden-ladder); static worst/total 26/256; keep=false; doubling worst drift 59; ratio credit=false.",
                    "doubling-ladder: worst drift 59 vs comparator 62; static worst/total 22/220; keep=false.",
                ],
            ),
            (
                "on the permuted twin 21 versus 18 for scrambled Sobol",
                &[
                    "summary,rattling,plastic,121,18,",
                    "summary,rattling,Sobol,121,25,",
                    "summary,permuted,plastic,121,21,",
                    "summary,permuted,Owen-Sobol,121,18,",
                ],
            ),
        ],
    ),
    check(
        "demo turn_gaps",
        &[
            (
                "stays below 2.6181 through 24,157,817 points",
                &["golden: ratios below 2.6181 through 24157817,"],
            ),
            (
                "the initial run ends at **five**",
                &["below phi^2 through 5;"],
            ),
        ],
    ),
    check(
        "demo retry_slots 64 24",
        &[(
            "Sixteen stable tickets retry at least two slots apart without knowing the count. Count-aware spacing gives four; independent jitter has an 87.1% collision chance",
            &["  16       2/1           2       4/1         0/3     0.87098847"],
        )],
    ),
    check(
        "demo retry_slots 3 5",
        &[(
            "can collide even before clients outnumber slots",
            &[
                "3 slots from one common start",
                "   3       0/2           0       1/1",
            ],
        )],
    ),
    check(
        "demo grant_words 32951280097",
        &[(
            "the first grant at which the golden fixed-point word differs from its ideal Fibonacci word",
            &[
                "first mismatch (zero-based) 32951280097: grid 0, Fibonacci 1",
                "at 32951280097: grid 0, Fibonacci 1",
            ],
        )],
    ),
    check(
        "demo station_primes 271441",
        &[
            ("Factor `271441` as $521^2$", &["square: 271441 = 521^2"]),
            (
                "A composite can pass a single station",
                &[
                    "n=271441, sieve prime=false",
                    "q=+1: 1 passing composites < 300000 (all): [271441]",
                ],
            ),
            (
                "zero joint false positives below a search bound",
                &["all five passing composites < 300000: []"],
            ),
        ],
    ),
    check(
        "demo dimension_dial 60",
        &[(
            "of 64 caps sampled independently",
            &[
                "one-sided alignment within 60 degrees",
                " dimension    disk mass     cap mass    any of 64",
            ],
        )],
    ),
    check(
        "demo shell_growth 30",
        &[(
            "905 of 5,951 chambers are in the newest layer (15.21%; limit 14.99%)",
            &["triangle (2,3,7)           905          5951   1.176281   0.152075   0.149863"],
        )],
    ),
    check(
        "demo shell_growth 1",
        &[(
            "the same tiling gives 75%",
            &["triangle (2,3,7)             3             4   1.176281   0.750000"],
        )],
    ),
    check(
        "demo clock_packet --repair golden 8 65",
        &[
            (
                "One label of the 13-tick word is lost",
                &["golden, 8 bits, 13 ticks: 65 is AAABAABABA"],
            ),
            (
                "they leave 4 or 8 complete words",
                &[
                    "timing alone leaves  4 words",
                    "timing alone leaves  8 words",
                ],
            ),
            (
                "A position sum with 12 values restores all 2,520 losses over the 256 payloads",
                &[
                    "position sum 8 of 12",
                    "every loss of 256 payload words: 2520 losses",
                    "the sum restores 2520",
                ],
            ),
            (
                "The tag costs 6 more ticks; a book that repairs itself needs 17",
                &[
                    "tag sent in its own frame: 12 values, 6 ticks more",
                    "no tag, a book that repairs itself: 17 ticks with timing",
                ],
            ),
            (
                "Two lost A's read as one lost B and can restore a wrong word",
                &[
                    "two A labels lost: saw ABAABABA; one-loss repair returned ABABABABA instead of AAABAABABA",
                ],
            ),
        ],
    ),
    check(
        "demo salem_exchange 16",
        &[
            (
                "128 steps forward and back restore each whole-number basis state exactly",
                &[
                    "128 forward/back ticks restore all 3 integer basis states",
                    "128 forward/back ticks restore all 10 integer basis states",
                ],
            ),
            (
                "the plastic trace is about 1.62e-8 from a pure power",
                &["  128  4283494371512410  -1.619071e-8   1.619071e-8"],
            ),
            (
                "the Lehmer trace is still 3.14 away",
                &["  128        1060254001   +3.137997e0"],
            ),
            (
                "takes 38 contacts to reach all 16; a plain cyclic order takes 16",
                &[
                    "phase-addressed swap: 10/16 ports in first 16 swaps; first full cover Some(38)",
                    "cyclic swap: 16/16 ports in first 16 swaps; first full cover Some(16)",
                ],
            ),
        ],
    ),
    check(
        "demo salem_exchange 256",
        &[(
            "3,441 against 256",
            &[
                "phase-addressed swap: 79/256 ports in first 256 swaps; first full cover Some(3441)",
                "cyclic swap: 256/256 ports in first 256 swaps; first full cover Some(256)",
            ],
        )],
    ),
    check(
        "demo refine",
        &[
            (
                "At seven leaves the boundary rule cannot make both optimal choices",
                &[
                    "hidden northwest, 7 leaves: squared pixel error (uniform, boundary, interior, optimum) = [4096624, 4096624, 4096624, 4096624]",
                    "hidden southeast, 7 leaves: squared pixel error (uniform, boundary, interior, optimum) = [8046864, 8046864, 4096624, 4096624]",
                ],
            ),
            (
                "**130 leaves, 127 in its own quadrant**",
                &["priced: 130 leaves at depths 1-6, by quadrant [127, 1, 1, 1];"],
            ),
            (
                "A grid of the right depth beats the priced cut by its one shape flag",
                &[
                    "grid depth 0: 1 leaf, the whole raster; 8 bits, distortion 0, bill 8192",
                    "priced: 1 leaf, the whole raster; 9 bits, distortion 0, bill 9216",
                ],
            ),
        ],
    ),
];
