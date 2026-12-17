use super::{LADDERS, ODDS, Pick, Verdict};
use std::fmt::Write;

pub(super) fn excess(cost: u128, mark: u128) -> f64 {
    (cost as f64 / mark as f64 - 1.0) * 100.0
}

impl Pick {
    /// Compute both pre-case lotteries on a common integer denominator. No
    /// rounding between the individual costs and the minimax comparison.
    pub(super) fn report(&self, full: bool, pair: [usize; 2]) -> Verdict {
        let base = self.names.len();
        let names: Vec<_> = self
            .names
            .iter()
            .map(String::as_str)
            .chain(["mixed", "by lot"])
            .collect();
        let odds = ODDS[0] + ODDS[1];
        let scale = odds * base as u128;
        let unit = scale * self.unit;
        let [a, b] = pair;
        println!("== {} ==\n{}", self.title, self.counts);
        println!(
            "mixed: {} parts {}, {} parts {}; by lot: all {base} fixed options equally likely",
            ODDS[0], names[a], ODDS[1], names[b]
        );
        match &self.ideal {
            Some((what, _)) => println!("miss is over the least any pick could cost: {what}"),
            None => println!("miss is over the least cost among the listed defaults"),
        }
        if full || self.list {
            let ideal = if self.ideal.is_some() { "\tideal" } else { "" };
            if full {
                println!("Exact case costs: divide every numeric column by {unit}.");
            } else {
                println!("Case costs rounded to whole units; --cases shows exact scoring units.");
            }
            println!("case\t{}\tleast\tmost{ideal}", names.join("\t"));
        }
        let mut row = vec![0; names.len()];
        let mut worst = vec![(0.0_f64, 0); names.len()];
        let mut sum = vec![0.0; names.len()];
        let mut edges = vec![[0; 2]; names.len()];
        let mut line = String::new();
        for (i, fixed) in self.cost.iter().enumerate() {
            for (value, &cost) in row.iter_mut().zip(fixed) {
                *value = cost * scale;
            }
            row[base] = (ODDS[0] * fixed[a] + ODDS[1] * fixed[b]) * base as u128;
            row[base + 1] = fixed.iter().sum::<u128>() * odds;
            let low = *row[..base].iter().min().unwrap();
            let high = *row[..base].iter().max().unwrap();
            let ideal = self.ideal.as_ref().map(|(_, costs)| costs[i] * scale);
            let mark = ideal.unwrap_or(low);
            if full || self.list {
                line.clear();
                for v in row.iter().copied().chain([low, high]).chain(ideal) {
                    let shown = if full { v } else { (v + unit / 2) / unit };
                    write!(line, "\t{shown}").unwrap();
                }
                println!("{}{line}", self.cases[i]);
            }
            for (j, &v) in row.iter().enumerate() {
                let miss = excess(v, mark);
                if i == 0 || miss > worst[j].0 {
                    worst[j] = (miss, i);
                }
                sum[j] += miss;
                edges[j][0] += usize::from(low != high && v == low);
                edges[j][1] += usize::from(low != high && v == high);
            }
        }
        println!("default            | worst miss | mean miss | least in | most in | worst in");
        for (j, name) in names.iter().enumerate() {
            let (miss, i) = worst[j];
            let mean = sum[j] / self.cost.len() as f64;
            let [least, most] = edges[j];
            println!(
                "{name:18} | {miss:>9.2}% | {mean:>8.2}% | {least:>8} | {most:>7} | {}",
                self.cases[i]
            );
        }
        let safest = (0..names.len())
            .min_by(|&a, &b| worst[a].0.total_cmp(&worst[b].0))
            .unwrap();
        println!(
            "safest of the listed defaults: {} (worst miss {:.2}%); {} {:.2}%, {} {:.2}%",
            names[safest], worst[safest].0, names[a], worst[a].0, names[b], worst[b].0,
        );
        if let Some((what, work)) = &self.work {
            let each = names
                .iter()
                .zip(work)
                .map(|(name, work)| format!("{name} {work}"));
            println!("work, {what}: {}", each.collect::<Vec<_>>().join(", "));
        }
        println!();
        Verdict {
            title: self.title,
            safest: names[safest].to_string(),
            worst: (0..base.min(LADDERS.len()))
                .chain([base, base + 1])
                .map(|j| worst[j].0)
                .collect(),
            most: [edges[a][1], edges[b][1]],
            cases: self.cases.len(),
        }
    }
}
