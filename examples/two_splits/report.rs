use super::*;

pub(super) fn print(ladders: &[Ladder], jobs: &[Job], cells: &[Cell], arms: &[Arm]) {
    let label = |arm| arm_label(ladders, arm);
    print_runs(ladders, jobs, cells, label);
    print_plastic(jobs, cells);
    let rows = print_rank(jobs, cells, arms, label);
    print_work(jobs, cells, &rows, label);
    print_rules(ladders, &rows, label);
}
type RankRow = (Bill, Arm, u64, f64, u32);
fn arm_label(ladders: &[Ladder], arm: Arm) -> String {
    match arm {
        Arm::Plain => "no ladder (the reference)".to_string(),
        Arm::Sizes(ladder) => {
            let name = ladders[ladder].name.split(',').next().expect("a name");
            format!("{name}: its sizes only, from plain ranges")
        }
        Arm::Ladder(ladder, rules) => format!("{} ({})", ladders[ladder].name, words(rules)),
    }
}
fn print_runs(ladders: &[Ladder], jobs: &[Job], cells: &[Cell], label: impl Fn(Arm) -> String) {
    println!(
        "2. Every run: units asked | refused | held, summed over ticks | of those, not asked for | splits | joins"
    );
    for (&(workload, load), cell) in jobs.iter().zip(cells) {
        println!("  {}, load {load}%", WORKLOADS[workload].name);
        for (&arm, bill) in cell {
            println!(
                "    {} | {} | {} | {} | {} | {} | {}",
                label(arm),
                bill.asked,
                bill.refused,
                bill.held,
                bill.waste,
                bill.splits,
                bill.joins
            );
        }
    }
    let unmoved: Vec<_> = (0..ladders.len())
        .filter(|&ladder| {
            cells.iter().all(|cell| {
                [Rejoining::Siblings, Rejoining::Neighbors]
                    .iter()
                    .all(|&rejoining| {
                        cell[&Arm::Ladder(ladder, (Placing::LeastWaste, rejoining))]
                            == cell[&Arm::Ladder(ladder, (Placing::SmallestBlock, rejoining))]
                    })
            })
        })
        .map(|ladder| ladders[ladder].name)
        .collect();
    println!(
        "  the two placement rules gave the same bill in every run for {} of {} ladders: {}",
        unmoved.len(),
        ladders.len(),
        unmoved.join("; ")
    );
}

fn print_plastic(jobs: &[Job], cells: &[Cell]) {
    println!("3. Does plastic's second law pay?");
    let kinds = [
        ("all workloads", 0..WORKLOADS.len()),
        ("scaled workloads", 0..SCALED),
        ("workloads on named rungs", SCALED..WORKLOADS.len()),
    ];
    println!(
        "Placement and rejoining | Workloads | Won | Tied | Lost | Most won by | Most lost by | Refused: first / second / both"
    );
    let mut in_all = [0; 3];
    for rules in RULES {
        for (kind, workloads) in &kinds {
            let (mut wins, mut ties, mut losses) = (0, 0, 0);
            let (mut most_won, mut most_lost) = (0.0_f64, 0.0_f64);
            let mut totals = [0_u64; 3];
            let mut asked = 0;
            for (job, cell) in jobs.iter().zip(cells) {
                if !workloads.contains(&job.0) {
                    continue;
                }
                let each = PLASTIC_ARMS.map(|l| cell[&Arm::Ladder(l, rules)].refused);
                let alone = each[0].min(each[1]);
                let cell_asked = cell[&Arm::Plain].asked;
                asked += cell_asked;
                for (total, one) in totals.iter_mut().zip(each) {
                    *total += one;
                }
                if each[2] < alone {
                    wins += 1;
                    most_won = most_won.max(percent(alone - each[2], cell_asked));
                } else if each[2] == alone {
                    ties += 1;
                } else {
                    losses += 1;
                    most_lost = most_lost.max(percent(each[2] - alone, cell_asked));
                }
            }
            if workloads.len() == WORKLOADS.len() {
                in_all = [in_all[0] + wins, in_all[1] + ties, in_all[2] + losses];
            }
            let [a, b, c] = totals.map(|total| percent(total, asked));
            println!(
                "  {} | {kind} | {wins} | {ties} | {losses} | {most_won:.2}% | {most_lost:.2}% | {a:.2}% / {b:.2}% / {c:.2}%",
                words(rules)
            );
        }
    }
    println!(
        "  under the four pairs of rules together, {} comparisons: {} won, {} tied, {} lost",
        in_all.iter().sum::<i32>(),
        in_all[0],
        in_all[1],
        in_all[2]
    );
}

fn print_rank(
    jobs: &[Job],
    cells: &[Cell],
    arms: &[Arm],
    label: impl Fn(Arm) -> String,
) -> Vec<RankRow> {
    println!("4. Each arm against the best arm known afterwards");
    println!(
        "Workload | Load | Best arm (first if tied) | Units refused | Exact-size reference refused"
    );
    for (&(workload, load), cell) in jobs.iter().zip(cells) {
        let (&arm, best) = cell.iter().min_by_key(|(_, bill)| bill.refused).unwrap();
        let reference = cell[&Arm::Plain].refused;
        if best.refused < reference {
            println!(
                "  {} | {load}% | {} | {} | {reference}",
                WORKLOADS[workload].name,
                label(arm),
                best.refused
            );
        }
    }
    println!();
    println!(
        "  arm | refused in all | share of all asked | worst gap to the best, as a share of that cell's asked | mean gap | cells where it is best or ties the best"
    );
    let mut rows: Vec<_> = arms
        .iter()
        .map(|&arm| {
            let mut sum = Bill::default();
            let (mut gap, mut worst, mut best_in) = (0, 0.0_f64, 0);
            for cell in cells {
                let best = cell
                    .values()
                    .map(|bill| bill.refused)
                    .min()
                    .expect("an arm");
                let bill = cell[&arm];
                sum.add(bill);
                gap += bill.refused - best;
                worst = worst.max(percent(bill.refused - best, bill.asked));
                best_in += u32::from(bill.refused == best);
            }
            (sum, arm, gap, worst, best_in)
        })
        .collect();
    rows.sort_by_key(|row| (row.0.refused, row.1));
    for &(sum, arm, gap, worst, best_in) in &rows {
        println!(
            "  {} | {} | {:.2}% | {worst:.2}% | {:.2}% | {best_in} of {}",
            label(arm),
            sum.refused,
            percent(sum.refused, sum.asked),
            percent(gap, sum.asked),
            cells.len()
        );
    }
    rows
}

fn print_work(jobs: &[Job], cells: &[Cell], rows: &[RankRow], label: impl Fn(Arm) -> String) {
    println!("5. Share of the units asked that each arm refused, by workload");
    let names: Vec<_> = WORKLOADS.iter().map(|workload| workload.name).collect();
    println!("  arm | {}", names.join(" | "));
    for &(_, arm, ..) in rows {
        let shares = (0..WORKLOADS.len()).map(|workload| {
            let mut sum = Bill::default();
            for (job, cell) in jobs.iter().zip(cells) {
                if job.0 == workload {
                    sum.add(cell[&arm]);
                }
            }
            format!("{:.2}%", percent(sum.refused, sum.asked))
        });
        println!(
            "  {} | {}",
            label(arm),
            shares.collect::<Vec<_>>().join(" | ")
        );
    }

    println!("6. Waste and work");
    println!(
        "  arm | of the units held, the share nobody asked for | splits and joins for each request"
    );
    let requests = SCALES.len() * REQUESTS * cells.len();
    for &(sum, arm, ..) in rows {
        println!(
            "  {} | {:.2}% | {:.2}",
            label(arm),
            percent(sum.waste, sum.held),
            (sum.splits + sum.joins) as f64 / requests as f64
        );
    }
}

fn print_rules(ladders: &[Ladder], rows: &[RankRow], label: impl Fn(Arm) -> String) {
    let [first, second, both] = PLASTIC_ARMS;

    println!("7. What a ladder's bookkeeping costs beyond its sizes");
    println!(
        "  ladder | refused with its sizes only | refused under its best pair of rules, known afterwards | the difference, in points of the units asked"
    );
    let share = |arm: Arm| {
        let row = rows.iter().find(|row| row.1 == arm).expect("an arm");
        (row.0.refused, row.0.asked)
    };
    for (ladder, sizes) in [(0, 0), (1, 1), (first, both), (second, both), (both, both)]
        .into_iter()
        .chain((5..ladders.len()).map(|ladder| (ladder, ladder)))
    {
        let (alone, asked) = share(Arm::Sizes(sizes));
        let (best, rules) = RULES
            .map(|rules| (share(Arm::Ladder(ladder, rules)).0, rules))
            .into_iter()
            .min_by_key(|&(refused, _)| refused)
            .expect("a pair of rules");
        println!(
            "  {} | {:.2}% | {:.2}% ({}) | {:+.2}",
            ladders[ladder].name,
            percent(alone, asked),
            percent(best, asked),
            words(rules),
            percent(best, asked) - percent(alone, asked)
        );
    }

    println!("8. Rejoining: the two blocks of one split, against any two free neighbors");
    println!("  ladder, placement | refused rejoining siblings | refused rejoining neighbors");
    let mut fewer = 0;
    for (ladder, rungs) in ladders.iter().enumerate() {
        for placing in [Placing::LeastWaste, Placing::SmallestBlock] {
            let (siblings, asked) = share(Arm::Ladder(ladder, (placing, Rejoining::Siblings)));
            let (neighbors, _) = share(Arm::Ladder(ladder, (placing, Rejoining::Neighbors)));
            fewer += u32::from(siblings < neighbors);
            println!(
                "  {}, {} | {:.2}% | {:.2}%",
                rungs.name,
                words((placing, Rejoining::Siblings))
                    .split(',')
                    .next()
                    .expect("a placement"),
                percent(siblings, asked),
                percent(neighbors, asked)
            );
        }
    }
    println!(
        "  rejoining siblings refused fewer units in {fewer} of {} rows",
        2 * ladders.len()
    );
    let totals = rows
        .iter()
        .map(|(sum, arm, ..)| (*arm, sum.refused, sum.splits + sum.joins));
    price::report(totals, label);
}
