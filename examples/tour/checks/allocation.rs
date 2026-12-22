use super::{Check, check};

pub(super) const CHECKS: &[Check] = &[
    check(
        "demo cost_cut",
        &[(
            "Compare worst and mean search costs",
            &[
                "worst: best share half",
                "mean: best",
                "the wrong rule for the costs",
            ],
        )],
    ),
    Check {
        command: "demo cost_cut find FILE NEEDLE 1 3",
        with: &[("FILE", "examples/support/routing.txt"), ("NEEDLE", "d?")],
        figures: &[(
            "`demo cost_cut find FILE NEEDLE 1 3`",
            &["8 lines, first line containing \"d?\"; costs 1:3"],
        )],
    },
    check(
        "demo cost_cut table 3 4 40",
        &[(
            "When does rounding lose?",
            &[
                "costs 3:4; worst-case cost by size: best, share cut, halving",
                "\n31 19 19 19\n32 19 20 20\n",
            ],
        )],
    ),
    check(
        "cargo test --locked --offline --example cost_cut prices:: -- --nocapture",
        &[(
            "Can one tree survive an unknown quote?",
            &[
                "ratio 17/12; size 27991 common cut 15517; size 27992 cuts [15517, 15518]",
                "wrong pure word: worst and total regret 8/100 or 4/100",
            ],
        )],
    ),
    check(
        "demo pace",
        &[
            (
                "At half the deadline the same 16→80 ramp can have committed to size 35, 48 or 64",
                &[
                    "notch -4      16 19 22 25 28 31 35 39 43 48 54 62 80",
                    "notch +0      16 21 27 32 37 43 48 53 59 64 69 75 80",
                    "notch +4      16 26 36 44 52 58 64 69 73 76 78 80 80",
                ],
            ),
            (
                "Skip three updates or reverse the target and still land at the new deadline",
                &[
                    "notch +0      16 21 27 32 32 32 32 40 48 56 64 72 80   | max jump 8, overshoot 0, landing error 0",
                    "notch +0      16 21 27 32 37 37 37 31 25 18 12   | max jump 7, overshoot 0, landing error 0",
                ],
            ),
            (
                "A straight catch-up line also lands",
                &[
                    "catch-up line 16 21 26 31 31 31 31 39 47 55 63 71 80   | max jump 9, overshoot 0, landing error 0",
                ],
            ),
        ],
    ),
    check(
        "demo tree_learn",
        &[(
            "With the best leaf inside the worst branch, only the flat learner put a majority on it",
            &[
                "best leaf in worst group; 40960 total attempts per seed, seeds 1 through 5",
                "first round over half on best leaf: [Some(48), Some(49), Some(50), Some(48), Some(48)]",
                "nested                   successes [24224, 24358, 24440, 24229, 24395], range 24224..24440\n                         first round over half on best leaf: [None, None, None, None, None]",
                "even                     successes [18280, 18529, 18481, 18367, 18362], range 18280..18529\n                         first round over half on best leaf: [None, None, None, None, None]",
            ],
        )],
    ),
    check(
        "demo stake",
        &[
            (
                "At a 75% success chance a 3:1 split maximizes compounded log growth",
                &[
                    "  0.75    0.75      1.00    0.7500        0.130812                 1.250000     0.000000",
                ],
            ),
            (
                "the whole-unit replay covers 65,536 rounds",
                &["integer replay: 65536 rounds"],
            ),
            (
                "everything on the favourite beats 3:1",
                &["  0.75  all-in on favourite    1.0000            -inf                 1.500000"],
            ),
        ],
    ),
    check(
        "demo three_answers 81",
        &[
            (
                "if an answer can be impossible",
                &[
                    "costs [2, 2, 3], empty allowed:",
                    "costs [1, 1, 3], empty allowed:",
                    "[(0, 1), (3, 32), (0, 1)]\nno ends miss through 81",
                    "[(0, 1), (7, 41), (0, 1)]\nno ends miss through 81",
                ],
            ),
            (
                "At size 17 a parity-preserving golden split costs 8 instead of 7",
                &["first ends miss: n=17, optimal [7, 7, 3] costs 7; issued [7, 5, 5] costs 8"],
            ),
            (
                "sharing expansions repairs both strict station cuts",
                &[
                    "strict [2, 2, 3] n=17: [7, 7, 3], peak 7, total 102",
                    "strict [1, 1, 3] n=15: [7, 7, 1], peak 5, total 55",
                ],
            ),
        ],
    ),
    check(
        "demo spawn 32",
        &[
            (
                "32 ready workers take 11 ticks with local quotas, 15 with halving",
                &[
                    "busy 1, warm 3,",
                    "    32        11   (11,  0, 31)   (15,  0, 31)",
                ],
            ),
            (
                "A delayed counter drains at 60 instead of 32",
                &["    32        11   (11,  0, 31)   (15,  0, 31)   (12, 28, 59)"],
            ),
            (
                "losing the first child's ten permits leaves 22",
                &["lose first child and its 10 permits: 22 ready at tick 11 after 22 attempts"],
            ),
        ],
    ),
    check(
        "demo flow",
        &[
            (
                "Pass 24,576 items at 3/8 per tick with at most one queued after service",
                &[
                    "65536 ticks; receiver 96/256",
                    "carry/carry           sent 24576 completed 24576 remaining    0 peak 2/1",
                    "four links, initial stock [0, 1, 0, 1]: post-service peaks [1, 1, 1, 1]; completed 24576",
                ],
            ),
            (
                "A same-mean random receiver peaks at 361",
                &["carry/coin            sent 24576 completed 24269 remaining  307 peak 361/361"],
            ),
            (
                "cuts the post-service peak from 5,347 to 885 bytes and finishes 23 ticks earlier",
                &[
                    "file: 846 lines, 143780 bytes, longest 905; receiver 84 bytes/tick",
                    "line-paced: peak bytes before/after 5431/5347, all 143780 bytes verified in order by tick 1746",
                    "byte-paced: peak bytes before/after 969/885, all 143780 bytes verified in order by tick 1723",
                ],
            ),
        ],
    ),
    check(
        "demo forget",
        &[
            (
                "one third older than any requested age at dial 12",
                &["fixed dial 12;", "golden (bound 4/3)"],
            ),
            (
                "At a million ticks even the best arrangement needs 45 checkpoints",
                &[
                    "Equal count at tick 1000000; offline minimum for full history at factor 4/3: 45",
                ],
            ),
            (
                "The hard cap held, but lost the only line containing `manual review`",
                &[
                    "peak count 32",
                    "Lines containing 'manual review': 0 retained of 1 input",
                ],
            ),
        ],
    ),
    check(
        "cargo build --offline --locked --release --example clock_packet &&\ncargo run --offline --locked --release --example night",
        &[(
            "cap verdict break when the cap drops after the first spawn",
            &[
                "worker cap: BROKEN",
                "first broken cap: tick 1, 2 committed identities for 1 slot",
            ],
        )],
    ),
    check(
        "demo turns",
        &[
            (
                "One worker gives 100,000 single turns to thirteen tasks on a chain of twelve forks, each 1 light to 15 heavy",
                &[
                    "100000 turns a run.",
                    "chain, 1 light to 15 heavy: 13 leaves, 12 forks deep\n",
                ],
            ),
            (
                "One flat list keeps every task within 0.875 of a turn of its share; forks that each decide alone leave the deepest task 3.195 turns behind",
                &[
                    "chain, 1 light to 15 heavy: 13 leaves, 12 forks deep\n  flat list        0.812    0.875      1.43   2.180 / 0.923\n  fork by fork     3.195    3.773      5.99   4.312 / 4.312\n",
                    "\n     12                 3.195  3.773   4.312              0.749  0.724\n",
                ],
            ),
            (
                "fork by fork a task is 1,250 turns behind after 10,000, while the flat list stays inside its proved 5/6",
                &[
                    "three leaves: v and y split one half, z has the other half. 10000 turns.\n",
                    "\n  fork by fork  1250.000 /    0.375 ",
                    "\n  flat list        0.125 /    0.500       0.375 /    0.500       0.375 /    0.500\n",
                    "whatever the shares do: at most 5/6 behind, 2/3 ahead.\n",
                ],
            ),
            (
                "The tested lottery opponent puts a task more than 1,437 turns behind with the right seed, and 7.5 with the wrong one",
                &[
                    "\n  lottery          6.125 /  118.000       5.000 /  184.625    1437.750 /    0.000\n",
                    "\n  lottery, the same opponent without the seed: 7.500 /  146.000\n",
                ],
            ),
            (
                "Change one branch and the flat list moves 19,910 of the other branch's turns; the other rules move none",
                &[
                    "\n  flat list      19910\n  fork by fork       0\n  golden turn        0\n  lottery            0\n",
                ],
            ),
        ],
    ),
    check(
        "demo ticket",
        &[
            (
                "In the first 512 tickets each shard gets 64, yet 295 slot/shard pairs go unused",
                &[
                    "start 0, 512 tickets; ideal count per pair = 512/512",
                    "\ngolden high/low   64..64  6..9  0..4  295  0\n",
                ],
            ),
            (
                "A fixed striped grid covers every pair once",
                &["\nstriped grid      64..64  8..8  1..1  0  0\n"],
            ),
            (
                "a periodic load sends 4,096 bytes to one shard and 64 to each other. Its next shard is predictable 511 times out of 511",
                &[
                    "\ngolden high/low   bytes [4096, 64, 64, 64, 64, 64, 64, 64]; last shard + 5: 511/511 predictions\n",
                ],
            ),
        ],
    ),
    check(
        "demo coder",
        &[
            (
                "the previous-byte model packs the 143,780-byte field records into 68,645 bytes",
                &[
                    "examples/support/snapshot/field-records.txt: 143780 raw bytes",
                    "previous      68645      549117",
                ],
            ),
            (
                "global counts cost 2,191 code bits versus 2,050 for even weights",
                &["one of each byte: global 2191 code bits, even 2050"],
            ),
            (
                "At range width four a positive-weight byte cannot be sent",
                &["R=4 gets [2,2): byte 0x01 has zero issued width"],
            ),
        ],
    ),
    check(
        "sh examples/stations/sweep.sh",
        &[
            (
                "golden's maximum lag is 3.609 turns versus 2.859 for supersilver",
                &[
                    "tree maximum turns behind (64 even leaves, 100000 turns)\n  gold=3.609",
                    "supersilver=2.859",
                ],
            ),
            (
                "golden and 5/8 both cost 30 in the worst case",
                &["gold=13/15;30/84/45", "5/8=13/15;30/81/43"],
            ),
        ],
    ),
    check(
        "demo budget",
        &[
            (
                "Compare eight tasks at one million spent units",
                &[
                    "8 tasks compared at 1000000 spent units. A turn's cost is known only when it ends.\n",
                    "     1 to 64, any task ",
                ],
            ),
            (
                "At costs 1–64, charging after service peaks at 44.6 behind / 50.9 ahead; equal turns fall 2,187.8 behind",
                &[
                    "\neven shares; largest behind / ahead of any task, in spent units\n",
                    "\n  charged after            0.9 /      0.9        44.6 /     50.9 ",
                    "\n  equal turns              0.9 /      0.9      2187.8 /   1935.6 ",
                ],
            ),
            (
                "A permanently expensive task gets 90.14% instead of 12.50% under equal turns",
                &[
                    "\none task always 64, even shares: its part of everything spent (its share is 12.50%)\n  charged after     12.50%\n  reserve, refund   12.50%\n  rotation, carry   12.50%\n  equal turns       90.14%\n",
                ],
            ),
            (
                "Both bounds are attained on twelfths for two, three and four tasks",
                &[
                    "\n  tasks  largest turn  look ahead  most behind (limit)  most ahead (limit)  states\n      2             4           1           42 ( 42)           42 ( 42)      84\n      2             4           4           24 ( 24)           24 ( 24)      48\n      3             4           1           64 ( 64)           44 ( 44)    7518\n      3             4           2           56 ( 56)           40 ( 40)    6012\n      3             4           4           40 ( 40)           32 ( 32)    3432\n      4             2           2           26 ( 26)           18 ( 18)   35720\n",
                ],
            ),
            (
                "Reserving improves the lag bound (109.9 vs 165.1) but increases the unit-cost lead (17.6 vs 0.7)",
                &[
                    "\nproved for any shares and any costs up to 64, behind / ahead:\n  charged after      165.1 /   63.9\n  reserve, refund    109.9 /   56.0\n  owed-rule runs in the two tables above beyond their limit, in whole numbers: 0 of 16\n",
                    "\n  charged after            0.9 /      0.7 ",
                    "\n  reserve, refund          7.6 /     17.6 ",
                ],
            ),
            (
                "A turn of 640 puts its task 560.0 ahead",
                &[
                    "\neven shares, all turns 1 but one turn of 640, ten times the stated largest:\n  charged after         80.8 /    560.0\n  reserve, refund       80.8 /    560.0\n",
                ],
            ),
            (
                "A stopped task ranked with the rest stalls an owed-first run after 1,000 idle grants; left out of the pick, the run completes",
                &[
                    "kept          15292    500357       43.9 /     53.6      0   1000000   1000021  +21  complete",
                    "ranked        15292    500357       43.9 /     49.9   1000    500357    500357   +0  stalled",
                    "kept          15292    500357       43.9 /     53.6      0   1000000   1000021  +21  complete",
                    "ranked        15292    500357       43.9 /     49.9   1000    500553    500553   +0  stalled",
                ],
            ),
            (
                "Stop task four at turn 15,000: all six finish, charging 5–24 extra units",
                &[
                    "task four leaves after 15000 completed turns under every rule",
                    "1000014  +14  complete",
                    "1000014  +14  complete",
                    "1000014  +14  complete",
                    "1000013  +13  complete",
                    "1000024  +24  complete",
                    "1000005   +5  complete",
                ],
            ),
        ],
    ),
    check(
        "demo throttle",
        &[
            (
                "Eight tasks share 100 units a tick when no call knows its cost in advance",
                &[
                    "8 tasks with golden shares, 38.9% down to 1.3%, make calls of 1 to 64 units; a call's cost\nis known only when it ends. 100 units of allowance arrive each tick for 10000 ticks.\n",
                ],
            ),
            (
                "Starting a call only when the largest call is covered never passes the burst cap and holds back at most 63 units; starting whenever anything is left overdraws by at most 63 and holds back nothing",
                &[
                    "\nproved for every load: reserve excess 0, held at most 63, discarded 0; debt excess at most 63,\nheld 0, discarded 0.\n",
                    "\nevery task always has work\n                    spent   excess     tick        10  discarded   held   wait of each task, largest share first\n  reserve          99.99%        0      159      1061          0     63       3     4     6     9    14    23    33    52\n  debt            100.00%        0      160      1063          0      0       3     4     6     9    14    22    33    52\n",
                    "\n  debt             14.18%       60      223       323          0      0       2     3     4     7     9    14    23    36\n",
                ],
            ),
            (
                "A fixed ten-tick window runs 2.03% over the rate and spends 2,098 units in ten ticks against 1,000 arriving",
                &[
                    "\n  fixed window  one count per 10 ticks; a call starts while the count is below the window's 1000\n",
                    "\n  tick, 10   most spent in one tick, and in any 10 consecutive ticks, in which 1000 arrive\n",
                    "\n  fixed window    102.03%    21149     1062      1062          0      0      10    10    10    10    20    20    40    50\n",
                    "\n  fixed window    102.03%    22049     1062      2098          0      0       1     1     1     1     2     2     4     5\n",
                ],
            ),
            (
                "A separate allowance for each task throws away 97,553 units while one task has nothing to do",
                &[
                    "\nthe largest share has nothing to do from tick 2500 to 5000\n",
                    "\n  separate         90.20%      216      296      1219      97553    514       2     3     5     7    12    19    30    48\n",
                ],
            ),
            (
                "An allowance for each of two teams passes the common limit by 59 and throws away 62,476 units; one allowance does neither",
                &[
                    "\nto do from tick 2500 to 5000. Every row meets the same calls, and its excess is counted against\nthe common limit of 163 whatever burst caps it has. team: an allowance for each team.\n",
                    "\n                    cap   limit    spent   excess     tick        10  discarded   held   wait of each task, large team first\n  reserve           163       0   99.99%        0      162      1063          0     63       5     5     5     5    12    13    13    12\n",
                    "\n  team reserve      228      65   93.74%       59      208      1104      62476    152       5     5     5     5    14    14    14    14\n",
                ],
            ),
            (
                "With a burst cap one unit below the largest call, reserving admits nothing in 10,000 ticks",
                &[
                    "\nreserve with a burst cap of 63, one unit below the largest call, every task with work:\n                    spent   excess     tick        10  discarded   held   wait of each task, largest share first\n  reserve           0.00%      -63        0         0     999900     63   10000 10000 10000 10000 10000 10000 10000 10000\n",
                ],
            ),
            (
                "Where work comes in bursts a burst cap of 163 lets it use 11.10% of the allowance",
                &[
                    "\nwork exists only in ticks 9 and 10 of every 20\n                    spent   excess     tick        10  discarded   held   wait of each task, largest share first\n  reserve          11.10%       -3      158       260          0     63       2     3     5     8    11    19    31    46\n",
                    "  reserve       one allowance, burst cap 163; a call starts only when 64 units are in hand\n",
                ],
            ),
            (
                "One call of 640 puts spending 576 over the cap and makes its own task wait 70 ticks instead of 9",
                &[
                    "\nevery task always has work, but call 1001 of task 4 costs 640, ten times the stated largest:\n                   excess      that task's wait      longest other wait\n  reserve             576                    70                      56\n",
                    "\n  every arrangement made that call. Without it the waits are 9 and 52 under reserve.\n",
                ],
            ),
            (
                "The smallest share waits 52 ticks under the fair rule and 5 under strict rotation, which ends 263,988.1 units from the shares",
                &[
                    "\n  charged after          52       52            50         171            61.5 /     55.5\n",
                    "\n  strict rotation         5        5            10        none        263988.1 / 111669.2\n",
                ],
            ),
            (
                "Hand a pausing task's balance on and it ends 500.0 units behind after waiting through all 1,000 of its ticks with work; keep it and it stays within 0.5",
                &[
                    "\none of two even tasks has work on even ticks only, for 2000 ticks; calls of 1 unit, 1 unit\nof allowance a tick. Proved with the balance kept: never more than 0.5 units behind or ahead\n  reserve              0.5 /     0.5          0      0      2     500.0 /   500.0          0      0   1000\n",
                ],
            ),
        ],
    ),
    check(
        "demo two_limits",
        &[
            (
                "even the best schedule misses a share by at least 100 units after 1,000 calls",
                &[
                    "positive ([1, 1], [1, 2])",
                    "1000 calls: best possible terminal worst distance = 200/2 units",
                ],
            ),
            (
                "waiting instead of skipping cuts first-resource error from 500 to 0.5 at the cost of 999 calls",
                &[
                    "FirstAxis t=1000 open calls=[2000, 1000] spent=[3000, 6000] unused=[7000, 0] peak=[[1000, 2002], [1000, 2002]]/2",
                    "WaitFirst t=1000 open calls=[1001, 1000] spent=[2001, 5001] unused=[7999, 999] peak=[[1, 3000], [1, 3000]]/2",
                ],
            ),
        ],
    ),
    check(
        "demo idle",
        &[
            (
                "the intermittent task gets 50 calls; handing its balance on gives it zero, or 100 when it is listed first",
                &[
                    "Freeze: spent=200 calls=[150, 50] lifetime peaks=[30, 30]/60 since-return peak=30/60",
                    "HandOn: spent=200 calls=[200, 0] lifetime peaks=[3000, 3000]/60 since-return peak=30/60",
                    "Alternating availability, the two tasks listed the other way: 200 clock ticks, largest turn 1, returning task 0 (zero-based)\nFreeze: spent=200 calls=[50, 150] lifetime peaks=[30, 30]/60",
                    "HandOn: spent=200 calls=[100, 100] lifetime peaks=[3000, 3000]/60 since-return peak=30/60",
                ],
            ),
            (
                "Handed sleeping balances and looking one unit ahead, the kernel first differs at tick 43 in the unequal control",
                &["unequal first differs at tick 43"],
            ),
        ],
    ),
    check(
        "demo band",
        &[
            (
                "Nearest changes size on 235 of 240 ticks of a steady rise where 27 would do",
                &[
                    "creep: demand rises by one a tick for 240 ticks, from 100",
                    "\n          4       235     235     235     236        27      47     235     105        0 /  480      0 /  950      0 /  663\n",
                ],
            ),
            (
                "the middle is forced to 999 changes where 250 would do. At this tolerance four is the sharp worst-case factor for deterministic rules without foresight; going back onto the demand makes 999 where one would do",
                &[
                    "\n          4      9         4           999 / 1         999 / 111         999 / 250                 250\n",
                ],
            ),
            (
                "the kernel's share cut is a best place at every count of sizes to 4,096; at a third, only a band of size 3 has a suboptimal first cut, but using the cut recursively costs extra at 4,075 counts",
                &[
                    "9 and 17 sizes. dearer: at how many of the counts of sizes from 2 to 4096 a rule followed",
                    "\n      1 : 2             2 3 4 5           4083 by 6              0 by 0  none\n",
                    "\n      1 : 3             2 3 5 6          4092 by 12           4075 by 1  [3]\n",
                ],
            ),
        ],
    ),
    check(
        "demo redivide",
        &[
            (
                "the raw kernel cut misses quota on 2,835 ticks; the checked cut misses none",
                &[
                    "\n  cut                            16897          363216              0\n",
                    "unscored raw cut: 2835 ticks outside quota",
                ],
            ),
            (
                "moves none on all 17,820 walks of five small weights",
                &[
                    "every list of 5 weights from 1 to 8 in rising order (792 lists), cap from 0 up to every turning point from 1 to the sum of the weights and back to 0: 17820 runs",
                    "\n  soonest                            0               0              0\n",
                ],
            ),
            (
                "soonest moves 312 more workers than the least of 4,527 over 1,000 small cases",
                &[
                    "1000 small made-up cases, 2 to 4 branches, 4, 6 or 8 ticks, weights and cap wandering; sums over the cases: the cap moves 2403, the proved lower limit 4319, the least over every schedule 4527",
                    "\n  soonest      4839             312                 860                      4              0\n",
                ],
            ),
            (
                "every one of the five moves 600 workers where at most 4 would do",
                &[
                    "weights built against each rule: three branches under a cap of 3, one worker each to begin, 300 ticks.",
                    "\n  cut           600                          4        0\n",
                    "\n  remainders    600                          4        0\n",
                    "\n  first         600                          2        0\n",
                    "\n  owed          600                          4        0\n",
                    "\n  soonest       600                          2        0\n",
                ],
            ),
        ],
    ),
    check(
        "demo hunt",
        &[
            (
                "On two equal branches under a pool of three it moves 1,335 where holding moves 7",
                &[
                    "two branches with 1000 units each; pool 3, 1 unit a worker-tick",
                    "\n  remainders    667   1335         669        0        0         0  667 667\n",
                    "\n  owed          667      7           3        0        0         0  666 667\n",
                    "\n  soonest       667      7           3        0        0         0  666 667\n",
                ],
            ),
            (
                "with a three-tick warm-up it takes 892 ticks where holding takes 672",
                &[
                    "  warm-up 3: no division finishes before tick 670\n",
                    "\n  remainders    892    447         225      675        0         0  892 892\n",
                    "\n  owed          672      7           3       15        0         0  669 672\n",
                    "\n  soonest       672      7           3       15        0         0  669 672\n",
                ],
            ),
        ],
    ),
    check(
        "demo ends",
        &[
            (
                "On 1,000 small cases that moves the ends 4,831 slots, the least any schedule could in every case, where placing every end afresh moves 9,595",
                &[
                    "small cases: 1000 made-up cases of 2 to 4 ranges on 6 to 14 slots for 4, 6 or 8 ticks",
                    "  shift: afresh 9595, hold 4831, least of any schedule 4831; hold at the least in 1000 of 1000 cases\n",
                ],
            ),
            (
                "Slots whose range changes are over the least in 40 of the small cases",
                &[
                    "  changed: hold 2473, least of any schedule 2424; hold over the least in 40 cases, by at most 2\n",
                ],
            ),
            (
                "Going back to the exact place instead put an end past the next in 46",
                &["  recentre put an end before the end ahead of it in 46 cases\n"],
            ),
        ],
    ),
    check(
        "demo follow",
        &[(
            "compare rent with the cheapest fixed pool that waits no more",
            &[
                "After each following row is the cheapest fixed pool from 1 to 256 that waited no more.",
                "files: 3 generated text files, 11 846 17 lines",
            ],
        )],
    ),
    check(
        "demo stateless",
        &[(
            "the fixed grid travels 7,200 slots; holding travels 64",
            &[
                "a wobble of one, 100 ticks, at each of 64 positions; width 8",
                "a grid of step 9 moves 900 at 8 positions and nothing at 56, 7,200 in all",
                "holding moves at most 1 at a position, 64 in all",
            ],
        )],
    ),
    check(
        "cargo run --offline --release --example replay",
        &[
            (
                "seven days of Google arrivals",
                &[
                    "10080 minutes of job submissions in 4 scheduling classes",
                    "\n150331 jobs in 7 days.",
                ],
            ),
            (
                "Settings chosen the previous day still cost less on all six days",
                &[
                    "\n  warm-up 0: the kept setting paid the day's smallest share on 6 of 6 days;\n  against the day before's pool it paid less on 6 of 6;",
                    "\n  warm-up 1: the kept setting paid the day's smallest share on 1 of 6 days;\n  against the day before's pool it paid less on 6 of 6;",
                    "\n  warm-up 3: the kept setting paid the day's smallest share on 3 of 6 days;\n  against the day before's pool it paid less on 6 of 6;",
                    "\n  warm-up 10: the kept setting paid the day's smallest share on 1 of 6 days;\n  against the day before's pool it paid less on 6 of 6;",
                ],
            ),
            (
                "waiting increases on three",
                &[
                    "\n  warm-up 3: the kept setting paid the day's smallest share on 3 of 6 days;\n  against the day before's pool it paid less on 6 of 6; it waited less on 3, the same\n  on 0 and more on 3; it paid less and waited no more on 3\n",
                ],
            ),
            (
                "A one-minute horizon with a ten-minute warm-up reverses the cost result",
                &[
                    "\nwarm-up 10, the whole week\n",
                    "\n        1      0  10089  653505   503174  143660   454     39  held     10083  393237   498006   75439   166%\n",
                ],
            ),
            (
                "counting each job as one unit",
                &[
                    "Each job is one unit of work and one\nready worker finishes 1 a minute; that is a model, not a measurement.",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example classes",
        &[
            (
                "Divide 24 workers among four queues",
                &[
                    "150331 jobs in 4 classes arrive minute by minute for 7 days. A fixed pool is divided among",
                ],
            ),
            (
                "strict quota matches the undivided pool's wait",
                &[
                    "\nwarm-up 0, the whole week",
                    "\n  one pool, not divided            5616007       16        0       90834       24        0       19344       32        0\n",
                    "\n  within 0 of the checked cut      5616007    30392        0       90834   135998        0       19344   196836        0\n",
                ],
            ),
            (
                "allowing four workers of slack beats strict quota on the week",
                &[
                    "\nwarm-up 3, the whole week",
                    "\n  one pool, not divided            5616134       16       48       90918       24       72       19419       32       96\n",
                    "\n  held, furthest behind            6791746     8176    10529      331988    67400    81084      160575   122964   142205\n",
                    "\n  within 0 of the checked cut     14284198     9096    10821      367325    71020    82510      168136   127964   145392\n",
                    "\n  within 4                        10679985     2826     4119      251935    37964    51310      114243    77594    97790\n",
                ],
            ),
            (
                "the previous day's width also wins on all six judged days",
                &[
                    "\n        3    24  8 8 4 8 8 4         235224   227711   299065   331499       6 of 6     2 of 6\n",
                ],
            ),
            (
                "Changing which class gives a worker can erase the gain",
                &["\n        3    24            251935      4           367325      0    331988\n"],
            ),
            (
                "Too much slack",
                &[
                    "\n  within 16                              -        -        -      710467      200      332      183376     5236     7833\n",
                ],
            ),
            (
                "a smaller pool can make waiting worse",
                &["\n        3    16           7006822      1         14284198      0   6791746\n"],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example together",
        &[
            (
                "width four",
                &[
                    "\n  within 4                        174004    360716     80    10067    15098\n",
                    "\n  widths that paid less and waited less than every strict division: 1, 2, 4, 8\n",
                ],
            ),
            (
                "18 trials with warm-up",
                &["\n  positive warm-ups: both less in 18 of 18 day comparisons\n"],
            ),
            (
                "Without warm-up",
                &[
                    "\nwarm-up 0, horizon 1, slack 8 ",
                    "\n  one pool, not divided           193825         0     94    40609        0\n",
                    "\n  held, soonest limit             193825         0     94   115877        0\n",
                ],
            ),
            (
                "Removing sizing slack",
                &[
                    "\n        3       16      0              156771       2282592      0  161748  2361298         no\n",
                ],
            ),
            (
                "changing the donor",
                &[
                    "\n        3                        4  174004   360716                       1  187050   412667         181379   390654\n",
                ],
            ),
            (
                "width 16 can strand work",
                &[
                    "\n  within 16                            -         -      -        -        -\n",
                ],
            ),
        ],
    ),
    check(
        "cargo run --offline --release --example matched",
        &[
            (
                "pick the cheapest fixed pool that waited no more",
                &[
                    "the one that waited least on the week. Beside it the fixed pool that paid least among those that\nwaited no more, of every size from 1 to 128 workers: once divided strictly within one worker of",
                    "pools are chosen knowing the week.",
                ],
            ),
            (
                "The carried rule costs less at all four warm-ups",
                &[
                    "\n        0        1      8      0  193825        0    94    94  afresh          947520        0   20.5%    94  afresh          947520        0   20.5%   yes\n",
                    "\n        1        2      8      2  178841   116087    71    26  held, first     262106   113540   68.2%    26  held, first     262106   113540   68.2%   yes\n",
                    "\n        3        4      8      4  174004   360716    80    24  held, first     241968   337629   71.9%    23  within 4        231886   300190   75.0%   yes\n",
                    "\n       10       11      8      4  172440  1216094    57    22  held, behind    221870  1109856   77.7%    21  within 2        211953  1136931   81.4%   yes\n",
                ],
            ),
            (
                "can need a higher peak",
                &[
                    "  warm-up  horizon  slack  width    paid   waited  peak  pool  division          paid   waited   share  pool  division          paid   waited   share  less\n",
                    "\n        3        4      8      4  174004   360716    80    24  held, first     241968   337629   71.9%    23  within 4        231886   300190   75.0%   yes\n",
                ],
            ),
            (
                "the follower costs less in 57 of 64 cases",
                &[
                    "\n  warm-up 0: the following pool paid less than the strict fixed pool in 16 of 16 rows, with none to compare in 0, and less than the fixed pool under any division in 16 of 16\n",
                    "\n  warm-up 1: the following pool paid less than the strict fixed pool in 16 of 16 rows, with none to compare in 0, and less than the fixed pool under any division in 16 of 16\n",
                    "\n  warm-up 3: the following pool paid less than the strict fixed pool in 16 of 16 rows, with none to compare in 0, and less than the fixed pool under any division in 15 of 16\n",
                    "\n  warm-up 10: the following pool paid less than the strict fixed pool in 14 of 16 rows, with none to compare in 2, and less than the fixed pool under any division in 10 of 16\n",
                ],
            ),
            (
                "including every horizon at least as long as warm-up",
                &[
                    "\nWhere the horizon is at least the warm-up: less than the fixed pool under any division in 46 of 46 rows; where it is shorter, in 11 of 18\n",
                ],
            ),
            (
                "A shorter horizon can more than double the bill",
                &[
                    "\n        3        1      0      8  291735   141404   229    35  held, first     352835   138558   82.7%    28  within 8        282352   134463  103.3%    no\n",
                    "\n       10        1      0     16  556536   406205   427    63  held, soonest   635418   399621   87.6%    27  within 16       272484   359858  204.2%    no\n",
                    "\n       10        1      4     16  513264   343681   432   102  held, behind   1028874   343213   49.9%    28  within 16       282548   293700  181.7%    no\n",
                    "\n       10        1     16     16  451288   221787   444     -  -                    -        -       -    32  within 16       322560   188837  139.9%    no\n",
                    "\n       10        2      0     16  323792   492212   227    40  afresh          403280   488789   80.3%    26  within 8        262392   457138  123.4%    no\n",
                    "\n       10        2      4      4  319285   443041   228    51  held, first     514182   441696   62.1%    27  within 8        272430   411559  117.2%    no\n",
                    "\n       10        2     16      8  297870   272449   209     -  -                    -        -       -    29  within 16       292639   245115  101.8%    no\n",
                ],
            ),
            (
                "Restricting only the fixed pool would overstate the wins",
                &[
                    "\nAll warm-ups: less than the strict fixed pool in 62 of 64 rows, with none to compare in 2; less than the fixed pool under any division in 57 of 64\n",
                ],
            ),
            (
                "Choose both settings the previous day instead",
                &[
                    "\nChosen the day before. Under the carried rule the width that waited least on one day is run on\nthe next. Beside it, run on that same next day, the fixed pool that paid least on the earlier day\n",
                ],
            ),
            (
                "the follower costs less in all 24 trials but waits no more in only 17",
                &[
                    "\n  warm-up 0: the following pool paid less on 6 of 6 days, waited no more on 6, and did both on 6\n",
                    "\n  warm-up 1: the following pool paid less on 6 of 6 days, waited no more on 5, and did both on 5\n",
                    "\n  warm-up 3: the following pool paid less on 6 of 6 days, waited no more on 3, and did both on 3\n",
                    "\n  warm-up 10: the following pool paid less on 6 of 6 days, waited no more on 3, and did both on 3\n",
                    "\n6 judged days at 4 warm-ups: paid less in 24 of 24 trials, waited no more in 17, both in 17\n",
                    "\nAcross trials (following vs fixed): 624917 vs 1245310 worker-minutes paid; 1497854 vs 1779199 job-minutes waited.\n",
                ],
            ),
            (
                "the follower costs less in all 24 trials",
                &[
                    "\n        0  sum         167610        0                              652320      116   25.7%\n",
                    "\n        1  sum         154969   101043                              221891   116405   69.8%\n",
                    "\n        3  sum         151166   315569                              193715   349931   78.0%\n",
                    "\n       10  sum         151172  1081242                              177384  1312747   85.2%\n",
                ],
            ),
        ],
    ),
];
