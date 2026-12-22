//! A strain decision from cylinder bounds, not tracer density or a fitted rate.

const SCALE: u128 = 1 << 30;
const DEPTH: u32 = 5;
const FIRST_BRANCH_SHARE_CEILING: (u128, u128) = (34, 83);

#[derive(Clone, Copy)]
struct Cylinder {
    lo: u128,
    hi: u128,
    denom: u128,
    tags: u128,
}

impl Cylinder {
    fn children(self) -> [Self; 2] {
        let base = self.lo * 9;
        let width = self.hi - self.lo;
        let denom = self.denom * 9;
        [
            Self {
                lo: base,
                hi: base + 4 * width,
                denom,
                tags: 2 * self.tags,
            },
            Self {
                lo: base + 8 * width,
                hi: base + 9 * width,
                denom,
                tags: self.tags,
            },
        ]
    }

    fn at_depth(self, remaining: u32, visit: &mut impl FnMut(Self)) {
        if remaining == 0 {
            visit(self);
        } else {
            for child in self.children() {
                child.at_depth(remaining - 1, visit);
            }
        }
    }
}

#[test]
fn tags_and_geometric_content_choose_opposite_branches() {
    let original = Cylinder {
        lo: 0,
        hi: 1,
        denom: 1,
        tags: 1,
    };
    let [[l_tags, l_lo, l_hi, l_chord], [r_tags, r_lo, r_hi, r_chord]] =
        original.children().map(|branch| {
            let mut totals = [0; 4];
            branch.at_depth(DEPTH - 1, &mut |c| {
                // The transported tags do not know the geometry moved. On this
                // whole cylinder bound J^(1/2) by its increasing endpoint values.
                let stretch = |x| (3 * SCALE * c.denom, 9 * c.denom - 8 * x);
                let (num_lo, den_lo) = stretch(c.lo);
                let (num_hi, den_hi) = stretch(c.hi);
                let lo = num_lo / den_lo;
                let hi = num_hi.div_ceil(den_hi);

                // Independently map both endpoints by x/(9-8x) and take the
                // square root of the chord stretch, quantized down. This uses
                // physical lengths without differentiating the flow.
                let phi_lo = 9 * c.denom - 8 * c.lo;
                let phi_hi = 9 * c.denom - 8 * c.hi;
                let image_width = c.hi * phi_lo - c.lo * phi_hi;
                let square =
                    SCALE * SCALE * image_width * c.denom / ((c.hi - c.lo) * phi_lo * phi_hi);
                let chord = square.isqrt();
                assert!(lo <= chord && chord < hi);
                for (total, sample) in totals.iter_mut().zip([1, lo, hi, chord]) {
                    *total += c.tags * sample;
                }
            });
            totals
        });
    let total_tags = 3_u128.pow(DEPTH);
    assert_eq!((l_tags, r_tags), (2 * total_tags / 3, total_tags / 3));
    // At identity or with a single global stretch, both branch weights are
    // proportional to these tag counts. The nonlinear map crosses half even
    // using the adverse endpoints of the uncertain geometric masses.
    let (num, denom) = FIRST_BRANCH_SHARE_CEILING;
    assert!(denom * l_hi < num * (l_hi + r_lo));
    assert!(l_lo <= l_chord && l_chord <= l_hi);
    assert!(r_lo <= r_chord && r_chord <= r_hi);
    assert!(l_chord < r_chord);
}
