//! NOAA CO-OPS verified hourly heights, The Battery, first half of 2023.
use super::{Settings, Stream};
use std::fmt::Write;
use std::io::BufRead;

pub(super) mod returns;

fn height(row: &str, expected: &str) -> Option<i64> {
    let mut fields = row.split(',');
    if fields.next()? != expected {
        return None;
    }
    let metres = fields.next()?.parse::<f64>().ok()?;
    fields.next()?; // sigma
    // The verified product can include inferred heights (I) or values
    // outside the expected limits (L). Don't treat them as observations.
    if !metres.is_finite() || !fields.eq(["0", "0"]) {
        return None;
    }
    Some((metres * 1000.0).round() as i64)
}

#[test]
fn tide_rejects_a_gap_or_inferred_height_instead_of_substituting_zero() {
    let time = "2023-01-01 01:00";
    assert_eq!(height("2023-01-01 01:00,-0.04,0,0,0", time), Some(-40));
    assert_eq!(height("2023-01-01 01:00,0.0,0,0,0", time), Some(0));
    assert_eq!(height("2023-01-01 02:00,0.0,0,0,0", time), None);
    assert_eq!(height("2023-01-01 01:00,,,0,0", time), None);
    assert_eq!(height("2023-01-01 01:00,0.1,0,1,0", time), None);
    assert_eq!(height("2023-01-01 01:00,0.1,0,0,1", time), None);
}

/// The pinned CSV on stdin: every hour of 2023 H1 in order, unflagged.
pub(super) fn battery() -> Vec<i64> {
    let input = std::io::stdin();
    let mut rows = input.lock().lines();
    assert_eq!(
        rows.next().unwrap().unwrap().trim_end(),
        "Date Time, Water Level, Sigma, I, L"
    );
    let mut heights = Vec::with_capacity(4344);
    let mut time = String::new();
    for (month, days) in [31, 28, 31, 30, 31, 30].into_iter().enumerate() {
        for day in 1..=days {
            for hour in 0..24 {
                time.clear();
                write!(time, "2023-{:02}-{day:02} {hour:02}:00", month + 1).unwrap();
                let row = rows
                    .next()
                    .unwrap_or_else(|| panic!("missing {time}"))
                    .unwrap();
                heights.push(
                    height(&row, &time)
                        .unwrap_or_else(|| panic!("expected unflagged {time}: {row}")),
                );
            }
        }
    }
    assert!(rows.next().is_none());
    heights
}

#[test]
#[ignore = "pipe the verified battery corpus CSV on stdin"]
fn battery_tide() {
    let mut stream = Stream::new(&Settings::default(), &[1.0], 1).unwrap();
    for word in battery() {
        stream.push(word);
    }
    let mut summary = String::new();
    stream.summary(&mut summary);
    println!("The Battery, mm above MLLW, hourly GMT\n{summary}");

    // Only after the blind replay: project onto five published angular speeds.
    let words = stream.words();
    let n = words.len() as f64;
    let mean = words.iter().sum::<i64>() as f64 / n;
    for (name, degrees, published) in [
        ("M2", 28.984104_f64, 671),
        ("S2", 30.0, 128),
        ("N2", 28.43973, 156),
        ("K1", 15.041069, 103),
        ("O1", 13.943035, 51),
    ] {
        let omega = degrees.to_radians();
        let (mut re, mut im) = (0.0, 0.0);
        for (t, &word) in words.iter().enumerate() {
            let (sin, cos) = (omega * t as f64).sin_cos();
            let x = word as f64 - mean;
            re += x * cos;
            im += x * sin;
        }
        let amplitude = 2.0 * re.hypot(im) / n;
        println!(
            "{name} {degrees} degrees/hour: station {published} mm, projection {amplitude:.1} mm"
        );
    }
}
