//! Six physical ticks on one marked A₂ plane. The two clocks actuate the state.
use super::{Poly, characteristic, coxeter_element, det, product};

type Frame = Vec<Poly>; // Columns are the two ordered edges, initially the simple roots.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Seam {
    Native,
    Passive,
    Switch,
    ReverseCollision,
}

#[derive(Default, Debug)]
struct Work {
    reflections: u8,
    frame_swaps: u8,
    decodes: u8,
    selector_swaps: u8,
}

fn run(seam: Seam, roots: &[Frame; 2], initial: &Frame) -> (Vec<Frame>, Work) {
    let mut frame = initial.clone();
    let mut work = Work::default();
    let mut wire = [0, 1];
    let rows = (0..=6)
        .map(|t| {
            if t == 3 && seam != Seam::Native {
                wire.swap(0, 1);
                work.selector_swaps += 1;
                if seam == Seam::Passive {
                    // P interchanges roots: Ps₀P⁻¹=s₁. Move the frame too.
                    frame.swap(0, 1);
                    work.frame_swaps += 1;
                }
            }
            let order = if seam == Seam::ReverseCollision && t == 6 {
                [1, 0]
            } else {
                [0, 1]
            };
            for clock in order {
                if t != 0 && t % [2, 3][clock] == 0 {
                    frame = product(&roots[wire[clock]], &frame);
                    work.reflections += 1;
                }
            }
            let mut physical = frame.clone();
            if seam == Seam::Passive && t >= 3 {
                physical.swap(0, 1);
                work.decodes += 1;
                assert_eq!(det(physical.clone()), -det(frame.clone()));
            }
            physical
        })
        .collect();
    (rows, work)
}

#[test]
fn two_root_clocks_do_not_determine_motion_from_the_signed_blade() {
    let g = vec![vec![2, -1], vec![-1, 2]];
    let id = vec![vec![1, 0], vec![0, 1]];
    let r = vec![vec![-1, 1], vec![0, 1]];
    let s = product(&r, &coxeter_element(&g)); // C=r·s, hence s=r·C
    let roots = [r, s];
    let swap = vec![vec![0, 1], vec![1, 0]];
    assert_eq!(product(&swap, &product(&roots[0], &swap)), roots[1]);
    for a in &roots {
        assert_eq!(product(a, a), id);
        assert_eq!(det(a.clone()), -1);
        let transpose = vec![vec![a[0][0], a[1][0]], vec![a[0][1], a[1][1]]];
        assert_eq!(product(&transpose, &product(&g, a)), g);
    }
    let ab = product(&roots[1], &roots[0]);
    let ba = product(&roots[0], &roots[1]);
    assert_ne!(ab, ba);
    assert_eq!(ba, product(&roots[0], &product(&ab, &roots[0])));
    assert_eq!(characteristic(&ab), [1, 1, 1]);
    assert_eq!(characteristic(&ba), [1, 1, 1]);

    let [native, passive, switched, reversed] = [
        Seam::Native,
        Seam::Passive,
        Seam::Switch,
        Seam::ReverseCollision,
    ]
    .map(|seam| {
        let (rows, w) = run(seam, &roots, &id);
        assert_eq!(w.reflections, 5);
        assert_eq!(w.selector_swaps, u8::from(seam != Seam::Native));
        assert_eq!(
            (w.frame_swaps, w.decodes),
            if seam == Seam::Passive {
                (1, 4)
            } else {
                (0, 0)
            }
        );
        assert_eq!(
            rows.iter().cloned().map(det).collect::<Vec<_>>(),
            [1, 1, -1, 1, -1, -1, -1]
        );
        assert_eq!(characteristic(&rows[6]), [-1, 0, 1]);
        println!(
            "{seam:?}: marked root at 3 and 6: {:?}, {:?}; six-tick product {:?}, work {w:?}",
            marker(&rows[3]),
            marker(&rows[6]),
            rows[6]
        );
        rows
    });
    assert_eq!(passive, native);
    assert_eq!(switched[..3], native[..3]);
    assert_eq!(marker(&native[3]), [-1, -1]);
    assert_eq!(marker(&switched[3]), [1, 0]);
    assert_eq!(native[6], switched[6]); // even the endpoint operator aliases the route
    assert_eq!(switched[..6], reversed[..6]);
    assert_eq!(marker(&switched[6]), [-1, 0]);
    assert_eq!(marker(&reversed[6]), [0, -1]);

    // Remove only the second *observed* coordinate. The two possible physical
    // isometries I and s have identical projected frames, opposite orientation.
    let mask = vec![vec![1, 0], vec![0, 0]];
    assert_eq!(product(&mask, &id), product(&mask, &roots[1]));
    assert_eq!(det(product(&mask, &switched[6])), 0);
    assert_eq!(det(switched[6].clone()), -1);
}
fn marker(f: &Frame) -> [i128; 2] {
    [f[0][0], f[1][0]]
}
