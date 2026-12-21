use super::{Check, check};

pub(super) const CHECKS: &[Check] = &[
    check(
        "cargo run --locked --offline --features experimental --example session -- --clock-repair /dev/stdin <<'CLOCK'\n\
         7 1 Q 0 1 1 4 6 ok@6 A\n\
         7 1 Q 0 1 1 4 6 ok@7 A\n\
         CLOCK\n\
         cargo run --locked --offline --example scale_tote -- --belt - <<'BELT'\n\
         gain 1 4\n\
         7 1 1 2 -3 0 0 31 1 right 8 -2 5 3 single restart\n\
         7 2 1 2 -3 0 0 31 1 right 8 -2 5 4 single restart\n\
         7 3 1 2 -3 0 0 31 1 right 8 -2 5 5 single restart\n\
         BELT\n\
         cargo run --locked --offline --features experimental --example paid_read -- --guarded-dispatch",
        &[
            (
                "reads=[(P, 2)]",
                &["reads=[(P, 2)] hold=None; receipts=[(6, Accepted)]"],
            ),
            (
                "hold=Some(A)",
                &["reads=[] hold=Some(A); receipts=[(7, Late)]"],
            ),
            (
                "13 wire bytes versus 4 upfront",
                &[
                    "repair: wire=13",
                    "repair: wire=13",
                    "upfront: wire=4",
                    "upfront: wire=4",
                ],
            ),
            (
                "Bounds: Release(4) load=Safe issue=5",
                &["Bounds: Release(4) load=Safe issue=5"],
            ),
            (
                "Bounds: Hold",
                &["Bounds: Hold load=Unknown issue=5 receipts=[Some((6, Late))"],
            ),
            (
                "Packed: Release(4) load=Safe issue=5",
                &["Packed: Release(4) load=Safe issue=5"],
            ),
            (
                "Packed: Hold",
                &["Packed: Hold load=Unknown issue=5 receipts=[Some((6, Late))"],
            ),
            (
                "Never (prefix cap)",
                &["hidden B/A/B, Guarded:\n  phase 0: Never (prefix cap)"],
            ),
            ("Side (buy)", &["(cap=27):\n  phase 0: Side (buy)"]),
            (
                "guarded=526, cheapest fixed=-288",
                &["aggregate excess at cap 3: hold=0, guarded=526, cheapest fixed=-288"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example day_ahead",
        &[
            (
                "today's best of 280 settings",
                &[
                    "That is 280\nsettings.",
                    "Each case is measured against the\nleast cost any setting reaches on that day, which is known only after it.",
                ],
            ),
            (
                "generated four-class week",
                &["Generated minute counts: four classes, seven days."],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example restraint",
        &[
            (
                "11 streams under 315 settings",
                &[
                    "read as 11 streams each served by a\n",
                    "That is 315 settings.",
                ],
            ),
            (
                "With no warm-up, following alone starts **41,553** workers in the week",
                &[
                    "\n      0        0  no spare         1  spare 0           150331    +0.0%    41553    41542       90\n",
                ],
            ),
            (
                "the least-cost spare band at a price of 16 worker-minutes a worker moved starts **970**",
                &[
                    "\n     16        0  spare            2  spare 20          281243    +0.0%      970      947       27     1          20\n",
                ],
            ),
            (
                "at price 16, never changing lands **6.9%** above the summed least cost, against **3.9%** for a zero margin",
                &[
                    "\n     16      0%      113    264   111   212   241   260        4      9    +3.9%        +1.0%      2    +38.6%  every 16th, warm-up 3, day 2\n",
                    "\n     16      5%       39    264   108   207   241   257        7      6    +4.3%        +1.0%      1    +38.6%  every 16th, warm-up 3, day 2\n",
                    "\n     16     10%       21    264   102   189   227   256        8      1    +5.1%        +3.0%      1    +38.6%  every 16th, warm-up 3, day 2\n",
                    "\n     16     25%        6    264   106   193   231   256        8      0    +5.6%        +3.9%      0    +38.6%  every 16th, warm-up 3, day 2\n",
                    "\n     16   never        0    264   108   186   224   256        8      0    +6.9%                        +50.9%  whole, warm-up 10, day 5\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --changes",
        &[
            (
                "11,520 changes sum to **0.189%** of the day after at a price of 16",
                &[
                    "\nAll 11520 changes: -702211 worker-minutes paid, 676278 job-minutes waited and 79352 workers\n",
                    "\nprice 16: all hours 1243699 (0.189%); dearest hour 23 (90605, 1 hour at that sum), cheapest hour 9 (16032, 1 hour at that sum)\n",
                ],
            ),
            (
                "3,717 of them are a saving and one costs 10.94%",
                &[
                    "\n  a cost in 7649 changes, nothing in 154, a saving in 3717\n",
                    "\n  dearest single change 5436 (10.94% of the day after): from 7 to 24 spare, hour 3 of day 6, warm-up 10\n",
                ],
            ),
            (
                "Four hours of history beat four-hour polling in all 16 cases",
                &[
                    "\nmemory sum 1 1 6262884 1878240 1 0\n",
                    "\nmemory sum 1 5 5491575 1106931 1 0\n",
                    "\nmemory sum 1 15 4878252 493608 2 0\n",
                    "\nmemory sum 1 60 4497108 112464 6 0\n",
                    "\nmemory sum 1 240 4380078 -4566 16 11\n",
                    "\nmemory sum 1 1440 4388874 4230 14 5\n",
                ],
            ),
            (
                "the chosen lookback with the best fixed station and the last minute alone",
                &[
                    "\nchosen against best station: less in 9, the same in 0, more in 7; summed 3806943 against 3812063, -5120 (-0.13%)\n",
                    "\nchosen against lookback 1: less in 16, the same in 0, more in 0; summed 3806943 against 5449610, -1642667 (-30.14%)\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --unattended",
        &[
            (
                "The caller sets no policy numbers; the host facts are not inferred",
                &[
                    "\nPolicy numbers the caller sets: 0. Host facts are not inferred from counts.\n",
                ],
            ),
            (
                "summed bills against three controls",
                &[
                    "\n     summed |  3806943 |    4186586        3812063             5449610 |\n",
                    "\nthrottle against start held: less in 14, the same in 0, more in 2 of 16; summed -379643 (-9.07%)\n",
                    "\nthrottle against best station: less in 9, the same in 0, more in 7 of 16; summed -5120 (-0.13%)\n",
                    "\nthrottle against shortest lookback: less in 16, the same in 0, more in 0 of 16; summed -1642667 (-30.14%)\n",
                ],
            ),
            (
                "loss at long warm-up and high move price",
                &[
                    "\n   10    16 |   296274 |     418822   24    293502              673910 |    +2772  +0.94%\n",
                    "\nWorst for the throttle: ready in 10, price 16: +2772 (+0.94%) against the least alternative.\n",
                ],
            ),
            (
                "Shadow maintenance and shared updates",
                &[
                    "\n110880 shadow pool-minutes over the input per combination, excluded from the bills.\n",
                    "\n    0 | 181443 | 191532 191529 191522 191522\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --locked --offline --release --example flux -- --reserves",
        &[(
            "lookback pays less than daily",
            &[
                "\nHelios | five | lookback | 1085281 | 10000 | 208 | 392 | 1098431 | 1773904\n",
                "\nHelios | 0-24 | daily | 585138 | 27306 | 4685 | 4965 | 638006 | 3456000\n",
                "\nHelios | 0-24 | lookback | 382066 | 28994 | 5351 | 5631 | 439006 | 4999184\n",
            ],
        )],
    ),
    check(
        concat!(
            "(\n",
            "  dir=$(mktemp -d) || exit\n",
            "  trap 'rm -rf \"$dir\"' EXIT\n",
            "  awk 'BEGIN { for (m = 0; m < 4320; m++) print (m < 2880 ? 20 : 60) }' > \"$dir/counts.txt\" &&\n",
            "    cargo run --locked --offline --release --example flux -- --unattended \"$dir/counts.txt\"\n",
            ")",
        ),
        &[
            (
                "Your own counts must mean jobs per minute",
                &[
                    "/counts.txt, 144000 jobs in 4320 minutes, one pool.\n",
                    "\nPolicy numbers the caller sets: 0. Host facts are not inferred from counts.\n",
                ],
            ),
            (
                "**2.70%** under the best fixed station per combination, the same as the last-minute rule in 15 of 16",
                &[
                    "\nthrottle against best station: less in 12, the same in 0, more in 4 of 16; summed -71114 (-2.70%)\n",
                    "\nthrottle against shortest lookback: less in 1, the same in 15, more in 0 of 16; summed -233 (-0.01%)\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example notice",
        &[
            (
                "With no separate threshold to tune, the loop sends when its balance reaches the notice price",
                &[
                    "\nsurprise loop    send when the reflected balance reaches the price; reset on send\n",
                ],
            ),
            (
                "it bills **242192** bits at a price of 1 against 300662 never sending and 250909 always, with 1006 notices for 10060 revisions",
                &[
                    "\nThe host revised its split before 10060 minutes and changed the window it trusts 71 times.\n",
                    "\nnever                      |    300662    300662    300662    300662 |     0     0     0     0\n",
                    "\nalways                     |    250909    402094   2821054  41524414 | 10079 10079 10079 10079\n",
                    "\nsurprise loop              |    242192    245772    254277    265547 |  1006   173    26     3\n",
                ],
            ),
            (
                "Can several thresholds beat sending once when notices are expensive?",
                &[
                    "\nonce, after the first day  |    255291    255306    255546    259386 |     1     1     1     1\n",
                ],
            ),
            (
                "This is a proxy in bits, not a measurement of any agent's surprise",
                &[
                    "\nThis signal is a proxy: bits under a held split of recorded job classes. It\n",
                    "\nis not a measurement of any agent's surprise.\n",
                ],
            ),
            (
                "The replay checks the fixed rival and the extra bookkeeping as well as the threshold bill.",
                &[
                    "\n4096 | 265289 265547 259386 273145(2048) | less | 13 5 112148/10080 | +2.28%\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example blind -- --recommend",
        &[
            (
                "doubling used more bits than the best fixed rate chosen afterwards",
                &[
                    "\ndoubling | 88997 | 240010.16 | 14 | 13\n",
                    "\nBest fixed afterwards by bits: span 16, 88929 mistakes, 239965.95 bits.\n",
                    "\nfalling | 90189 | 241029.87 | 1 | 0\n",
                ],
            ),
            (
                "daily worst misses in bits and wrong picks",
                &[
                    "\nWorst across days and ladders: +104.43 bits (tripling day 6); +297 mistakes (tripling day 6).\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example blind -- --fickle",
        &[
            (
                "holding cost less than following the reversals",
                &[
                    "\n  plastic  1915358 | -302558 | +18.91 / +18.91\n",
                    "\n  hold     1612800 | +0 | +0.00 / +0.00\n",
                ],
            ),
            (
                "**41:31 makes every move plastic makes**",
                &["\nplastic and 41:31 have identical move bounds at every size 16..40\n"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example blind",
        &[
            (
                "which default wins each pick",
                &["\nGolden is the safest listed default in 2 of 8 picks and plastic in 0.\n"],
            ),
            (
                "smallest worst miss across picks",
                &[
                    "\nSmallest worst miss anywhere: golden at 323.37%; golden 323.37%, plastic 440.09%.\n",
                    "\nworst anywhere, picks 1 to 8                  | golden             | 19900.00   440.09 33233.30   323.37 49900.00   332.42 33233.30 |   364.35 25793.34\n",
                ],
            ),
            (
                "Excluding circle placement",
                &[
                    "\nSmallest worst miss without the placing pick: doubling at 299.76%; golden 323.37%, plastic 440.09%.\n",
                ],
            ),
            (
                "an even split protects against a bad ranking",
                &[
                    "\nsafest of the listed defaults: even (worst miss 26.92%); golden 68.53%, plastic 48.21%\n",
                ],
            ),
            (
                "limiting a pool to one worker per step",
                &[
                    "\nsafest of the listed defaults: one at a time (worst miss 49.86%); golden 205.99%, plastic 116.99%\n",
                ],
            ),
            (
                "Keeping every memory length",
                &[
                    "\nsafest of the listed defaults: every length (worst miss 0.41%); golden 1.54%, plastic 0.44%\n",
                    "\nwork, lengths kept and scored every minute: 5:4 29, plastic 25, 3:2 17, golden 15, doubling 11, silver 9, tripling 7, last minute 1, every length 1440\n",
                ],
            ),
            (
                "Starting allowance and review spacing",
                &[
                    "\nsafest of the listed defaults: 20 (worst miss 0.21%); 15 1.57%, 20 0.21%\n",
                    "\nsafest of the listed defaults: 5 (worst miss 0.52%); 15 0.97%, 60 1.07%\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --unattended-facts",
        &[(
            "Against a bill of **268782**, halving the assumed work per job adds **170167**; doubling it changes the bill by zero",
            &[
                "unit rent and wait. Bill 268782.\n",
                "\nwork per reported job: 438949 (+170167) | 268782 (+0)\n",
            ],
        )],
    ),
    check(
        "cargo run --offline --release --example flux -- --surprise",
        &[(
            "Steering on arriving jobs billed **4,113,026** worker-minutes against **4,186,586** for holding. Steering on the bill itself cost **5,162,092** using raw surprise or **4,234,230** after subtracting expected bits. Comparing alternatives cost **3,806,943**",
            &[
                "\nsummed past-cost/raw bill/centered bill/centered arrivals/hold/hindsight [3806943, 5162092, 4234230, 4113026, 4186586, 3812063]\n",
            ],
        )],
    ),
    check(
        "cargo run --offline --release --example flux -- --exchange",
        &[
            (
                "**13,428,402** worker-minutes against **12,763,267**",
                &[
                    "common rate 0.00390625, total 13428402; case-specific swept rates 12763267; day-one calibration 13573144.",
                ],
            ),
            (
                "**7/4 to 256/175**",
                &[
                    "fixed 7/4, random expectation 256/175 (matching lower bound for any online rule); worst individual draw 4/1.",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example response",
        &[(
            "**one midpoint reading per minute saves 36,050** when recorded jobs are split evenly, but **costs 34,287 more**",
            &[
                "\nrecorded balanced, first-half reading at 5 levels: saving +36050, extra reads 10080, terms 10080, candidates 0\n",
                "\nrecorded late, first-half reading at 5 levels: saving -34287, extra reads 10080, terms 10080, candidates 0\n",
            ],
        )],
    ),
    check(
        "cargo run --offline --release --example flux -- --look-when",
        &[(
            "**1,773,728 shadow pool-ticks** against **1,773,904** for always comparing",
            &[
                "\nsum trigger: service 3809345; shadow ticks 1773728; priced 3827082.28\n",
                "\nsum always: service 3806943; shadow ticks 1773904; priced 3824682.04\n",
            ],
        )],
    ),
    check(
        "cargo run --offline --release --example flux -- --tick-time",
        &[
            ("**zero allocations after startup**", &["alloc/realloc 0\n"]),
            (
                "**3,806,943 to 3,914,907**",
                &[
                    "\n0 | 3806943 / 4186586 | +0.94\n",
                    "\n1 | 3914907 / 4350746 | +1.38\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live",
        &[
            (
                "**39,045 against 38,980**",
                &[
                    "\n  unattended rule | 39045 | 30599 945 7501 | 315 308 | 63\n",
                    "\n  band of 20 spare | 38980 | 32565 642 5773 | 214 207 | 59\n",
                ],
            ),
            (
                "**+10.87%**",
                &[
                    "\nWorst gap of the rule to the best band known afterwards, over every case: +10.87% (late readings).\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live-facts",
        &[
            (
                "**42,322 against 45,084**",
                &[
                    "\n  measured starts | 42322 | 32276 1967 8079 | 261 254 | 6.55 | +0.00% | +0.00%\n",
                    "\n  as landed | 45084 | 30345 3155 11584 | 367 360 | 6.76 | +6.53% | +6.53%\n",
                ],
            ),
            (
                "**+5.52%**",
                &["\n  aged shadows | 47447 | 37302 720 9425 | 240 231 | 3.00 | +5.52% | +5.52%\n"],
            ),
            (
                "**8 of 11 cases**",
                &[
                    "\nWorst gap to the best of the ten bands known afterwards, over the 11 cases:\n",
                    "\n  arrivals due | 3 0 8\n",
                ],
            ),
            (
                "**13.69% above**",
                &[
                    "\n  as landed | +13.69% | Still: 16 jobs every tick, the billed day opening with 16 workers\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live-restart",
        &[
            (
                "**23,040 instead of 26,195**",
                &[
                    "\n  reset at external opening | 23040 | 26195 | 23040 | 31669\n    held 16 throughout billed day and drain: true; gap to 23040: +0.00%\n",
                ],
            ),
            (
                "**10,399,669 rather than 31,669 shadow pool-ticks**",
                &[
                    "\n  restart each ranking | 23040 | 26195 | 23040 | 10399669\n",
                    "\n  reset at external opening | 23040 | 26195 | 23040 | 31669\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --shadow-delay",
        &[
            (
                "**cost more on four of six days at one tick**",
                &["\ndelay | aged cheaper same dearer\n0 | 0 6 0\n1 | 2 0 4\n"],
            ),
            (
                "**33.95% without aging and 24.28% with it**",
                &[
                    "\nWorst landed: +33.95% on scored day 7, delay 16.\nWorst aged: +24.28% on scored day 7, delay 15.\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live-kept",
        &[
            (
                "**0.82% more**",
                &[
                    "\n  all four | 385807 | +0.82% | +5.52% in Late: the recorded days, every reading 16 ticks old | 8 2 1\n",
                    "\n  as landed | 401678 | +4.97% | +13.69% in Still: 16 jobs every tick, the billed day opening with 16 workers | 0 11 0\n",
                ],
            ),
            (
                "**3.09% against 12.08%**",
                &[
                    "\nThe best fixed band of each case, known afterwards, 54 cases added: 2217205\n",
                    "\n  all four | 2285775 | +3.09% | +37.02% in one start begun a tick, scored day 2, readings 16 old | 41 2 11\n",
                    "\n  as landed | 2485154 | +12.08% | +69.92% in one start begun a tick, scored day 7, readings 16 old | 0 54 0\n",
                ],
            ),
            (
                "**62,009 against 46,593**",
                &[
                    "\n  all four | 62009 | 34767 7236 20006 | 122 | 12.55\n",
                    "\n  all but both ways of sizing | 46593 | 35045 2309 9239 | 0 | 10.97\n",
                ],
            ),
            (
                "**20,122**",
                &[
                    "\n  all but both ways of sizing | 2089817 | +2.37% | +18.84% in one start begun a tick, scored day 6, readings 16 old | 38 6 4\n",
                    "\n  both ways of sizing | -20122\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --shadow-starts",
        &[
            (
                "**62,009 to 48,888**",
                &[
                    "\nqueued starts, scored day 2, age 16; best fixed 45256\n  wide/mean | 62009 | +37.02%\n",
                    "\n  wide/known | 48888 | +8.03%\n    ready 35532, not ready 3004, waiting 10352; arrivals-due band 0 billed ticks\n",
                ],
            ),
            (
                "**64,453**",
                &[
                    "\n  wide/inferred | 64453 | +42.42%\n    inferred 1 starts/tick, 3 ticks to build; detected at tick 36; true rate: 1 starts/tick\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --correct-backlog",
        &[
            (
                "**helped in 16 of 20 cases at one tick of delay**",
                &[
                    "Age 1 (20 cases): three 768000 | corrected 759003 | best alternative 754395 | corrected cheaper/tied/dearer 16/0/4",
                ],
            ),
            (
                "**raised starts from 240 to 7,215**",
                &[
                    "three: 47447 = 37302 ready + 720 warming + 9425 waiting; 240 starts, 231 stops",
                    "corrected: 50790 = 33394 ready + 7657 warming + 9739 waiting; 7215 starts, 7192 stops",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --three-kept",
        &[
            (
                "**cheaper in 64 of 83 cases, tied in 13 and dearer in six**",
                &["\n  three | 3356296 | +2.89% | +23.42% in instant 0, day 7, age 16 | 64 13 6\n"],
            ),
            (
                "**largest cost 295**",
                &[
                    "\n  Three dearer: Late: the recorded days, every reading 1 ticks old | 39991 vs 39696 (+295)\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live-week",
        &[
            (
                "**1.63% more**",
                &["\n  three | 2973867 | +1.63% | +9.73% in instant 0, age 0 | 10 2 0\n"],
            ),
            (
                "**12.26% more**",
                &["\n  landed | 3285112 | +12.26% | +50.83% in instant 0, age 16 | 0 12 0\n"],
            ),
            (
                "**none of the twelve runs**",
                &["\n  three | 2973867 | +1.63% | +9.73% in instant 0, age 0 | 10 2 0\n"],
            ),
            (
                "**7,300**",
                &["\n  without reset when moved from outside | -7300 | 4 0 8\n"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --shadow-resize",
        &[
            (
                "**tied on all nine cold openings**",
                &["size request minus full: +0; cheaper/tied/dearer [0, 9, 0]"],
            ),
            (
                "**876 less**",
                &[
                    "Week opened at 0 every billed day.",
                    "size request minus full: -876; cheaper/tied/dearer [5, 0, 7]",
                ],
            ),
            (
                "**4,349 more**",
                &[
                    "Week opened at 64 every billed day.",
                    "size request minus full: +4349; cheaper/tied/dearer [3, 1, 8]",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live-sizes",
        &[
            (
                "**within 2.14%**",
                &[
                    "\n  One job in 4 of the total | 3.73 | +0.68% +0.74% +0.74% |",
                    "\n  Scheduling class 2 alone | 3.95 | +1.06% +0.37% +0.37% |",
                    "\n  Scheduling class 1 alone | 5.05 | +3.77% +2.14% +2.14% |",
                    "\n  Scheduling class 0 alone | 5.80 | +2.08% +1.59% +1.59% |",
                    "\n  The total | 14.91 | +12.26% +1.63% +1.63% |",
                ],
            ),
            (
                "**388.91% more**",
                &["\n  Scheduling class 3 alone | 0.12 | +388.91% +388.91% +388.91% |"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --generated-streams",
        &[
            (
                "240-tick span had the lower combined bill",
                &["even, step up, instant 0, age 1 | 46031441 | +10.59%"],
            ),
            (
                "day of history protected the worst single run",
                &[
                    "RMS last 1440 | +45.12% even, step up | +84.76% rare bursts, step down",
                    "RMS last 240 | +36.30% even, step up | +96.58% even, step up",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --steady-spans",
        &[
            (
                "lowest total bill",
                &["\n  proportions, last 240 | 25699024 | +6.75% | Scheduling class 1 alone"],
            ),
            (
                "larger worst stream gap",
                &[
                    "\n  plastic, all history | 25771466 | +3.79% | Every job of the total counted 4 times",
                    "\n  plastic, last 240 | 25770764 | +9.15% | Scheduling class 3 alone",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live-measured",
        &[
            (
                "built-in counts transferred poorly",
                &["\n  the built-in counts | +600.11% Scheduling class 3 alone | +1.93% | 0 10 0"],
            ),
            (
                "proportions of mean arrivals paid least overall",
                &[
                    "Lowest total over all runs: today's proportions of the mean paid 25549146, 25199605 less than the built-in counts.",
                ],
            ),
            (
                "smallest worst stream gap",
                &[
                    "Smallest worst stream gap: plastic powers of the root mean square at 3.79%, total 25771466, 222320 above the least total.",
                ],
            ),
            (
                "missed on the thinned stream",
                &[
                    "\n  today's proportions of the mean | +49.42% One job in 64 of the total | +0.19% | 9 0 1",
                    "\n  plastic powers of the mean | +49.42% One job in 64 of the total | +0.69% | 8 0 2",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live-shifts",
        &[
            (
                "built-in spare counts",
                &[
                    "\n  the built-in counts | +181.53% A step down | +432.38% A step down, queued 3, age 4 | 56371436 | +100.78%",
                ],
            ),
            (
                "all past arrivals",
                &[
                    "\n  the root mean square of everything shown | +38.17% A step down | +84.58% One busy day, queued 3, age 4 | 35775717 | +27.42%",
                ],
            ),
            (
                "the last day",
                &[
                    "\n  the root mean square of the last 1440 ticks | +24.93% One busy day | +60.17% One busy day, queued 3, age 16 | 31493799 | +12.17%",
                ],
            ),
            (
                "the last 240 ticks",
                &[
                    "\n  the root mean square of the last 240 ticks | +12.59% One busy day | +26.16% One busy day, queued 3, age 16 | 29624183 | +5.51%",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live-forget",
        &[
            (
                "cost less in total than ranking on yesterday’s bills",
                &[
                    "\n  the built-in counts, picking on the bills of the last day | 104918436 (+772116, +0.74%) | 1 3 11 | -0.32% A ramp down | +1.12% Every job of the total counted 4 times",
                    "\n  the root mean square of the last day, picking on the bills of the last day | 54415560 (+50571, +0.09%) | 7 0 8 | -0.65% One job in 16 of the total | +1.81% A ramp up",
                ],
            ),
            (
                "or since the last change of lookback",
                &[
                    "\n  the built-in counts, picking on the bills since its pick changed | 104713619 (+567299, +0.54%) | 4 3 8 | -0.43% A ramp down | +1.21% Every job of the total counted 4 times",
                    "\n  the root mean square of the last day, picking on the bills since its pick changed | 54417951 (+52962, +0.10%) | 7 0 8 | -0.87% A ramp down | +1.78% A ramp up",
                ],
            ),
            (
                "most daily bills tied",
                &[
                    "1440 1440 240 60 240 60 | 48 ties, 53365 extra, 3893 saved (+49472 net)",
                    "1440 1440 1440 240 1 60 | 42 ties, 79233 extra, 51903 saved (+27330 net)",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live-squared",
        &[
            ("**15.82%**", &["top last 1440 | +15.82% One busy day"]),
            ("**33.06%**", &["top all/daily | +33.06% One busy day"]),
            (
                "**12.59%**",
                &[
                    "Predeclared keep test: DROP. All/daily +33.06%, last day +15.82%, best candidate RMS 240 +12.59% (strictly smaller required).",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --allowance",
        &[
            (
                "**1.33%**",
                &["\n  6 | flat, everything until refused | +1.33% | 3808500 | 96 | 480 | 0"],
            ),
            (
                "**79.82%**",
                &["\n  6 | depth two, one more alternative | +79.82% | 4905825 | 96 | 96 | 0"],
            ),
            (
                "**9.09%**",
                &[
                    "\n  18 | flat, everything until refused | +9.09% | 50 | 72 | 16 | 0",
                    "\n  18 | depth two, one more alternative | +9.09% | 50 | 48 | 1 | 0",
                    "\nVerdict: DROP. No public abstraction: at every cap, for both callers, a flat or fixed-cadence schedule had a worst gap no larger than the better recursive arm.",
                ],
            ),
            (
                "**27.27%**",
                &["\n  18 | depth three, chooses how to pick it | +27.27% | 52 | 52 | 10 | 0"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live-stations",
        &[
            (
                "changing streams",
                &[
                    "\n  streams that change size | 29624183, +12.59% | 29679458, +13.11% | +0.19% | +0.52 points | yes | 2 0 4 | +0.52 points One busy day",
                ],
            ),
            (
                "generated streams",
                &[
                    "\n  generated streams | 46031441, +36.30% | 46100775, +36.06% | +0.15% | -0.24 points | yes | 5 1 6 | +1.86 points even, step down",
                ],
            ),
            (
                "steady streams",
                &[
                    "\n  steady streams | 25699024, +6.75% | 25722154, +6.76% | +0.09% | +0.01 points | yes | 4 1 5 | -0.37 points The total",
                ],
            ),
            (
                "worst stream gap",
                &[
                    "| +0.52 points | yes | 2 0 4 |",
                    "| -0.24 points | yes | 5 1 6 |",
                    "| +0.01 points | yes | 4 1 5 |",
                    "\nThe exact stations are within the test on 3 of 3 sets: by this test, taking the multiples from the kernel is free.",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example local_probe",
        &[
            (
                "**8 signed cases** against **6 distinct fixed-pair transcripts**",
                &[
                    "\nbest of 15 fixed aligned pairs (6, 4); conditional (8, 8); flat twin (8, 8); fixed [0,2),[1,3) (8, 8)",
                ],
            ),
            (
                "**121 of 388** signed changes in 672 reads",
                &["\nALL            Local  121  267    0 1120  3  672  3840"],
            ),
            (
                "**202** in 928 reads",
                &[
                    "\nALL            Leaves  202  186    0  608  3  928  3840",
                    "\naligned conditional schedule vs strongest non-twin Leaves: 121 vs 202 timely signed hits; 0 vs 0 false claims; keep=false.",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live-prices",
        &[
            (
                "**14 of 15** pairs and at least 1% less in **12**",
                &[
                    "\nOf 15 pairs away from even prices, 14 had lower bills. The test: 12 saved at least 1%; 0 cost more than 1% extra. By this test, the caller's prices are worth an input.",
                ],
            ),
            (
                "**32.79%**, **34.97%** and **37.43%**",
                &[
                    "| -32.79% | 7 15 50",
                    "| -34.97% | 44 78 22",
                    "| -37.43% | 30 59 31",
                ],
            ),
            (
                "**19.29%**, **28.63%** and **39.83%**",
                &[
                    "\n  streams that change size | holding cheap | 120786660, +77.49%, +149.75% | 81180683, +19.29%, +86.00% |",
                    "\n  generated streams | holding cheap | 238962678, +97.79%, +395.00% | 155403986, +28.63%, +344.03% |",
                    "\n  steady streams | holding cheap | 99223586, +123.47%, +206.89% | 62084927, +39.83%, +74.07% |",
                ],
            ),
        ],
    ),
    check(
        "cargo run --locked --offline --release --example flux -- --live-clearing",
        &[(
            "**24.20%, 4.77% and 20.29%**",
            &[
                "Age + start vs fixed 2: +24.20%;",
                "Age + start vs fixed 2: +4.77%;",
                "Age + start vs fixed 2: +20.29%;",
            ],
        )],
    ),
    check(
        "cargo run --locked --release --example flux -- --grow-shrink",
        &[
            (
                "**22.0, 85.4, then 26.3 workers**",
                &[
                    "Day 3: 15.7 arrivals/minute; 22.0 measured workers",
                    "Day 4: 61.0 arrivals/minute; 85.4 measured workers",
                    "Day 5: 16.0 arrivals/minute; 26.3 measured workers",
                ],
            ),
            (
                "**3.24% above**",
                &["3242 starts, 3241 stops; +3.24% against cheapest"],
            ),
            (
                "**16.58% above**",
                &["8171 starts, 8169 stops; +16.58% against cheapest"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --live-hold",
        &[
            (
                "**34,148 more**",
                &[
                    "\n  busiest hour | 3390444 | +5.48% | +31.94% in queued 3, day 6, age 16 | +34148; 25, 27, 31\n",
                ],
            ),
            (
                "**36,330 more**",
                &[
                    "\n  ranked | 3392626 | +5.55% | +31.14% in recorded, day 2 opened at 0, age 16 | +36330; 25, 19, 39\n",
                ],
            ),
            (
                "**14,893 more**",
                &[
                    "\n  by the day | 3371189 | +4.88% | +30.59% in instant 0, day 6, age 16 | +14893; 3, 78, 2\n",
                ],
            ),
            (
                "**1.63%**",
                &[
                    "\n  three | 2973867 | +1.63% | +9.73% in instant 0, the week, age 0 | +0; 0, 12, 0\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --start-limits",
        &[
            (
                "**44,745 with the measured limit against 45,079 without it**",
                &[
                    "queued, one start/tick pass 3: least fixed (including unlimited) 44672 at 5/4; measured 44745 (+73 vs best, -334 vs unlimited); hold 42544",
                ],
            ),
            (
                "**doubling won by 21**",
                &[
                    "3 ticks pass 3: least fixed (including unlimited) 39019 at double; measured 39040 (+21 vs best, +0 vs unlimited); hold 42544",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example flux -- --start-drift",
        &[(
            "**40,694 against 40,828**",
            &[
                "\n  all starts | 40694 | 40388 | +0.76% | +0\n",
                "\n  last start | 40828 | 40388 | +1.09% | +134 dearer\n",
            ],
        )],
    ),
    check(
        "cargo run --offline --release --example flux -- --sessions",
        &[
            (
                "**both fixed and uneven sessions**",
                &[
                    "fixed four: rule 243308, best fixed band 235031, best sized once 218628; gap to band +3.52%",
                    "uneven four: rule 243281, best fixed band 231484, best sized once 217698; gap to band +5.10%",
                ],
            ),
            (
                "**+5.10%**",
                &["Worst gap to the best fixed band known afterwards: +5.10% (uneven four)."],
            ),
            (
                "**10.75% more**",
                &[
                    "fixed four: measured governor 242131 against the pool sized for day one's busiest hour 218628 (+10.75%)",
                ],
            ),
            ("**32,420**", &["one tick: oracle 32420, exact"]),
            (
                "**at least 175,539**",
                &["fixed four: oracle at least 175539; a schedule pays 180077"],
            ),
        ],
    ),
];
