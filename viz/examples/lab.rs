//! Replay one address, probe checkpoint or pair of turns per line.
//! See viz/docs/sources.md for the wire format.
use morph_viz::link;
use morph_viz::scene::detector::Detector;
use morph_viz::scene::tree::{Third, Tree};
use morph_viz::scene::{Bends, Chart, Lab, Paint, Params, STRIDE, Scene, Source};
use std::io::{self, BufRead, BufWriter, Write};
use std::process::ExitCode;

/// What each line of input is.
#[derive(Clone, Copy)]
enum Form {
    /// A Lab fragment.
    Address,
    /// A built-in Stream feed, stopped after a given number of samples.
    Stream,
    /// A chart, a count and two whole steps.
    Steps,
    /// Elapsed ticks and the local side bit for key 1/3.
    Probe,
}

/// The chart and the two steps a line of the steps form gave.
type Pair = (Chart, [u64; 2]);

#[derive(Clone, Copy, Default)]
struct Output {
    centres: bool,
    arrivals: bool,
}

enum Reading {
    Tree(Tree),
    Probe(Probe),
    Picture {
        pair: Option<Pair>,
        distances: Option<[f64; 2]>,
        detector: Option<Detector>,
        sample: Option<link::Sample>,
    },
}

fn main() -> io::Result<ExitCode> {
    let mut steps = false;
    let mut output = Output::default();
    let mut stream = false;
    let mut probe = false;
    for arg in std::env::args_os().skip(1) {
        let flag = match arg.to_str() {
            Some("--steps") => Some(&mut steps),
            Some("--probe") => Some(&mut probe),
            Some("--stream") => Some(&mut stream),
            Some("--centres") => Some(&mut output.centres),
            Some("--arrivals") => Some(&mut output.arrivals),
            _ => None,
        };
        // Each flag at most once.
        if flag.is_none_or(|flag| std::mem::replace(flag, true))
            || (stream && (steps || output.arrivals))
            || (probe && (stream || steps || output.arrivals || output.centres))
        {
            eprintln!(
                "usage: lab [--probe | [--stream | [--steps] [--arrivals]] [--centres]] < lines"
            );
            return Ok(ExitCode::FAILURE);
        }
    }
    let form = if stream {
        Form::Stream
    } else if steps {
        Form::Steps
    } else if probe {
        Form::Probe
    } else {
        Form::Address
    };
    let mut out = BufWriter::new(io::stdout().lock());
    run(io::stdin().lock(), &mut out, form, output)
}

fn run(
    mut input: impl BufRead,
    out: &mut impl Write,
    form: Form,
    output: Output,
) -> io::Result<ExitCode> {
    let mut exit = ExitCode::SUCCESS;
    let mut line = Vec::new();
    let mut scene = Scene::default();
    while input.read_until(b'\n', &mut line)? != 0 {
        if line.last() == Some(&b'\n') {
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
        }
        match open(&line, form, &mut scene) {
            Ok(Reading::Tree(tree)) => write_tree(out, &tree)?,
            Ok(Reading::Probe(probe)) => {
                out.write_all(b"{")?;
                probe.write_fields(out)?;
                writeln!(out, "}}")?;
            }
            Ok(Reading::Picture {
                pair,
                distances,
                detector,
                sample,
            }) => picture(out, &scene, pair, distances, detector, sample, output)?,
            Err(message) => {
                exit = ExitCode::FAILURE;
                out.write_all(b"{\"error\":")?;
                string(out, &message)?;
                writeln!(out, "}}")?;
            }
        }
        // A caller may wait for this answer before sending the next line.
        out.flush()?;
        line.clear();
    }
    Ok(exit)
}

fn open(line: &[u8], form: Form, scene: &mut Scene) -> Result<Reading, String> {
    let (params, pair, detector, sample) = match form {
        Form::Address => {
            let fragment = str::from_utf8(line).map_err(|_| "address is not UTF-8")?;
            if let Some(tree) = link::tree(fragment)? {
                return Ok(Reading::Tree(tree));
            }
            let (params, detector, sample) = link::lab(fragment)?;
            (params, None, detector, sample)
        }
        Form::Stream => {
            let fragment = str::from_utf8(line).map_err(|_| "address is not UTF-8")?;
            link::stream(fragment, scene)?;
            return Ok(Reading::Picture {
                pair: None,
                distances: None,
                detector: None,
                sample: None,
            });
        }
        Form::Probe => {
            let text = str::from_utf8(line).map_err(|_| "line is not UTF-8")?;
            let mut fields = text.split_ascii_whitespace();
            let (Some(t), Some(bit @ ("0" | "1")), None) =
                (fields.next(), fields.next(), fields.next())
            else {
                return Err("expected a tick and a bit (0 or 1)".into());
            };
            let tick = whole(t)
                .and_then(|n| usize::try_from(n).ok())
                .ok_or("invalid tick")?;
            let key = Third::resume(tick, bit == "1").ok_or("unreachable checkpoint")?;
            return Ok(Reading::Probe(
                Probe::new(tick, key).ok_or("next tick overflows")?,
            ));
        }
        Form::Steps => {
            let (params, pair) = stepped(str::from_utf8(line).map_err(|_| "line is not UTF-8")?)?;
            (params, Some(pair), None, None)
        }
    };
    scene.build(&params).map_err(|e| e.to_string())?;
    let distances = scene.measure_spacing();
    if let Some(line) = scene.spacing_line().map(|s| s.to_string()) {
        if distances.is_none() {
            return Err(line);
        }
        scene.summary.push_str(&line);
        scene.summary.push('\n');
    }
    Ok(Reading::Picture {
        pair,
        distances,
        detector,
        sample,
    })
}

fn whole(text: &str) -> Option<u64> {
    text.bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| text.parse().ok())
        .flatten()
}

/// A pair of turns no address names: `square` or `cylinder`, the count,
/// then two whole steps on the 2⁶⁴ circle, in decimal. The rest is the
/// Lab as `#` opens it, at rest, with Crowded read.
fn stepped(line: &str) -> Result<(Params, Pair), String> {
    let mut fields = line.split_ascii_whitespace();
    let mut next = || fields.next();
    let (Some(chart), Some(count), Some(first), Some(second), None) =
        (next(), next(), next(), next(), next())
    else {
        return Err("expected a chart, a count and two steps".into());
    };
    let chart = match chart {
        "square" => Chart::Square,
        "cylinder" => Chart::Cylinder,
        _ => return Err("chart: expected square or cylinder".into()),
    };
    let count = whole(count)
        .filter(|count| link::DOTS.contains(count))
        .ok_or_else(|| {
            let (low, high) = link::DOTS.into_inner();
            format!("count: expected a whole number from {low} to {high}")
        })?;
    let step = |text| whole(text).ok_or("step: expected a whole number below 2^64");
    let steps = [step(first)?, step(second)?];
    let (mut params, _, _) = link::lab("#")?;
    params.count = count;
    params.lab = Lab {
        source: Source::Steps(steps),
        chart,
        bends: Bends::Stay,
        paint: Paint::Crowded,
        ..params.lab
    };
    Ok((params, (chart, steps)))
}

struct Probe {
    tick: usize,
    bit: usize,
    short: [usize; 2],
    long: [usize; 2],
}

impl Probe {
    fn new(tick: usize, cursor: Third) -> Option<Self> {
        let next = |rule| {
            let mut key = cursor;
            let delay = key.split(rule)?;
            Some([tick.checked_add(delay)?, usize::from(key.above_third())])
        };
        Some(Self {
            tick,
            bit: usize::from(cursor.above_third()),
            short: next('S')?,
            long: next('L')?,
        })
    }

    fn write_fields(&self, out: &mut impl Write) -> io::Result<()> {
        write!(
            out,
            "\"probe_tick\":{},\"above_third\":{},\"S\":{:?},\"L\":{:?}",
            self.tick, self.bit, self.short, self.long
        )
    }
}

fn write_tree(out: &mut impl Write, tree: &Tree) -> io::Result<()> {
    let probe = tree.probe();
    out.write_all(br#"{"experiment":"tree","tree":""#)?;
    for n in tree.nodes() {
        write!(out, "{}", n.branch)?;
    }
    write!(
        out,
        "\",\"counts\":{:?},\"value\":{:?},\"parity\":{},\"probe\":{probe},",
        tree.counts(),
        tree.value().0,
        tree.parity(),
    )?;
    Probe::new(tree.nodes()[probe].tick, tree.probe_cursor())
        .expect("tree depth is bounded")
        .write_fields(out)?;
    out.write_all(b",\"nodes\":[")?;
    for (i, n) in tree.nodes().iter().enumerate() {
        if i != 0 {
            out.write_all(b",")?;
        }
        write!(
            out,
            "{{\"branch\":\"{}\",\"depth\":{},\"tick\":{},\"first\":{},\"end\":{}}}",
            n.branch, n.depth, n.tick, n.first, n.end,
        )?;
    }
    writeln!(out, "]}}")
}

fn picture(
    out: &mut impl Write,
    scene: &Scene,
    pair: Option<Pair>,
    distances: Option<[f64; 2]>,
    detector: Option<Detector>,
    sample: Option<link::Sample>,
    output: Output,
) -> io::Result<()> {
    let dots = scene.points.chunks_exact(STRIDE);
    out.write_all(b"{")?;
    if let Some((chart, [first, second])) = pair {
        let chart = chart.name();
        write!(
            out,
            "\"chart\":\"{chart}\",\"steps\":[\"{first}\",\"{second}\"],"
        )?;
    }
    write!(out, "\"count\":{},\"summary\":", dots.len())?;
    string(out, &scene.summary)?;
    if let Some(sample) = sample {
        write_sample(out, sample)?;
    }
    write_arrivals(out, scene, pair.is_some(), output.arrivals)?;
    write_spacing(out, scene, distances)?;
    write_spin(out, scene)?;
    if let Some(detector) = detector {
        write_detector(out, scene, detector)?;
    }
    if output.centres {
        write_centres(out, dots)?;
    }
    writeln!(out, "}}")
}

fn write_sample(out: &mut impl Write, s: link::Sample) -> io::Result<()> {
    write!(
        out,
        ",\"sample\":{{\"elapsed_ms\":{},\"direction\":{},\"stages\":{},\"progress\":{},\"rate\":{},\"selector\":\"{}\",\"turn\":",
        s.elapsed_ms, s.direction, s.stages, s.progress, s.rate, s.selector,
    )?;
    match s.turn {
        Some(mode) => string(out, mode)?,
        None => out.write_all(b"null")?,
    }
    out.write_all(b"}")
}

fn write_arrivals(
    out: &mut impl Write,
    scene: &Scene,
    pair: bool,
    arrivals: bool,
) -> io::Result<()> {
    if arrivals && scene.crowded.is_none() {
        out.write_all(b",\"arrivals\":null")?;
    } else if pair || arrivals {
        out.write_all(b",\"arrivals\":[")?;
        for (n, index) in scene.crowded_arrivals().enumerate() {
            if n != 0 {
                out.write_all(b",")?;
            }
            write!(out, "{index}")?;
        }
        out.write_all(b"]")?;
    }
    Ok(())
}

fn write_spacing(
    out: &mut impl Write,
    scene: &Scene,
    distances: Option<[f64; 2]>,
) -> io::Result<()> {
    match distances {
        Some([pair, hole]) => write!(out, ",\"pair\":{pair:?},\"hole\":{hole:?}")?,
        None => out.write_all(b",\"pair\":null,\"hole\":null")?,
    }
    match scene.crowded {
        Some(n) => write!(out, ",\"crowded\":{n}"),
        None => out.write_all(b",\"crowded\":null"),
    }
}

fn write_spin(out: &mut impl Write, scene: &Scene) -> io::Result<()> {
    if let Some(spin) = &scene.spin {
        write!(
            out,
            ",\"spin\":{{\"mean_z\":{},\"mean_y\":{}",
            spin.mean_z, spin.mean_y
        )?;
        for (name, value) in [("volume", spin.volume), ("inertia_z", spin.inertia_z)] {
            match value {
                Some(x) => write!(out, ",\"{name}\":{x}")?,
                None => write!(out, ",\"{name}\":null")?,
            }
        }
        out.write_all(b"}")?;
    }
    Ok(())
}

fn write_detector(out: &mut impl Write, scene: &Scene, detector: Detector) -> io::Result<()> {
    let counts = detector.measure(scene);
    write!(
        out,
        ",\"detector\":{{\"radial\":{},\"projected\":{},\"wide\":{},\"narrow\":{},\"ratio\":",
        counts.radial,
        counts.projected(),
        counts.wide,
        counts.narrow
    )?;
    match counts.ratio() {
        Some(ratio) => write!(out, "{ratio}")?,
        None => out.write_all(b"null")?,
    }
    write!(out, ",\"disk\":{}}}", detector.disk_ratio())
}

fn write_centres<'a>(
    out: &mut impl Write,
    dots: impl Iterator<Item = &'a [f32]>,
) -> io::Result<()> {
    out.write_all(b",\"centres\":[")?;
    for (i, dot) in dots.enumerate() {
        if i != 0 {
            out.write_all(b",")?;
        }
        write!(out, "[{:?},{:?},{:?}]", dot[0], dot[1], dot[2])?;
    }
    out.write_all(b"]")
}

// Write whole UTF-8 runs; only ASCII controls, quotes and backslashes
// need escaping, including in rejected user-supplied control names.
fn string(out: &mut impl Write, text: &str) -> io::Result<()> {
    out.write_all(b"\"")?;
    let bytes = text.as_bytes();
    let mut start = 0;
    for (i, &byte) in bytes.iter().enumerate() {
        if matches!(byte, b'"' | b'\\' | 0..=31) {
            out.write_all(&bytes[start..i])?;
            match byte {
                b'"' | b'\\' => out.write_all(&[b'\\', byte])?,
                b'\n' => out.write_all(b"\\n")?,
                _ => write!(out, "\\u{byte:04x}")?,
            }
            start = i + 1;
        }
    }
    out.write_all(&bytes[start..])?;
    out.write_all(b"\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_ticks_and_ownership_survive_address_replay() {
        let input = "#experiment=tree\n\
                     tree=SS...&experiment=tree&pose=iso&tree-fold=100&ortho=0\n\
                     experiment=tree&tree=LS.\n\
                     experiment=tree&tree=LS%2E..&tree=.\n\
                     experiment=tree&tree-fold=101\n\
                     experiment=tree&tree=%x\n\
                     experiment=tree&dots=64\n\
                     dots=16";
        let (out, exit) = answer(input, Form::Address, false);
        assert_eq!(exit, ExitCode::FAILURE);
        let rows: Vec<_> = out.lines().collect();
        assert!(rows[0].contains("\"counts\":[0, 0, 0, 0, 1, 2, 1]"));
        for (i, tick) in [(1, 5), (3, 3)] {
            assert!(rows[i].contains("\"counts\":[0, 0, 0, 1, 1, 1]"));
            assert!(rows[i].contains(&format!("\"probe_tick\":{tick}")));
        }
        for i in [2, 4, 5, 6] {
            assert!(rows[i].starts_with("{\"error\":"));
        }
        assert!(rows[7].contains("\"count\":16"));
    }

    #[test]
    fn resume_at_the_same_tick_and_choose_either_child_split() {
        for (word, bit, s, l) in [
            ("SLL....", 0, [10, 0], [9, 0]),
            ("SLS.S....", 1, [11, 1], [13, 0]),
        ] {
            let (tree, exit) = answer(
                &format!("experiment=tree&tree={word}"),
                Form::Address,
                false,
            );
            assert_eq!(exit, ExitCode::SUCCESS);
            let (checkpoint, exit) = answer(&format!("8 {bit}"), Form::Probe, false);
            assert_eq!(exit, ExitCode::SUCCESS);
            let fields = format!("\"probe_tick\":8,\"above_third\":{bit},\"S\":{s:?},\"L\":{l:?}");
            assert!(tree.contains(&fields));
            assert!(checkpoint.contains(&fields));
            let index = Tree::parse(word).unwrap().probe();
            for (rule, [tick, side]) in [('S', s), ('L', l)] {
                let mut expanded = word.to_owned();
                expanded.replace_range(index..=index, &format!("{rule}.."));
                let expanded = Tree::parse(&expanded).unwrap();
                assert_eq!(expanded.nodes()[expanded.probe()].tick, tick);
                assert_eq!(usize::from(expanded.probe_cursor().above_third()), side);
            }
        }
        let (out, status) = answer(
            "1 0\n0 1\n8 2\n8\n8 0 S\n-8 0\n18446744073709551615 1\n13 0",
            Form::Probe,
            false,
        );
        assert_eq!(status, ExitCode::FAILURE);
        let mut rows = out.lines();
        for _ in 0..7 {
            assert!(rows.next().unwrap().starts_with("{\"error\":"));
        }
        assert!(rows.next().unwrap().contains("\"S\":[15, 1],\"L\":[14, 1]"));
    }

    #[test]
    #[ignore = "read both 100,000-dot charts and their controls in release"]
    fn the_flat_rows_give_the_viewers_distances_and_marks() {
        use morph_viz::scene::{Bends, Chart, Paint, Source};
        let mut scene = Scene::default();
        let (mut control, _, _) = link::lab("#").unwrap();
        control.count = 100_000;
        control.lab.source = Source::Plastic;
        control.lab.bends = Bends::Stay;
        control.lab.paint = Paint::Crowded;
        let mut square = std::collections::BTreeSet::new();
        let output = Output {
            arrivals: true,
            centres: false,
        };
        for (chart, count) in [(Chart::Square, 53_052), (Chart::Cylinder, 53_110)] {
            control.lab.chart = chart;
            scene.build(&control).unwrap();
            let [pair, hole] = scene.measure_spacing().unwrap();
            let input = format!(
                "#source=plastic&chart={}&to=none&paint=crowded&dots=100000",
                chart.name()
            );
            let mut out = Vec::new();
            assert_eq!(
                run(input.as_bytes(), &mut out, Form::Address, output).unwrap(),
                ExitCode::SUCCESS
            );
            let line = str::from_utf8(&out).unwrap();
            assert!(arrivals(line).eq(scene.crowded_arrivals()));
            let marks: std::collections::BTreeSet<_> = arrivals(line).collect();
            assert_eq!(marks.len(), count);
            if chart == Chart::Square {
                square = marks;
            } else {
                assert!(square.is_subset(&marks));
                assert_eq!(marks.difference(&square).count(), 58);
            }
            assert!(line.contains(&scene.spacing_line().unwrap().to_string()));
            assert!(line.ends_with(&format!(
                "\"pair\":{pair:?},\"hole\":{hole:?},\"crowded\":{count}}}\n"
            )));
        }
    }

    #[test]
    fn losing_longitude_breaks_one_spin_estimate_while_the_other_mean_survives() {
        let base = "chart=ball&to=cube&hold=width&paint=spin&dots=8192";
        let plastic = format!("{base}&source=plastic");
        let (out, exit) = answer(
            &format!(
                "{plastic}\n{plastic}&warp=1\n{base}&source=golden\ndots=32&paint=spin\ndots=32"
            ),
            Form::Address,
            false,
        );
        assert_eq!(exit, ExitCode::SUCCESS);
        let lines: Vec<_> = out.lines().collect();
        let field = |i: usize, key: &str| {
            let tail = lines[i].split_once(&format!("\"{key}\":")).unwrap().1;
            tail.split([',', '}']).next().unwrap().parse::<f64>().ok()
        };
        let volume = 4. * core::f64::consts::PI / 3.;
        for i in 0..=2 {
            assert!((field(i, "volume").unwrap() - volume).abs() < 1e-12);
        }
        assert!((field(0, "inertia_z").unwrap() - 0.4 * volume).abs() < 0.005);
        // At either Warp end x vanishes. Only y² remains about Z;
        // x²+z² about Y is independent of longitude on a ball.
        assert!((field(1, "mean_z").unwrap() - 0.2).abs() < 0.001);
        assert!((field(1, "mean_y").unwrap() - field(0, "mean_y").unwrap()).abs() < 1e-7);
        for line in &lines[1..=3] {
            assert!(line.contains("\"inertia_z\":null"));
        }
        assert!(lines[3].contains("\"volume\":null"));
        assert!(!lines[4].contains("\"spin\":"));
    }

    #[test]
    fn stream_prefixes_never_inherit_a_previous_feed_or_its_advice() {
        let ports = "#view=stream&feed=ports&stop=11";
        let input = format!(
            "{ports}\nview=stream&feed=typo&stop=8\nview=stream&stop=8\n{ports}\nview=stream&feed=url\nview=stream&feed=ports&stop=12"
        );
        let (out, exit) = answer(&input, Form::Stream, false);
        assert_eq!(exit, ExitCode::FAILURE);
        let lines: Vec<_> = out.lines().collect();
        assert_eq!(lines.len(), 6);
        assert_eq!(lines[0], lines[3]);
        assert!(lines[0].starts_with("{\"count\":11,"));
        assert!(lines[0].contains("port 2 added nothing"));
        assert!(lines[1].starts_with("{\"error\":"));
        assert!(lines[2].starts_with("{\"count\":8,"));
        assert!(!lines[2].contains("aligned ports"));
        assert!(lines[4].starts_with("{\"error\":"));
        assert!(lines[5].contains("ports 1 and 2 matched until row 3"));
        assert!(!lines[5].contains("port 2 added nothing"));
    }

    #[test]
    fn stream_laws_reset_between_addresses() {
        let (out, exit) = answer(
            "view=stream&feed=ports&stop=4\nview=stream&stop=8&laws=-1+1&learn=0\nview=stream&stop=8",
            Form::Stream,
            true,
        );
        assert_eq!(exit, ExitCode::SUCCESS);
        let lines: Vec<_> = out.lines().collect();
        assert!(lines[0].contains("aligned ports"));
        assert!(!lines[1].contains("second port"));
        assert!(lines[2].contains("second port"));
    }

    #[test]
    fn a_stream_address_reports_its_closest_return_at_the_stop() {
        let (out, exit) = answer(
            "view=stream&stop=1\nview=stream&stop=100\nview=stream&stop=1000",
            Form::Stream,
            false,
        );
        assert_eq!(exit, ExitCode::SUCCESS);
        let lines: Vec<_> = out.lines().collect();
        assert!(lines[0].contains("delays 1 to 0: too few samples, no pair yet"));
        // The demo opens with the sixth turn, which repeats every six samples.
        assert!(lines[1].contains("delays 1 to 50: delay 6 exact over 94 pairs"));
        assert!(lines[2].contains("delay 24 · RMS 3.612 over 976 pairs"));
    }

    #[test]
    fn bad_lines_do_not_replace_or_inherit_a_picture() {
        let mut out = Vec::new();
        let input = b"#source=plastic&chart=auto&to=none&paint=crowded&count=10&dots=1000\r\n\
                      dots=16&source=%FF\n\xff\nsource=plastic-disk&dots=16\n\
                      count=4&to=cantor";
        assert_eq!(
            run(&input[..], &mut out, Form::Address, Output::default()).unwrap(),
            ExitCode::FAILURE
        );
        let lines: Vec<_> = str::from_utf8(&out).unwrap().lines().collect();
        assert_eq!(lines.len(), 5);
        assert!(lines[0].starts_with("{\"count\":1000,"));
        assert!(!lines[0].contains("\"arrivals\""));
        assert!(lines[0].contains("square inputs"));
        assert!(lines[1..4].iter().all(|s| s.starts_with("{\"error\":")));
        assert!(lines[3].contains("set From to disk and To to none"));
        assert!(lines[4].starts_with("{\"count\":16,"));
        assert!(lines[4].contains("crystal"));
        assert!(lines[4].ends_with("\"pair\":null,\"hole\":null,\"crowded\":null}"));
    }

    #[test]
    fn a_sparse_shadow_without_an_outer_hit_has_no_ratio() {
        let input = "to=cantor&dots=16&detector=depth&rim=0.0000152587890625\n\
                     to=cantor&dots=16\n\
                     to=cantor&dots=1024&detector=depth";
        let (out, exit) = answer(input, Form::Address, false);
        assert_eq!(exit, ExitCode::SUCCESS);
        let mut lines = out.lines();
        assert!(
            lines
                .next()
                .unwrap()
                .contains("\"narrow\":0,\"ratio\":null")
        );
        assert!(!lines.next().unwrap().contains("\"detector\":"));
        let lit = lines.next().unwrap();
        assert!(lit.contains("\"radial\":0,\"projected\":"));
        assert!(!lit.contains("\"projected\":0,"));
        assert!(!lit.contains("\"ratio\":null"));
    }

    #[test]
    fn arrivals_distinguish_no_paint_from_no_crowding() {
        let input = b"source=golden&chart=disk&to=none&dots=128&paint=crowded\n\
                      dots=bad\n\
                      source=golden&chart=disk&to=none&dots=128&paint=arrival\n\
                      source=golden&chart=ball&to=disk&bend=1&dots=128&paint=crowded";
        let output = Output {
            arrivals: true,
            centres: true,
        };
        let mut out = Vec::new();
        let exit = run(&input[..], &mut out, Form::Address, output).unwrap();
        assert_eq!(exit, ExitCode::FAILURE);
        let mut lines = str::from_utf8(&out).unwrap().lines();
        let clear = lines.next().unwrap();
        assert!(clear.contains("\"arrivals\":[]"));
        assert!(clear.contains("\"crowded\":0,\"centres\":[["));
        assert!(lines.next().unwrap().starts_with("{\"error\":"));
        assert!(lines.next().unwrap().contains("\"arrivals\":null"));
        assert!(arrivals(lines.next().unwrap()).eq(0..128));
        assert!(lines.next().is_none());
    }

    #[test]
    fn a_return_to_the_disk_deals_height_not_order_and_writes_the_drawn_centres() {
        let direct = "source=golden&chart=disk&to=none&dots=128";
        let returning = "source=golden&chart=ball&to=disk&bend=1&dots=128";
        let input = format!("{direct}\n{returning}\n{direct}\n");
        let (out, exit) = answer(&input, Form::Address, true);
        assert_eq!(exit, ExitCode::SUCCESS);
        let lines: Vec<_> = out.lines().collect();
        assert_eq!(lines[0], lines[2]);
        assert!(lines[0].contains("area: order"));
        assert!(lines[1].contains("area: height"));
        let mut reference = Scene::default();
        reference.build(&link::lab(returning).unwrap().0).unwrap();
        let [pair, hole] = reference.measure_spacing().unwrap();
        assert!(lines[1].contains(&format!("\"pair\":{pair:?},\"hole\":{hole:?}")));
        check_picture(lines[1], &reference);
    }

    #[test]
    fn saved_lab_routes_keep_each_label_on_its_straight_track() {
        const CHARTS: [&str; 10] = [
            "line", "square", "cube", "circle", "cylinder", "disk", "bowl", "sphere", "ball",
            "torus",
        ];
        // This deal gives each arrival the same shares even if a route
        // needs more of them than either endpoint would read on its own.
        let address = |a, b| format!("source=plastic&chart={a}&to={b}&dots=32");
        let placed = CHARTS.map(|chart| {
            let (out, exit) = answer(
                &format!("{}&compose=straight", address(chart, chart)),
                Form::Address,
                true,
            );
            assert_eq!(exit, ExitCode::SUCCESS, "{out}");
            assert_eq!(centres(&out).count(), 32, "{chart}");
            out
        });
        for (i, a) in CHARTS.into_iter().enumerate() {
            for (j, b) in CHARTS.into_iter().enumerate().filter(|&(j, _)| j != i) {
                let route = address(a, b);
                let (out, exit) = answer(
                    &format!(
                        "{route}&bend=0\n{route}&bend=0&compose=straight\n\
                         {route}&bend=0.25\n{route}&bend=0.25&compose=straight\n\
                         {route}&bend=1\n{route}&bend=1&compose=straight"
                    ),
                    Form::Address,
                    true,
                );
                assert_eq!(exit, ExitCode::SUCCESS, "{route}: {out}");
                let mut rows = out.lines();
                for t in [0., 0.25, 1.] {
                    let mut actual = centres(rows.next().unwrap());
                    let mut explicit = centres(rows.next().unwrap());
                    let ends = centres(&placed[i]).zip(centres(&placed[j]));
                    for (label, (p, q)) in ends.enumerate() {
                        let draw = actual.next().unwrap();
                        assert_eq!(
                            Some(draw),
                            explicit.next(),
                            "{route} at {t}: explicit Straight changed centre {label}"
                        );
                        for k in 0..3 {
                            let expected = (1. - t) * f64::from(p[k]) + t * f64::from(q[k]);
                            let error = (f64::from(draw[k]) - expected).abs();
                            // The addresses expose binary32 centres, not the
                            // unrounded vertices used for the interpolation.
                            let tolerance = if t == 0.25 { 2e-7 } else { 0. };
                            assert!(
                                error <= tolerance,
                                "{route} at {t}: label {label}, axis {k}"
                            );
                        }
                    }
                    assert_eq!(actual.next(), None);
                    assert_eq!(explicit.next(), None);
                }
                assert_eq!(rows.next(), None);
            }
        }

        let route = address("disk", "torus");
        let (out, exit) = answer(
            &format!("{route}&bend=0.5\n{route}&bend=0.5&compose=1"),
            Form::Address,
            true,
        );
        assert_eq!(exit, ExitCode::SUCCESS, "{out}");
        let (straight, shaped) = out.split_once('\n').unwrap();
        let differs = centres(straight)
            .zip(centres(shaped))
            .any(|(p, q)| p.into_iter().zip(q).any(|(x, y)| (x - y).abs() > 0.01));
        assert!(differs, "One sweep must not draw the disk–torus chord");
    }

    fn centres(line: &str) -> impl Iterator<Item = [f32; 3]> + '_ {
        let (_, xyz) = line.trim_end().split_once("\"centres\":[[").unwrap();
        xyz.trim_end_matches("]]}").split("],[").map(|xyz| {
            let mut values = xyz.split(',');
            let point = std::array::from_fn(|_| values.next().unwrap().parse().unwrap());
            assert_eq!(values.next(), None);
            point
        })
    }

    fn check_picture(line: &str, scene: &Scene) {
        let dots = scene.points.chunks_exact(STRIDE);
        check_centres(line, dots.map(|p| [p[0], p[1], p[2]]));
    }

    fn check_centres(line: &str, expected: impl Iterator<Item = [f32; 3]>) {
        let mut values = centres(line);
        for dot in expected {
            assert_eq!(
                dot.map(f32::to_bits),
                values.next().unwrap().map(f32::to_bits)
            );
        }
        assert_eq!(values.next(), None);
    }

    /// Plastic's rounder pair, as the flat page's survey steps it.
    const ROUNDER: [u64; 2] = [11_011_127_441_783_533_340, 4_736_543_376_140_954_879];

    /// The control uses the turn words, independently of the Lab's dealer.
    fn plastics_steps() -> [u64; 2] {
        let (first, second) = morph::turn::plastic(1);
        [first, second]
    }

    /// The command's whole answer, and whether it read every line.
    fn answer(input: &str, form: Form, centres: bool) -> (String, ExitCode) {
        let mut out = Vec::new();
        let output = Output {
            centres,
            arrivals: false,
        };
        let exit = run(input.as_bytes(), &mut out, form, output).unwrap();
        (String::from_utf8(out).unwrap(), exit)
    }

    fn arrivals(line: &str) -> impl Iterator<Item = usize> + '_ {
        let (_, after) = line.split_once("\"arrivals\":[").unwrap();
        let (indices, _) = after.split_once(']').unwrap();
        indices.split_terminator(',').map(|i| i.parse().unwrap())
    }

    /// Measurements and optional centres common to both forms.
    fn figures(line: &str) -> &str {
        line.split_once(",\"pair\":").unwrap().1
    }

    #[test]
    fn plastics_own_steps_draw_the_dots_its_address_draws() {
        let [first, second] = plastics_steps();
        for chart in ["square", "cylinder"] {
            let address = format!("source=plastic&chart={chart}&to=none&paint=crowded&dots=4096");
            let (address, exit) = answer(&address, Form::Address, true);
            assert_eq!(exit, ExitCode::SUCCESS);
            let (steps, exit) = answer(
                &format!(
                    "{chart} 4096 {first} {second}\n{chart} 4096 {} {}",
                    ROUNDER[0], ROUNDER[1]
                ),
                Form::Steps,
                true,
            );
            assert_eq!(exit, ExitCode::SUCCESS);
            let (own, rounder) = steps.split_once('\n').unwrap();
            assert!(own.starts_with(&format!(
                "{{\"chart\":\"{chart}\",\"steps\":[\"{first}\",\"{second}\"],\"count\":4096,"
            )));
            assert!(!figures(own).contains("null"));
            assert_eq!(figures(own), figures(address.trim_end()));
            assert_ne!(figures(own), figures(rounder.trim_end()));
        }
    }

    #[test]
    fn whole_steps_keep_their_low_bits_and_repeated_sites() {
        use morph::experimental::bend;

        for (name, chart) in [
            ("square", bend::Chart::Square),
            ("cylinder", bend::Chart::Cylinder),
        ] {
            for steps in [plastics_steps(), ROUNDER, [u64::MAX, 1 << 62], [0, 1 << 63]] {
                let [a, b] = steps;
                let input = format!("{name} 32 {a} {b}");
                let (out, exit) = answer(&input, Form::Steps, true);
                assert_eq!(exit, ExitCode::SUCCESS, "{out}");
                assert!(out.contains(&format!("\"steps\":[\"{a}\",\"{b}\"]")));
                let expected = (0..32_u64).map(|i| {
                    let shares =
                        steps.map(|step| (i.wrapping_mul(step) >> 11) as f64 / 2_f64.powi(53));
                    let at = chart.place(&shares).unwrap();
                    if chart == bend::Chart::Square {
                        // Exact on the 53-bit grid. For the maximal word,
                        // the first share at dot 1 rounds onto the edge.
                        let [x, z] = shares.map(|u| 2.0 * u - 1.0);
                        assert_eq!(at, [x, 0.0, z]);
                        if a == u64::MAX && i == 1 {
                            assert!(x < 1.0 && x as f32 == 1.0);
                        }
                    }
                    at.map(|v| v as f32)
                });
                check_centres(&out, expected);
                if a == 0 {
                    assert!(figures(&out).starts_with("0.0,"));
                    assert!(arrivals(&out).eq(0..32));
                }
            }
        }

        // Four columns of four, at least half a unit apart, then the
        // origin again. Only the two copies of that site are crowded.
        let row = format!("square 17 {} {}", 1_u64 << 62, 1_u64 << 60);
        let (out, exit) = answer(&row, Form::Steps, false);
        assert_eq!(exit, ExitCode::SUCCESS);
        assert!(figures(&out).starts_with("0.0,"));
        assert!(arrivals(&out).eq([0, 16]));
    }

    #[test]
    fn the_drawn_square_keeps_the_search_leaders_apart() {
        // At 21 dots, reversing the first step of norm 185 blocks
        // the origin's shortcut to dot 20. Compare the actual centres.
        let first = 4_493_242_186_620_726_811_u64;
        let second = 12_020_690_135_616_782_119_u64;
        for (a, b, floor) in [
            (
                3_749_030_092_278_525_426,
                10_029_712_883_621_811_812,
                0.611416,
            ),
            (
                15_412_538_311_334_223_117,
                10_087_878_384_144_739_433,
                0.610505,
            ),
            (first, second, 0.610505),
            (first.wrapping_neg(), second, 0.607438),
        ] {
            let input = format!("square 21 {a} {b}");
            let mut scene = Scene::default();
            let reading = open(input.as_bytes(), Form::Steps, &mut scene).unwrap();
            let Reading::Picture {
                distances: Some([pair, _]),
                ..
            } = reading
            else {
                panic!("missing square spacing");
            };
            println!("{input}: {pair:.8} spacings");
            assert!(pair >= floor);
            if a == first.wrapping_neg() {
                assert!(pair < 0.610505);
            }
        }
    }

    #[test]
    fn the_steps_form_names_no_address_and_takes_none() {
        let [first, second] = plastics_steps();
        let good = format!("square 64 {first} {second}");
        let rows = [
            good.as_str(),
            "#source=plastic&chart=square&to=none&dots=64",
            "torus 64 3 5",
            "square 15 3 5",
            "square 4194305 3 5",
            "square 64 +3 5",
            "square 64 3 18446744073709551616",
            "square 64 3",
            "square 64 3 5 7",
            good.as_str(),
        ];
        let (out, exit) = answer(&rows.join("\n"), Form::Steps, false);
        assert_eq!(exit, ExitCode::FAILURE);
        let lines: Vec<_> = out.lines().collect();
        assert_eq!(lines.len(), rows.len());
        assert_eq!(lines[0], lines[9]);
        assert!(lines[0].starts_with("{\"chart\":\"square\",\"steps\":["));
        assert!(!lines[0].contains(['#', '&', '=']));
        assert!(lines[1..9].iter().all(|s| s.starts_with("{\"error\":")));
        // The address form takes no such row either.
        let (out, exit) = answer(&good, Form::Address, false);
        assert_eq!(exit, ExitCode::FAILURE);
        assert!(out.starts_with("{\"error\":"));
    }

    #[test]
    #[ignore = "read three 100,000-dot charts and two controls in release"]
    fn the_rounder_pair_reads_as_the_flat_page_has_it() {
        let [first, second] = plastics_steps();
        for (chart, crowded) in [("square", 53_052), ("cylinder", 53_110)] {
            let address = format!("source=plastic&chart={chart}&to=none&paint=crowded&dots=100000");
            let mut scene = Scene::default();
            let reading = open(address.as_bytes(), Form::Address, &mut scene).unwrap();
            let Reading::Picture {
                distances: Some([pair, hole]),
                ..
            } = reading
            else {
                panic!("missing {chart} spacing");
            };
            let row = format!("{chart} 100000 {first} {second}");
            let (steps, exit) = answer(&row, Form::Steps, true);
            assert_eq!(exit, ExitCode::SUCCESS);
            let expected = format!("{pair:?},\"hole\":{hole:?},\"crowded\":{crowded},");
            assert!(figures(&steps).starts_with(&expected));
            check_picture(&steps, &scene);
            assert_eq!(scene.crowded, Some(crowded));
            assert!(arrivals(&steps).eq(scene.crowded_arrivals()));
        }
        let row = format!("square 100000 {} {}", ROUNDER[0], ROUNDER[1]);
        let (rounder, exit) = answer(&row, Form::Steps, false);
        assert_eq!(exit, ExitCode::SUCCESS);
        let (pair, rest) = figures(&rounder).split_once(',').unwrap();
        assert_eq!(format!("{:.4}", pair.parse::<f64>().unwrap()), "0.6225");
        assert!(rest.ends_with(",\"crowded\":14322}\n"));
    }
}
