//! Whether one prospective reply is worth its fee, as `morph::paid_read`
//! prices it.
//!
//! `paid_read::price_read` takes a table of joint losses, one row for each
//! reply and one column for each action, and returns the loss of the best
//! action now, the loss when the action may follow the reply, and whether
//! the reduction exceeds the fee. The view prices the simplest such table
//! over a grid: two worlds, a reply that names the world some share of the
//! time, and two actions, each wrong in one world. A cell carries two dots,
//! the stopping loss in front of the informed one. This module builds the tables
//! and lays the two sheets out.

use core::fmt::Write;

use morph::paid_read::{ReadValue, price_read};

use super::{Label, PALETTE, Params, Refusal, Scene, Side, push};

/// The mass a prior and a reply's quality are each counted out of.
pub const WHOLE: u32 = 128;
pub(crate) const MASS: u64 = (WHOLE as u64) * (WHOLE as u64);
/// The most a mistake may lose, and the highest fee.
pub const LOSS: u32 = 100;

/// The colors of the stopping loss, of an informed loss not worth the fee,
/// and of one `ReadValue::buy` marks.
const TINTS: [[f32; 3]; 3] = [PALETTE[9], PALETTE[0], PALETTE[2]];
/// Width factors of a stopping loss and of an informed one.
const WIDTHS: [f32; 2] = [0.6, 1.3];
/// How far outside the box a label sits.
const MARGIN: f32 = 0.08;

/// The paid read view's settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paid {
    /// The loss of acting for world 0 in world 1, `1..=LOSS`.
    pub miss: u32,
    /// The loss of acting for world 1 in world 0, `1..=LOSS`.
    pub alarm: u32,
    /// The fee of the reply, in the same units, `0..=LOSS`.
    pub fee: u32,
}

impl Default for Paid {
    fn default() -> Self {
        Self {
            miss: 100,
            alarm: 100,
            fee: 10,
        }
    }
}

impl Paid {
    /// Read the same integer quote for a single cell as for the full grid.
    pub(crate) fn quote(self, prior: u32, right: u32) -> Option<ReadValue> {
        price_read(&self.table(prior, right), MASS, u64::from(self.fee))
    }

    /// The joint losses where world 1 holds `prior` of the [`WHOLE`] mass
    /// and the reply names the world `right` times of [`WHOLE`]: a row for
    /// the reply 1 and one for the reply 0, a column for the action 0 and
    /// one for the action 1. The total mass is `WHOLE²`.
    fn table(self, prior: u32, right: u32) -> [[u64; 2]; 2] {
        let [one, zero] = [prior, WHOLE - prior].map(u64::from);
        let [right, wrong] = [right, WHOLE - right].map(u64::from);
        let [miss, alarm] = [self.miss, self.alarm].map(u64::from);
        [
            [one * right * miss, zero * wrong * alarm],
            [one * wrong * miss, zero * right * alarm],
        ]
    }
}

impl Scene {
    #[inline(never)]
    pub(super) fn paid(&mut self, params: &Params) -> Result<(), Refusal> {
        let paid = params.paid;
        if !((1..=LOSS).contains(&paid.miss)
            && (1..=LOSS).contains(&paid.alarm)
            && paid.fee <= LOSS)
        {
            return Err(Refusal::Paid);
        }
        let mass = MASS;
        // Priors 0 to WHOLE across; replies right half the time, which say
        // nothing, to every time, up.
        let (priors, rights) = (u64::from(WHOLE) + 1, u64::from(WHOLE / 2) + 1);
        let cell = |i: u64| ((i % priors) as u32, (i / priors) as u32 + WHOLE / 2);

        let Self {
            watch,
            points,
            sizes,
            ..
        } = self;
        let mut values = Vec::with_capacity((priors * rights) as usize);
        watch.chunked(
            priors * rights,
            |i| {
                let (prior, right) = cell(i);
                paid.quote(prior, right)
            },
            |_, value| {
                values.push(value.ok_or(Refusal::Paid)?);
                Ok(())
            },
        )?;
        // The depth is drawn to fill: the largest stopping loss reaches the
        // near face.
        let peak = values.iter().map(|value| value.stop).max().unwrap_or(0);
        if peak == 0 {
            return Err(Refusal::Paid);
        }
        let near = |loss: u64| (loss as f64 / peak as f64) as f32;
        let mut bought = 0_u32;
        // The largest reduction, and the first cell that has it.
        let mut most = (0_u64, 0_u64);
        self.first_buy.resize(priors as usize, None);
        for (
            i,
            &ReadValue {
                stop,
                informed,
                buy,
            },
        ) in (0..).zip(&values)
        {
            let (prior, right) = cell(i);
            if buy {
                self.first_buy[prior as usize].get_or_insert(right as u8);
            }
            let across = (2.0 * f64::from(prior) / f64::from(WHOLE) - 1.0) as f32;
            let up = (f64::from(right - WHOLE / 2) / f64::from(WHOLE / 2) - 0.5) as f32;
            push(points, across, up, near(stop), TINTS[0]);
            push(
                points,
                across,
                up,
                near(informed),
                TINTS[1 + usize::from(buy)],
            );
            sizes.extend(WIDTHS);
            bought += u32::from(buy);
            if stop - informed > most.0 {
                most = (stop - informed, i);
            }
        }

        // The two front axes leave one corner, named once for both; the
        // loss, which the front looks along, is named at the far corner.
        // Each name starts or ends at the box's edge, under or over it, so
        // none needs room beside the box.
        let (low, high) = (-0.5 - MARGIN, 0.5 + MARGIN);
        let loss = |numerator: u64| numerator as f64 / mass as f64;
        self.labels.extend(
            [
                ([-1.0, low, 0.0], format!("prior 0, correct {}", WHOLE / 2)),
                ([1.0, low, 0.0], format!("prior {WHOLE}")),
                ([-1.0, high, 0.0], format!("correct {WHOLE}")),
                (
                    [1.0, high, 1.0],
                    format!("depth: loss 0 to {:.2}", loss(peak)),
                ),
            ]
            .into_iter()
            .map(|(at, text)| Label {
                at,
                text,
                side: if at[0] < 0.0 { Side::Right } else { Side::Left },
            }),
        );
        self.bounds = [-1.0, -0.5, 0.0, 1.0, 0.5, 1.0];

        let (prior, right) = cell(most.1);
        let Paid { miss, alarm, fee } = paid;
        self.summary.clear();
        let _ = write!(
            self.summary,
            "{price_read_path} of {} tables · two worlds, two replies, two actions · mass \
             {mass}\n\
             across: world 1's prior, 0 to {WHOLE} of {WHOLE} · up: the reply names the world \
             {} to {WHOLE} times of {WHOLE} · depth: expected loss, {read_value_path} field stop before \
             {read_value_path} field informed\n\
             loss {miss} for action 0 in world 1 · {alarm} for action 1 in world 0 · fee {fee}\n\
             green: {read_value_path} field buy, {bought} tables · the largest reduction {:.2}, at prior \
             {prior}, correct {right}",
            values.len(),
            WHOLE / 2,
            loss(most.0),
            price_read_path = path!(paid_read::price_read),
            read_value_path = path!(paid_read::ReadValue)
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::params;
    use super::super::{STRIDE, View};
    use super::*;

    fn build(paid: Paid) -> Result<Scene, Refusal> {
        let mut scene = Scene::default();
        let mut params = params(View::Paid);
        params.paid = paid;
        scene.build(&params).map(|()| scene)
    }

    #[test]
    fn each_pair_of_dots_is_the_library_price_of_its_table() {
        let paid = Paid {
            miss: 60,
            alarm: 20,
            fee: 3,
        };
        let scene = build(paid).unwrap();
        let (priors, rights) = (WHOLE as usize + 1, WHOLE as usize / 2 + 1);
        assert_eq!(scene.points.len() / STRIDE, 2 * priors * rights);
        // The largest stopping loss is where the two actions' losses meet:
        // 60 p = 20 (1 − p) at a prior of 32 of 128, a loss of 15.
        let peak = 15 * MASS;
        let mut bought = 0;
        for cell in 0..priors * rights {
            let (prior, right) = ((cell % priors) as u32, (cell / priors) as u32 + WHOLE / 2);
            let value = price_read(&paid.table(prior, right), MASS, 3).unwrap();
            let pair = &scene.points[2 * cell * STRIDE..][..2 * STRIDE];
            let near = |loss: u64| (loss as f64 / peak as f64) as f32;
            assert_eq!(
                [pair[2], pair[STRIDE + 2]],
                [near(value.stop), near(value.informed)]
            );
            assert_eq!(pair[0], pair[STRIDE]);
            assert_eq!(pair[1], pair[STRIDE + 1]);
            assert_eq!(pair[3..6], TINTS[0]);
            assert_eq!(pair[STRIDE + 3..], TINTS[1 + usize::from(value.buy)]);
            bought += u32::from(value.buy);
            // A reply right half the time says nothing; one always right
            // leaves no loss.
            if right == WHOLE / 2 {
                assert_eq!((value.informed, value.buy), (value.stop, false));
            }
            if right == WHOLE {
                assert_eq!(value.informed, 0);
            }
        }
        assert!(bought > 0);
        assert!(scene.summary.contains(&format!(
            "green: paid_read::ReadValue field buy, {bought} tables · "
        )));
        assert!(
            scene
                .summary
                .ends_with("the largest reduction 15.00, at prior 32, correct 128")
        );
        assert_eq!(scene.labels[3].text, "depth: loss 0 to 15.00");
    }

    #[test]
    fn first_worthwhile_reply_changes_with_the_prior_and_the_cost_of_an_alarm() {
        for paid in [
            Paid::default(),
            Paid {
                miss: 60,
                alarm: 20,
                fee: 3,
            },
        ] {
            let scene = build(paid).unwrap();
            for prior in 0..=WHOLE {
                let first = scene.first_buy[prior as usize];
                let miss = prior * paid.miss;
                let alarm = (WHOLE - prior) * paid.alarm;
                for right in WHOLE / 2..=WHOLE {
                    // If the reply changes the action, the two errors are
                    // precisely the cases in which it named the wrong world.
                    let now = WHOLE * miss.min(alarm);
                    let read = (WHOLE - right) * (miss + alarm) + paid.fee * WHOLE * WHOLE;
                    assert_eq!(first.is_some_and(|r| u32::from(r) <= right), read < now);
                }
            }
        }
    }

    #[test]
    fn no_table_is_bought_at_a_fee_no_reduction_exceeds() {
        // Unit-for-unit losses of 100 reduce by 50 at most, at an even prior
        // and a reply always right; the library buys only above the fee.
        let even = |fee| Paid {
            miss: 100,
            alarm: 100,
            fee,
        };
        let scene = build(even(50)).unwrap();
        assert!(scene.summary.contains(
            "green: paid_read::ReadValue field buy, 0 tables · the largest reduction 50.00, at prior 64, \
             correct 128"
        ));
        let green = |scene: &Scene| {
            scene
                .points
                .chunks_exact(STRIDE)
                .filter(|dot| dot[3..] == TINTS[2])
                .count()
        };
        assert_eq!(green(&scene), 0);
        let scene = build(even(49)).unwrap();
        assert!(green(&scene) > 0);
        // Free replies are bought wherever they reduce the loss at all:
        // nowhere at a sure prior or a reply that says nothing.
        let scene = build(even(0)).unwrap();
        let (priors, rights) = (WHOLE as usize + 1, WHOLE as usize / 2 + 1);
        assert!(green(&scene) <= (priors - 2) * (rights - 1));
    }

    #[test]
    fn losses_and_fees_outside_the_controls_build_nothing() {
        for (miss, alarm, fee) in [(0, 1, 0), (1, 0, 0), (101, 1, 0), (1, 101, 0), (1, 1, 101)] {
            let paid = Paid { miss, alarm, fee };
            assert_eq!(build(paid).err(), Some(Refusal::Paid), "{paid:?}");
        }
    }
}
