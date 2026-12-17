use super::super::{attach, depth::local_reads_for};
use super::*;
use crate::exact::int;

pub(super) fn tolerance(tape: &[Packet]) -> Math<Option<f64>> {
    let mut e = Vec::new();
    for w in tape.windows(3) {
        let predicted = velocity(w[1], w[0], &mut 0)?;
        for (p, q) in predicted.into_iter().zip(w[2]) {
            if let Some((p, q)) = p.zip(q) {
                e.push(distance([p], [q])?.f64());
            }
        }
    }
    let mid = e.len() / 2;
    Ok((!e.is_empty()).then(|| *e.select_nth_unstable_by(mid, f64::total_cmp).1))
}
fn transition(h: &[Packet; 3], tol: f64, probes: &mut usize) -> Math<Packet> {
    let mut out = [None; 4];
    for (i, x) in out.iter_mut().enumerate() {
        if let (Some(a), Some(b), Some(c)) = (h[0][i], h[1][i], h[2][i]) {
            *probes += 1;
            let d = sub(c, b)?;
            if distance([d], [sub(b, a)?])?.f64() <= tol {
                let span = sub(c, a)?;
                *x = Some(add(c, span.map(|v| v / int(2)))?);
            }
        }
    }
    Ok(out)
}
#[derive(Default)]
struct Bill {
    probes: [usize; 2],
    headings: usize,
    projections: usize,
    lifts: usize,
    comparisons: usize,
}
fn distal([r, v, u, w]: Packet, bill: &mut Bill) -> Math<Packet> {
    let h = r.zip(v).map(|(r, v)| add(r, v)).transpose()?;
    let axis = v.and_then(|v| Frame::Measured.axis(v));
    let mut lift = |a: Option<Point>, u: Option<Point>| {
        a.zip(axis)
            .zip(u)
            .map(|((a, axis), u)| {
                bill.lifts += 1;
                attach(a, axis, u)
            })
            .transpose()
    };
    let p = lift(h, u)?;
    Ok([r, h, p, lift(p, w)?])
}
fn trial(
    tape: impl Iterator<Item = Packet>,
    mask: impl Fn(usize) -> bool,
    tol: f64,
    mut audit: impl FnMut(usize, [Packet; 4]),
) -> Math<([Score; 4], Bill)> {
    let mut h = [[[None; 4]; 3]; 2];
    let mut last = [None; 4];
    let mut bill = Bill::default();
    let mut scores: [Score; 4] = Default::default();
    let mut chosen = [0, 0];
    for (t, measured) in tape.enumerate() {
        let flat = transition(&h[0], tol, &mut bill.probes[0])?;
        let deep = transition(&h[1], tol, &mut bill.probes[1])?;
        let deep = distal(deep, &mut bill)?;
        let candidates = [flat, deep];
        let issued = [flat, deep, candidates[chosen[0]], candidates[chosen[1]]];
        audit(t, issued);
        let paid = if mask(t) { [None; 4] } else { measured };
        if t > 0 {
            for (s, p) in scores.iter_mut().zip(issued) {
                s.record(p, last, measured)?;
            }
        }
        // Both selectors see exactly the same already-issued pair and paid truth.
        if paid.iter().all(Option::is_some) && last.iter().all(Option::is_some) {
            let mut loss = [0.; 2];
            let mut exact = [false; 2];
            for (i, p) in candidates.iter().enumerate() {
                let mut s = Score::default();
                s.record(*p, last, paid)?;
                loss[i] = s.filled_mm;
                exact[i] = *p == paid;
            }
            bill.comparisons += 1;
            if exact[0] != exact[1] {
                chosen[0] = usize::from(exact[1]);
            }
            if loss[0] != loss[1] {
                chosen[1] = usize::from(loss[1] < loss[0]);
            }
        }
        let [r, v, u, _, w] = local_reads_for(paid, Frame::Measured, false, true)?;
        bill.headings += usize::from(paid[0].is_some() && paid[1].is_some());
        bill.projections += usize::from(u.is_some()) + usize::from(w.is_some());
        for (hist, next) in h.iter_mut().zip([paid, [r, v, u, w]]) {
            hist.rotate_left(1);
            hist[2] = next;
        }
        for (last, p) in last.iter_mut().zip(paid) {
            *last = p.or(*last);
        }
    }
    Ok((scores, bill))
}
pub(super) fn run(holdout: &[Packet], fresh: &[Packet], tol: f64) -> Math<()> {
    println!(
        "Tolerance from stw1 only: upper median speed residual {tol} mm. Three consecutive receipts per coordinate, no rank certificate."
    );
    for (name, data, mask) in [
        ("stw2", holdout, false),
        ("stw3", fresh, false),
        ("stw3 masked", fresh, true),
    ] {
        let withheld = |t| mask && MASK.contains(&t);
        let old = replay(data.iter().copied(), withheld, |_, _| {})?;
        let (s, b) = trial(data.iter().copied(), withheld, tol, |_, _| {})?;
        let print = |arm: &str, issued: usize, targets: usize, covered: usize, error: f64| {
            let mean = if covered == 0 {
                "—".to_owned()
            } else {
                format!("{:.3}", error / covered as f64)
            };
            println!(
                "{name} {arm}: issued {issued}/{targets}, filled {covered}/{targets}, {mean} mm L1/filled marker"
            );
        };
        for (i, arm) in ARMS.iter().enumerate() {
            let a = old.scores.each_ref().map(|g| &g[i]);
            print(
                arm,
                a.iter().map(|s| s.forecasts).sum(),
                a.iter().map(|s| s.targets).sum(),
                a.iter().map(|s| s.filled).sum(),
                a.iter().map(|s| s.filled_mm).sum(),
            );
        }
        for (arm, s) in [
            "bounded flat",
            "bounded distal",
            "exact selector / bounded fits",
            "error selector / bounded fits",
        ]
        .into_iter()
        .zip(s)
        {
            print(arm, s.forecasts, s.targets, s.filled, s.filled_mm);
        }
        println!(
            "{name}: flat/distal coordinate-fit probes {:?} (max four each per tick), distal observed headings {} projections {} forecast attachments {}; either selector adds {} paired settlements and retains both histories.",
            b.probes, b.headings, b.projections, b.lifts, b.comparisons
        );
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::super::tests::translation;
    use super::*;

    #[test]
    fn bounded_transition_tracks_translation_but_a_gap_breaks_the_fit() {
        let h = [0, 2, 4].map(|x| [Some(point([x, 2 * x])); 4]);
        assert_eq!(
            transition(&h, 0., &mut 0).unwrap(),
            [Some(point([6, 12])); 4]
        );
        let mut noisy = h;
        noisy[2][0] = Some(point([4, 9]));
        assert_eq!(transition(&noisy, 0., &mut 0).unwrap()[0], None);
        assert!(transition(&noisy, 1., &mut 0).unwrap()[0].is_some());
        noisy[1][0] = None;
        assert_eq!(transition(&noisy, 100., &mut 0).unwrap()[0], None);
    }
    #[test]
    fn masked_fork_cannot_rewrite_current_issue() {
        let mut prior = Vec::new();
        let mut changed = Vec::new();
        trial(translation(), |_| false, 1., |_, p| prior.push(p)).unwrap();
        trial(
            translation().enumerate().map(|(i, p)| {
                if i >= 49 {
                    [Some(point([123, 9])); 4]
                } else {
                    p
                }
            }),
            |i| i >= 49,
            1.,
            |_, p| changed.push(p),
        )
        .unwrap();
        assert!(prior[49][0].iter().all(Option::is_some));
        assert_eq!(prior[..50], changed[..50]);
    }
}
