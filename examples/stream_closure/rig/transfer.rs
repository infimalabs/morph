//! A supplied attachment and coordinate calibration do not supply a child's dynamics.
use super::{AXES, Math, Mode, Point, Runner, attach, distance, int, point, relative};
const FIRST: u64 = 12;
const END: u64 = 36;
fn h([x, y]: Point) -> Point {
    [y, x]
} // known frame calibration, self-inverse
#[derive(Default, Debug)]
struct Bill {
    issued: usize,
    fallback: usize,
    loss: i128,
}
impl Bill {
    fn settle(
        &mut self,
        guess: Option<[Point; 2]>,
        last: [Point; 2],
        actual: [Point; 2],
    ) -> Math<()> {
        self.issued += usize::from(guess.is_some());
        self.fallback += usize::from(guess.is_none());
        self.loss += distance(guess.unwrap_or(last), actual)?.parts().0;
        Ok(())
    }
}
#[derive(Default)]
struct ResultRow {
    early: [Bill; 2],
    full: [Bill; 2],
    revoked: Option<u64>,
    applications: usize,
    fits: [usize; 2],
    independent_updates: usize,
    attachment_misses: usize,
}
fn replay(reverse: bool) -> Math<ResultRow> {
    let root = point([0, 0]);
    let mut parent = Runner::new(Mode::Unsplit);
    let mut child = Runner::new(Mode::Unsplit);
    let mut prev_local = None;
    let mut prev_world = None;
    let mut row = ResultRow::default();
    for t in 0..END {
        let (pi, ci) = (parent.issue()?, child.issue()?);
        let own = ci.primary.map(|f| f.read);
        let trial = match (row.revoked, parent.active, prev_local) {
            (None, Some(m), Some(u)) => {
                row.applications += 1;
                m.predict(h(u))?.map(h)
            }
            _ => None,
        };
        let v = pi.primary.map(|f| f.read).filter(|v| AXES.contains(v));
        let recompose = |u: Option<Point>| -> Math<Option<[Point; 2]>> {
            u.zip(v)
                .map(|(u, v)| attach(v, v, u).map(|p| [v, p]))
                .transpose()
        };
        let guesses = [recompose(trial.or(own))?, recompose(own)?];
        // No child measurement or choice of time direction reaches the forecasts above.
        let actual_v = AXES[(t % 4) as usize];
        parent.receive(pi, t, actual_v)?;
        if t < FIRST {
            continue;
        }
        let age = t - FIRST;
        let phase = if reverse { (4 - age % 4) % 4 } else { age % 4 };
        let actual_u = h(AXES[phase as usize]);
        let actual = [actual_v, attach(actual_v, actual_v, actual_u)?];
        if let Some(last) = prev_world {
            for (i, guess) in guesses.into_iter().enumerate() {
                row.full[i].settle(guess, last, actual)?;
                if age <= 4 {
                    row.early[i].settle(guess, last, actual)?;
                }
            }
            row.attachment_misses += usize::from(v != Some(actual_v));
        }
        let measured = relative(actual[1], actual[0], actual_v)?;
        if trial.is_some_and(|p| p != measured) {
            row.revoked = Some(t);
        }
        child.receive(ci, t, measured)?;
        prev_local = Some(measured);
        prev_world = Some(actual);
        debug_assert_eq!(relative(actual[0], root, actual_v)?, [int(1), int(0)]);
    }
    row.fits = [parent.account.suffix_fits, child.account.suffix_fits];
    row.independent_updates = child.account.transition_multiply_adds;
    Ok(row)
}
pub(super) fn run() -> Math<()> {
    for reverse in [false, true] {
        let r = replay(reverse)?;
        println!(
            "{}: transported+independent vs independent early={:?}, full={:?}; both pay parent/child fits={:?} and child transition operations={}; sharing adds {} model applications and two calibrated swaps per application, revoked={:?}, hinge misses={}",
            if reverse {
                "same orbit, reverse evolution"
            } else {
                "shared conjugate law"
            },
            r.early,
            r.full,
            r.fits,
            r.independent_updates,
            r.applications,
            r.revoked,
            r.attachment_misses
        );
    }
    Ok(())
}
#[test]
fn orbit_geometry_does_not_license_a_transported_transition() -> Math<()> {
    let yes = replay(false)?;
    let no = replay(true)?;
    assert_eq!(yes.revoked, None);
    assert!(yes.early[0].issued > yes.early[1].issued && yes.early[0].loss < yes.early[1].loss);
    assert_eq!(no.revoked, Some(FIRST + 1));
    assert_eq!(no.attachment_misses, 0);
    assert_eq!(no.applications, 1);
    Ok(())
}
