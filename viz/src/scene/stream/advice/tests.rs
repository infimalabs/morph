use super::super::{LEARN, Settings, Stream, parse_laws, parse_samples};

fn reader(settings: &Settings) -> Stream {
    Stream::new(settings, &[1.0], 1).unwrap()
}

fn show(stream: &Stream) -> String {
    let mut out = String::new();
    stream.summary(&mut out);
    out
}

#[test]
fn the_current_reason_replaces_the_previous_one() {
    // Zero fits both turns and a constant, even with ample history.
    let mut stream = reader(&Settings::default());
    stream.push(0);
    assert!(show(&stream).contains("Too few samples"));
    for _ in 0..12 {
        stream.push(0);
    }
    let text = show(&stream);
    assert!(text.contains("Several laws still fit"), "{text}");
    assert!(!text.contains("Too few samples"));
    assert!(!text.contains("second port"));
}

#[test]
fn only_the_standing_law_prompts_a_direction_check() {
    // Learn the sixth turn. The miss that triggered learning is not the
    // standing answer after the replay. Then switch to doubling.
    let mut stream = reader(&Settings {
        laws: parse_laws("-1 1; -2 1"),
        ..Settings::default()
    });
    for word in [0, 1, 1, 0, -1, -1].into_iter().cycle().take(LEARN) {
        stream.push(word);
    }
    let text = show(&stream);
    assert!(text.contains("cannot tell turn direction"), "{text}");
    assert!(text.contains("second port at a known offset"));
    assert!(!text.contains("Forecast withheld"));
    for t in 0..10 {
        stream.push(1 << t);
    }
    assert!(stream.pending.is_some());
    assert!(!show(&stream).contains("second port"));
}

#[test]
fn only_declared_complete_rows_can_give_or_revoke_advice() {
    // Rows [x,x,7,-2x] sum to seven. Break only the pair on row 3,
    // then the constant and the sum on row 4. Row 5 looks good again.
    let input = "1 1 7 -2\n2 2 7 -4\n2 3 7 -5\n4 4 8 -8\n1 1 7 -2";
    let mut settings = Settings {
        error: 1,
        ..Settings::default()
    };
    let mut scalar = reader(&settings);
    settings.align(input);
    let mut rows = reader(&settings);
    for (i, word) in parse_samples(input).0.into_iter().enumerate() {
        scalar.push(word);
        rows.push(word);
        assert_eq!(rows.pending, scalar.pending);
        assert_eq!(rows.tally, scalar.tally);
        assert_eq!(rows.laws, scalar.laws);
        assert!(!show(&scalar).contains("aligned ports"));
        let text = show(&rows);
        if i < 7 {
            assert!(!text.contains("added nothing"));
        } else if i < 11 {
            assert!(text.contains("ports 1 and 2 matched: port 2 added nothing"));
        } else {
            assert!(text.contains("ports 1 and 2 matched until row 3"));
            assert!(!text.contains("port 2 added nothing"));
        }
        if (7..15).contains(&i) {
            assert!(text.contains("port 3 stayed at 7: port 3 added nothing"));
            assert!(text.contains("all ports summed to 7: port 4 added nothing"));
        } else if i >= 15 {
            assert!(text.contains("port 3 stayed at 7 until row 4"));
            assert!(text.contains("all ports summed to 7 until row 4"));
            assert!(!text.contains("added nothing"));
        }
    }
}

#[test]
fn skipping_or_rounding_must_not_manufacture_a_copy() {
    for input in [
        "1 1\n2",
        "1 1\n\n2 2",
        "1 ? 1\n2 2",
        "1 1.1\n2 2",
        "9007199254740993 9007199254740992\n2 2",
    ] {
        let mut settings = Settings::default();
        settings.align(input);
        let mut stream = reader(&settings);
        for word in parse_samples(input).0 {
            stream.push(word);
        }
        assert!(show(&stream).contains("Cannot check aligned ports"));
    }
}

#[test]
fn paired_read_uses_the_whole_prefix_and_only_the_first_two_ports() {
    let mut settings = Settings::default();
    settings.align("1 2 7\n-1 -2 7\n2 1 7\n-2 -1 7");
    let mut stream = reader(&settings);
    assert!(stream.capture_ports().is_err());
    for row in [[1, 2, 7], [-1, -2, 7], [2, 1, 7], [-2, -1, 7]] {
        stream.push(row[0]);
        stream.push(row[1]);
        assert!(stream.capture_ports().is_err());
        assert!(stream.capture_steps().is_err());
        stream.push(row[2]);
    }
    let (rows, read) = stream.capture_ports().unwrap();
    assert_eq!(rows, 4);
    let steps = stream.capture_steps().unwrap();
    assert_eq!(steps.peak_squared_step(), Some(20));
    assert_eq!(steps.signed_sweep(), 3);
    for (u, v) in [(1, 0), (0, 1), (1, 1), (1, -1)] {
        let raw = stream
            .words()
            .chunks_exact(3)
            .map(|r| i128::from(u * r[0] + v * r[1]).pow(2))
            .sum();
        assert_eq!(read.project(u, v), Some(raw));
    }
    stream.miss();
    assert!(stream.capture_ports().is_err());
    assert!(stream.capture_steps().is_err());
}
