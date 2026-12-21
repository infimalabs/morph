use super::*;

pub(super) fn chart(scene: &mut Scene, layout: &Layout, deal: &Deal, outer: f64) {
    let Deal {
        source,
        count,
        disk,
        rays,
        ..
    } = *deal;
    let Layout {
        route,
        chart,
        aligned,
        strengths,
        ..
    } = layout;
    let Call { path, dot, .. } = source.call(rays);
    let _ = match layout.lab.bends {
        Bends::Mirrors => writeln!(
            scene.summary,
            "{count} × {path}{dot} on two-mirror disk · a {:.3}, b {:.3} · centred mass r^2.5 · {}",
            strengths[0],
            strengths[1],
            path!(experimental::bend::MirrorDisk => shares)
        ),
        Bends::Cantor => {
            let reach = outer / 4.0;
            let (centres, estimate) = spacing::dimension(&scene.points, reach as f32);
            let read = match estimate {
                Some(read) => format!("{read:.2}"),
                None => "—".to_string(),
            };
            writeln!(
                scene.summary,
                "{count} × {path}{dot} on Cantor shells · dimension 2½ by construction · estimate {read} from {centres} centres at distances {reach} and {} · {}",
                reach / 4.0,
                path!(experimental::bend => cantor)
            )
        }
        Bends::Stay if disk => writeln!(
            scene.summary,
            "{count} × {path}{dot} · fixed disk · complex reading places dots · real reading orders them"
        ),
        Bends::Stay => writeln!(
            scene.summary,
            "{count} × {path}{dot} on {} · {of_path}",
            chart.name(),
            of_path = path!(experimental::bend::Form => of)
        ),
        Bends::Straight(_) | Bends::Together(_) => writeln!(
            scene.summary,
            "{count} × {path}{dot} {}, {} → {}",
            if *aligned { "Straight" } else { "One sweep" },
            chart_name(route.from()),
            chart_name(route.to()),
        ),
        Bends::Via(pathway) => {
            let method = if *aligned { "Straight" } else { "One sweep" };
            let _ = write!(
                scene.summary,
                "{count} × {path}{dot} {method}: {}",
                chart.name()
            );
            for stop in pathway.ends() {
                let _ = write!(scene.summary, " → {}", stop.name());
            }
            writeln!(scene.summary)
        }
    };
}

pub(super) fn transport(
    scene: &mut Scene,
    layout: &Layout,
    deal: &Deal,
    transform: &Transform,
    stands: Option<bend::Chart>,
) -> Result<(), Refusal> {
    let Transform {
        chain, strength, ..
    } = transform;
    if !deal.disk {
        let named = stands
            .filter(|_| layout.mirrors.is_none())
            .and_then(|chart| Some((chart_name(chart), inputs(chart)?)));
        if let Some((chart, [first, second])) = named {
            let [turn, other] = if transform.width == 1 {
                ["turn", "order"]
            } else if deal.pair.is_some() || deal.stepped.is_some() {
                ["first turn", "second turn"]
            } else {
                ["turn", "height"]
            };
            let _ = writeln!(
                scene.summary,
                "{chart} inputs · {first}: {turn} · {second}: {other}"
            );
        }
        let runs: Vec<String> = chain
            .runs()
            .iter()
            .map(|run| {
                let side = if run.reflected { "reflected " } else { "" };
                format!("{side}g {:.4}", run.whole.factor().unwrap_or(f64::NAN))
            })
            .collect();
        let part = match chain.runs() {
            [run] => format!(" · g^t {:.4}", run.part.factor().unwrap_or(f64::NAN)),
            _ => String::new(),
        };
        let runs = if runs.is_empty() {
            "no steps".to_owned()
        } else {
            runs.join(" then ")
        };
        let _ = writeln!(
            scene.summary,
            "transport: {chain_path} of {runs} · t {:.3}{part}, {shape_path} {:?}",
            layout.lab.elapsed(),
            chain.shape().ok_or(Refusal::Steps)?,
            chain_path = path!(cut::Chain),
            shape_path = path!(cut::Shape)
        );
    }
    if *strength != 0.0 {
        let _ = writeln!(
            scene.summary,
            "warp {strength:.4} = 2t − 1 · {projective_warp_path} (1 + w, 1 − w) turn(u): \
             ¼ → {:.4}, ½ → {:.4}, ¾ → {:.4}",
            transform.warped(0.25),
            transform.warped(0.5),
            transform.warped(0.75),
            projective_warp_path = path!(experimental::arc::ProjectiveWarp)
        );
    }
    Ok(())
}

pub(super) fn bends(scene: &mut Scene, layout: &Layout, transform: &Transform) {
    let Layout {
        route,
        frame,
        leg,
        amount,
        ..
    } = layout;
    let share = layout.lab.share.clamp(0.0, 1.0);
    let bends = layout.lab.bends;
    if matches!(
        bends,
        Bends::Straight(_) | Bends::Together(_) | Bends::Via(_)
    ) {
        if let Bends::Via(path) = bends {
            let _ = write!(
                scene.material,
                "Leg {}/{} · {} → {} · {amount:.3} · ",
                leg + 1,
                path.ends().len(),
                chart_name(route.from()),
                chart_name(route.to())
            );
        }
        frame.describe(&mut scene.material, route);
        if transform.strength.abs() == 1. {
            scene.material.push_str(" · first turn collapsed");
        } else if transform.strength != 0. || !transform.chain.is_identity() {
            scene.material.push_str(" · inputs remapped");
        }
        let _ = writeln!(scene.summary, "Progress {share:.3} · {}", scene.material);
    }
}

pub(super) struct Color {
    pub(super) spin: spin::Sums,
    pub(super) cells: usize,
    pub(super) winding: Winding,
    pub(super) stands: Option<bend::Chart>,
    pub(super) rays: bool,
    pub(super) golden: bool,
}

pub(super) fn paint(
    scene: &mut Scene,
    params: &Params,
    layout: &Layout,
    transform: &Transform,
    color: Color,
) {
    let Params { count, total, .. } = *params;
    let Color {
        spin,
        cells,
        winding,
        stands,
        rays,
        golden,
    } = color;
    let factor = winding.factor();
    let key = if winding.is_golden() {
        path!([turn::golden], "(t)").to_string()
    } else if factor == 1.0 {
        "t".to_string()
    } else if factor < 1e4 {
        format!("t × {factor:.3} mod 1")
    } else {
        format!("t × {factor:.3e} mod 1")
    };
    let _ = match params.lab.painted() {
        Paint::Arrival => writeln!(scene.summary, "color order"),
        Paint::Spin => {
            scene.spin = spin.read(
                count,
                layout.frame.shell_volume(),
                rays || transform.strength != 0. || !transform.chain.is_identity(),
            );
            if let Some(reading) = &scene.spin {
                let _ = write!(scene.material, " · {reading}");
                writeln!(scene.summary, "color spin · {reading}")
            } else {
                writeln!(scene.summary, "color spin · no dots")
            }
        }
        Paint::Owner => writeln!(scene.summary, "color owner · rank({key}, {total})"),
        Paint::Pair => writeln!(scene.summary, "color pair · rank({key}, {total})"),
        Paint::Nested => {
            let depth = layout.lab.depth.clamp(1, DEEPEST as u32);
            writeln!(scene.summary, "color nested {depth} · rank({key}, {total})")
        }
        Paint::Crowded => crowded(scene, count, stands, layout.lab.shell_pair()),
    };
    if cells > 0 {
        let drift = scene.drift.widest();
        let _ = writeln!(scene.summary, "drift {drift:.3} dots");
    }
    // Raw golden turns qualify, but not the golden deal on rays.
    if golden
        && transform.chain.is_identity()
        && let Some(ratio) = golden_gap_ratio(count)
    {
        let _ = writeln!(scene.summary, "gap ratio {ratio:.4}");
    }
}

fn crowded(
    scene: &mut Scene,
    count: u64,
    stands: Option<bend::Chart>,
    shell_cube: bool,
) -> core::fmt::Result {
    match scene.crowded {
        Some(marked) => writeln!(
            scene.summary,
            "color crowded · {marked} of {count} dots have another nearer than \
             {} spacings{} · {crowded_path}",
            spacing::CROWDED,
            if stands == Some(bend::Chart::Cylinder) {
                " by chord"
            } else {
                ""
            },
            crowded_path = path!(experimental::fill::crowded)
        ),
        None if shell_cube => writeln!(
            scene.summary,
            "color crowded · canonical spacing unavailable on shell addresses"
        ),
        None => writeln!(
            scene.summary,
            "color crowded · read on a resting square, cylinder, disk, sphere or ball"
        ),
    }
}
