use super::*;

const STAMP: u64 = 17;
const PATCH: usize = 7 * W + 7;
#[cfg(test)]
const ALT: usize = 3 * W + 3;
const DEADLINE: u64 = 2;
const THRESHOLD: u32 = 200;
const CROSSING: Rect = Rect {
    x: 7,
    y: 7,
    w: 2,
    h: 2,
};
const DENSE: Rect = Rect {
    x: 0,
    y: 0,
    w: W,
    h: W,
};

fn fixture() -> [u8; N] {
    let mut image = [0; N];
    image[PATCH] = THRESHOLD as u8;
    image[8 * W + 8] = 50;
    image
}

pub(super) fn direct(image: &[u8; N], r: Rect) -> u32 {
    image
        .chunks_exact(W)
        .skip(r.y)
        .take(r.h)
        .flat_map(|row| &row[r.x..r.x + r.w])
        .copied()
        .map(u32::from)
        .sum()
}

pub(super) fn raw_crop(image: &[u8; N], stamp: u64, r: Rect) -> Vec<u8> {
    const RECT_BYTES: usize = 4;
    let mut frame = vec![0; HEADER + RECT_BYTES];
    header(b'C', stamp, &mut frame);
    frame[HEADER..].copy_from_slice(&[r.x as u8, r.y as u8, r.w as u8, r.h as u8]);
    for y in r.y..r.y + r.h {
        let start = y * W + r.x;
        frame.extend_from_slice(&image[start..start + r.w]);
    }
    frame
}

fn example_query(rect: Rect) -> Query {
    Query {
        rect,
        threshold: THRESHOLD,
        deadline: DEADLINE,
        rights: u64::MAX,
    }
}

fn compare(name: &str, image: &[u8; N], crops: impl IntoIterator<Item = Rect>) -> Fallible<()> {
    let packet = summary(image, STAMP);
    let archive = Archive::read(&packet, STAMP)?;
    let mut tile_bytes = packet.len();
    let (mut tile_requests, mut crop_bytes, mut crop_requests) = (0, 0, 0);
    for rect in crops {
        let query = example_query(rect);
        let report = ask(
            &archive,
            &query,
            |tile, issue| {
                Ok(Some(Receipt {
                    arrival: issue + 1,
                    bytes: tile_frame(image, STAMP, tile),
                }))
            },
            |_, _, _| {},
        )?;
        let truth = direct(image, rect);
        assert!((report.range.0..=report.range.1).contains(&truth));
        assert_eq!(report.answer, Some(truth >= query.threshold));
        tile_requests += report.requests;
        tile_bytes += REQUEST * report.requests + report.received;

        // Same retained stamped source, all pixels authorized, one tick per
        // request/response. Raw crop uses its own row-major payload. A full
        // plane is shared by all queries in the workload, as is the summary.
        let raw = raw_crop(image, STAMP, rect);
        let address = HEADER + 4;
        let raw_total: u32 = raw[address..].iter().copied().map(u32::from).sum();
        assert_eq!(raw_total, truth);
        crop_bytes += address + raw.len();
        crop_requests += 1;
        println!(
            "  bounds={}..={} verdict={:?}",
            report.range.0, report.range.1, report.answer
        );
    }
    println!(
        "{name}: tiles {tile_bytes} bytes/{tile_requests} requests; raw crop {crop_bytes} bytes/{crop_requests} requests; raw full {} bytes/1 request",
        2 * HEADER + image.len()
    );
    Ok(())
}

pub(super) fn demo() -> Fallible<()> {
    let image = fixture();
    println!(
        "Shared stamp {STAMP}; summary {SUMMARY} bytes at tick 0; same pixel rights, one tick per response, deadline {DEADLINE}."
    );
    compare(
        "coherent tiles",
        &image,
        (0..4).map(|i| Rect {
            x: i * SIDE,
            y: 0,
            w: SIDE,
            h: SIDE,
        }),
    )?;
    compare("boundary crossing", &image, [CROSSING])?;
    compare("dense", &image, [DENSE])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_projection_is_sharp_for_each_tiny_menu() {
        let mut attainable = [[0u16; 13]; 16];
        let mut disjoint = [0u16; 13];
        let mut strips = std::collections::BTreeSet::new();
        let mut with_corner = std::collections::BTreeSet::new();
        for code in 0..256u32 {
            let pixels = std::array::from_fn::<_, 4, _>(|i| (code >> (2 * i)) & 3);
            let total = pixels.iter().sum::<u32>();
            // Top row, bottom-left singleton and bottom-right singleton.
            // Given the total, the last two answers determine the first.
            disjoint[total as usize] |= 1 << (4 * pixels[2] + pixels[3]);
            if total == 3 {
                let top = pixels[0] + pixels[1];
                let left = pixels[0] + pixels[2];
                strips.insert([top, left]);
                with_corner.insert([top, left, pixels[0]]);
            }
            for (mask, sums) in attainable.iter_mut().enumerate() {
                let inside: u32 = pixels
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .map(|(_, &p)| p)
                    .sum();
                sums[total as usize] |= 1 << inside;
            }
        }
        for (mask, sums) in attainable.iter().enumerate() {
            for (total, &all) in sums.iter().enumerate() {
                let (lo, hi) = bounds(total as u32, mask.count_ones(), 4, 3);
                assert_eq!(all, ((1 << (hi - lo + 1)) - 1) << lo);
            }
        }
        for (total, actual) in disjoint.into_iter().enumerate() {
            // Coefficient of (1+...+z^6)(1+...+z^3)^2.
            let count = (0..=3)
                .flat_map(|b| (0..=3).map(move |c| b + c))
                .filter(|&small| small <= total && total - small <= 6)
                .count();
            assert_eq!(actual.count_ones() as usize, count);
        }
        // Adding the corner costs an extra fixed bit for the same total.
        assert_eq!((strips.len(), with_corner.len()), (16, 20));
        assert!(with_corner.contains(&[2, 2, 1]));
        assert!(with_corner.contains(&[2, 2, 2]));
    }

    #[test]
    fn crop_equal_packets_hide_a_patch_and_direct_pixels_separate() -> Fallible<()> {
        let image = fixture();
        let mut other = image;
        other.swap(ALT, PATCH);
        let packet = summary(&image, STAMP);
        assert_eq!(packet, summary(&other, STAMP));
        let archive = Archive::read(&packet, STAMP)?;
        let aligned = example_query(Rect {
            x: 0,
            y: 0,
            w: SIDE,
            h: SIDE,
        });
        let result = ask(
            &archive,
            &aligned,
            |_, _| panic!("already exact"),
            |_, _, _| {},
        )?;
        assert_eq!(
            (result.range, result.answer),
            ((THRESHOLD, THRESHOLD), Some(true))
        );
        let query = example_query(Rect {
            x: 3,
            y: 3,
            w: 1,
            h: 1,
        });
        let archive_only = ask(&archive, &query, |_, _| Ok(None), |_, _, _| {})?;
        assert_eq!(
            (archive_only.range, archive_only.answer),
            ((0, THRESHOLD), None)
        );
        for raster in [&image, &other] {
            let result = ask(
                &archive,
                &query,
                |tile, _| {
                    Ok(Some(Receipt {
                        arrival: 1,
                        bytes: tile_frame(raster, STAMP, tile),
                    }))
                },
                |_, _, _| {},
            )?;
            let truth = direct(raster, query.rect);
            assert_eq!(
                (result.range, result.answer, result.requests),
                ((truth, truth), Some(truth >= THRESHOLD), 1)
            );
        }
        compare("test boundary", &image, [CROSSING])?;
        compare("test dense", &image, [DENSE])?;
        Ok(())
    }

    #[test]
    fn crop_bad_packets_never_shrink_the_archive_bound() -> Fallible<()> {
        let image = fixture();
        let archive = Archive::read(&summary(&image, STAMP), STAMP)?;
        let query = example_query(Rect {
            x: 7,
            y: 7,
            w: 1,
            h: 1,
        });
        let mut damaged = tile_frame(&image, STAMP, 0);
        damaged[REQUEST] ^= 1;
        let malformed = tile_frame(&image, STAMP, 0)[..REQUEST].to_vec();
        for (arrival, bytes, refused) in [
            (1, tile_frame(&image, STAMP + 1, 0), Refusal::Stale),
            (1, tile_frame(&image, STAMP, 1), Refusal::Address),
            (3, tile_frame(&image, STAMP, 0), Refusal::Late),
            (0, tile_frame(&image, STAMP, 0), Refusal::BeforeIssue),
            (1, damaged, Refusal::Sum),
            (1, malformed, Refusal::Malformed),
        ] {
            let mut receipt = Some(Receipt { arrival, bytes });
            let result = ask(
                &archive,
                &query,
                |_, _| Ok(receipt.take()),
                |_, _, outcome| assert_eq!(outcome, &Err(refused)),
            )?;
            assert_eq!((result.range, result.answer), ((0, THRESHOLD), None));
        }
        for denied in [
            Query { rights: 0, ..query },
            Query {
                deadline: 0,
                ..query
            },
        ] {
            let result = ask(
                &archive,
                &denied,
                |_, _| panic!("no authorized timely request"),
                |_, _, _| {},
            )?;
            assert_eq!(
                (result.range, result.answer, result.requests),
                ((0, THRESHOLD), None, 0)
            );
        }
        Ok(())
    }
}
