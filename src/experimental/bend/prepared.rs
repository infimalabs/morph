/// Geometry shared by every point laid on one [`Form`].
#[derive(Clone, Copy, Debug)]
pub struct Prepared {
    form: Form,
    reads: usize,
    ring: Ring,
    k: f64,
    inner: f64,
    centroid: f64,
    dome: f64,
    reach: f64,
    rim: f64,
    edge: f64,
    curve: f64,
    inward: f64,
    outward: f64,
    shadow: Option<(ShadowLaw, f64)>,
}

/// Boundary of a two-share frame with tangent-plane cells.
#[derive(Clone, Copy)]
pub(crate) enum CellBorder {
    Sheet { height: f64 },
    Rim,
    Closed,
}

impl Prepared {
    /// The straight path in motion amounts, strictly between its endpoints.
    /// Endpoints use their original geometry, including their relay solver.
    pub(crate) fn toward(&self, to: Form, progress: f64) -> Option<Self> {
        let from = &self.form;
        let mix = |a: f64, b: f64| (b - a).mul_add(progress, a);
        Form {
            roll: mix(from.roll, to.roll),
            ring: mix(from.ring, to.ring),
            height: mix(from.height, to.height),
            fan: mix(from.fan, to.fan),
            cap: mix(from.cap, to.cap),
            slab: mix(from.slab, to.slab),
            fill: mix(from.fill, to.fill),
            shadow: mix(from.shadow, to.shadow),
        }
        .prepare()
    }

    /// How many shares each placement needs, as in [`Form::reads`].
    #[must_use]
    pub const fn reads(&self) -> usize {
        self.reads
    }

    /// The length, area or volume the form lays out per unit of the shares
    /// it reads, before the stretch [`Prepared::lay`] returns; the
    /// [module](self) states the identity and proves it. On two shares it
    /// is `4 · height`. On three it is that times
    /// `(a + b)(1 + c(b − a) + c²(a² − ab + b²)/3)` with `c = √π · cap`,
    /// `b = slab` and `a = slab + fill/√π`. On one share it is the length
    /// of the skin's middle line, 2 until a fan or cap moves it. `None`
    /// where the form places no share: its cap is wider than its sphere
    /// even at the share nearest the pole.
    #[must_use]
    pub fn measure(&self) -> Option<f64> {
        let Form {
            height,
            cap,
            slab,
            fill,
            ..
        } = self.form;
        let nearest = scaled_boundary(height, -0.5, 0.5);
        let sine = if cap == 0.0 {
            0.0
        } else {
            self.colatitude(nearest)
        };
        (sine <= 1.0).then(|| match self.reads {
            1 => {
                let radius = placement_sum(4.0 * nearest, self.k, self.inner * self.inner);
                2.0 * (radius * (1.0 - sine)).sqrt()
            }
            2 => 4.0 * height,
            _ => {
                let (c, a, b) = (self.curve, placement_sum(fill, DISK / 2.0, slab), slab);
                4.0 * height * (a + b) * (1.0 + c * (b - a) + c * c * (a * a - a * b + b * b) / 3.0)
            }
        })
    }

    /// The squared sine of half the colatitude, on the cap's sphere, of the
    /// points whose narrowed second share is `second`. Not finite without a
    /// fan.
    fn colatitude(&self, second: f64) -> f64 {
        let Form { fan, cap, .. } = self.form;
        // Keep normal-size placements bit-identical. Squaring a tiny cap
        // before dividing can lose the ratio altogether, even when cap=fan.
        if self.dome < f64::MIN_POSITIVE {
            second * (cap / fan) * cap + self.rim
        } else {
            second * self.dome / fan + self.rim
        }
    }

    /// The curvature `c` and border of a frame supported by
    /// [`crate::experimental::fill::cells`]. The unit normal at `p` is
    /// `(−c·p₀, 1 − c·p₁, −c·p₂)`. Seen from its tip, the first share's
    /// direction turns clockwise to the second's.
    pub(crate) fn cell_surface(&self) -> Option<(f64, CellBorder)> {
        let Form {
            roll,
            ring,
            height,
            fan,
            cap,
            ..
        } = self.form;
        if self.reads != 2 || roll != 0.0 || ring != 0.0 {
            return None;
        }
        let border = match (fan, cap, height) {
            (0.0, 0.0, height) => CellBorder::Sheet { height },
            (1.0, 1.0, 1.0) => CellBorder::Closed,
            (1.0, _, 1.0) => CellBorder::Rim,
            _ => return None,
        };
        Some((self.curve, border))
    }

    /// Place one point and return its signed local measure factor
    /// ([`Form::stretch`]) on the shares [`Form::lay`] requires. The
    /// prepared solver can choose a different floating-point root when
    /// rounding gives several ring coordinates the same area.
    #[must_use]
    pub fn lay(&self, shares: &[f64]) -> Option<([f64; 3], f64)> {
        self.lay_with_volume(shares, None)
    }

    /// An interpolated volume is already the inverse shadow CDF, not a
    /// probability to pass to the inverse again. All geometry after the
    /// radial change of variable is shared with the scalar placement.
    fn lay_with_volume(&self, shares: &[f64], volume: Option<f64>) -> Option<([f64; 3], f64)> {
        let read = shares.get(..self.reads)?;
        if !read.iter().all(|x| (0.0..=1.0).contains(x)) {
            return None;
        }
        let share = |k: usize| read.get(k).copied().unwrap_or(0.0);
        let relay = self.relay_share(share(0));
        let on = self.skin(relay.across, share(1))?;
        let Self {
            curve,
            inner,
            centroid,
            ..
        } = *self;
        // The unit normal toward the cap's center, at 1/curve above its
        // foot; straight up the second axis when the cap is flat.
        let normal = [
            -curve * on[0],
            1.0 - curve * on[1],
            -curve * (on[2] + inner),
        ];
        let (depth, radial_stretch) = self.layer(share(2), volume);
        let point = [
            placement_sum(depth, normal[0], on[0]),
            placement_sum(depth, normal[1], on[1]),
            placement_sum(depth, normal[2], on[2]) - centroid,
        ];
        let (at, stretch) = self.roll_and_ring(point, relay);
        let stretch = self.local_stretch(relay, stretch, point[1], normal);
        Some((at, stretch * radial_stretch))
    }

    fn relay_share(&self, first: f64) -> RelayShare {
        let Self { form, ring, .. } = *self;
        let Ring { bend, wind, .. } = ring;
        // The ring multiplies lengths along its axis by `1 − wind · lift`,
        // which on a rolled sheet depends only on the across coordinate.
        // That coordinate is laid where the sheet's area before it is
        // linear in the share: `held` is the area per unit share it lays
        // out, over the flat sheet's, and `total` the whole sheet's.
        let flat = 2.0 * first - 1.0;
        // Mid-sheet the centered share is well resolved. Near a closed
        // roll's seam invert the complementary area and keep its angle
        // for placement, even if the centered coordinate rounds to ±1.
        let seam = (form.roll == 1.0 && wind > 0.0 && flat.abs() > 0.5)
            .then(|| seam_angle(first, form.ring));
        let (across, held, total) = if let Some(delta) = seam {
            let slope = (2.0 * form.ring).mul_add((0.5 * delta).sin().powi(2), 1.0 - form.ring);
            ((1.0 - delta / PI).copysign(flat), slope, 1.0)
        } else if bend > 0.0 && wind > 0.0 {
            let (across, held) = ring.relay(flat);
            (across, held, ring.total)
        } else {
            (flat, 1.0, 1.0)
        };
        RelayShare {
            across,
            held,
            total,
            seam,
        }
    }

    fn skin(&self, across: f64, second_share: f64) -> Option<[f64; 3]> {
        let Self {
            form,
            k,
            inner,
            reach,
            rim,
            edge,
            ..
        } = *self;
        // Narrow about the middle, but measure from the lower edge. At full
        // height subtracting ½ first would send shares through 2⁻⁵⁵ to zero.
        let second = scaled_boundary(form.height, second_share, (1.0 - form.height) * 0.5);

        // The fan: the sector of half-angle k whose inner edge has length
        // 2(1 − fan) and midpoint at height −(1 − fan), before the form
        // moves by minus the flat sector's centroid. Radii are carried
        // times k, so k = 0 is the square.
        let radius = placement_sum(4.0 * second, k, inner * inner).sqrt();
        let out = if radius + inner > 0.0 {
            4.0 * second / (radius + inner)
        } else {
            0.0
        };
        let half = k * across / 2.0;
        let swing = radius * across;

        // The cap: the sector laid on the sphere of curvature 2·cap/DISK
        // with its pole at the fan's center, each point at a chord from
        // the pole equal to its radius from that center, which holds area
        // (Lambert). `sine` and `rim` are the squared sines of half the
        // colatitudes of the point and of the inner edge, in units where
        // radii are carried times k. The sphere then turns about the first
        // axis until the inner edge's midpoint rests where the fan put it.
        let half_sin = half.sin();
        let half_sinc = if half.abs() < 1e-8 {
            1.0
        } else {
            half_sin / half
        };
        let on = if form.fan == 0.0 && form.cap == 0.0 {
            // Keep the narrow coordinate centred: adding half a share and
            // subtracting it again loses a thin sheet's height.
            [across, 0.0, form.height * (2.0 * second_share - 1.0)]
        } else if form.cap == 0.0 {
            // A flat sector is already on its tangent plane: its chord
            // is `out`, the turn is one, and there is no radial lift.
            [
                swing * sinc(k * across),
                form.cap,
                out - inner - swing * half_sin * half_sinc,
            ]
        } else {
            let sine = self.colatitude(second);
            if sine.is_nan() || sine > 1.0 {
                return None;
            }
            let cosine = (1.0 - sine).sqrt();
            // The chord along the meridian from the inner edge to the point.
            let chord = if edge + cosine > 0.0 {
                placement_sum(out, edge, 4.0 * inner * second * reach / (edge + cosine))
            } else {
                0.0
            };
            let turn = placement_sum(cosine, edge, radius * inner * reach);
            [
                swing * cosine * sinc(k * across),
                form.cap / DISK
                    * placement_sum(
                        chord,
                        chord,
                        cosine * edge * swing * inner * across * half_sinc * half_sinc,
                    ),
                chord * turn - inner - cosine * (1.0 - 2.0 * rim) * swing * half_sin * half_sinc,
            ]
        };
        Some(on)
    }

    fn layer(&self, third_share: f64, volume: Option<f64>) -> (f64, f64) {
        let Self {
            form,
            curve,
            inward,
            outward,
            ..
        } = *self;
        // The slab and the fill: a shell about the cap's center, reaching
        // `inward` of its radius inside the surface and `outward` beyond,
        // in layers of equal volume, so the cubed radius is linear in the
        // third share. Flat, the layers have equal thickness.
        let (third, radial_stretch) = if let Some((law, scale)) = self.shadow {
            let (v, r) = match volume {
                Some(v) => (v, v.cbrt()),
                None => {
                    let r = law.radius(third_share);
                    (r.powi(3), r)
                }
            };
            // dv/ds = (3/2) B(3/2,b) (1-r²)^(1-b), v = r³.
            let stretch = scale * (-square_less_one(r)).powf(1.0 - law.b);
            (v, stretch)
        } else {
            (third_share, 1.0)
        };
        // The radius left of the center's, cubed, is linear in the share;
        // its log is taken from whichever side loses no digits.
        let depth = if curve == 0.0 {
            let below = placement_sum(form.fill, DISK / 2.0, form.slab);
            placement_sum(third, -(below + form.slab), below)
        } else {
            let (lean, full) = (1.0 - inward, 1.0 + outward);
            let cubed = placement_sum(lean * lean * lean, 1.0 - third, full * full * full * third);
            let log = if cubed < 0.5 {
                cubed.ln()
            } else {
                let within = -inward * placement_sum(inward - 3.0, inward, 3.0) * (1.0 - third);
                let beyond = outward * placement_sum(outward + 3.0, outward, 3.0) * third;
                (within + beyond).ln_1p()
            };
            -(log / 3.0).exp_m1() / curve
        };
        (depth, radial_stretch)
    }

    fn roll_and_ring(&self, [px, py, pz]: [f64; 3], relay: RelayShare) -> ([f64; 3], [f64; 2]) {
        let RelayShare { across, seam, .. } = relay;
        let Self {
            form,
            ring: Ring {
                bend, wind, axis, ..
            },
            ..
        } = *self;
        // The roll: the first axis bent about the origin toward the second,
        // heights carried along its normal, so lengths across are
        // multiplied by `along`.
        let ([x, rise], (sin, cos)) = if let Some(delta) = seam.filter(|_| form.fan == 0.0) {
            // Without a fan the across coordinate reaches the roll
            // unchanged. Evaluate π − δ without forming the difference.
            let (s, c) = delta.sin_cos();
            let s = s.copysign(across);
            ([s / PI, (1.0 + c) / PI], (s, -c))
        } else {
            turned_arc(px, bend)
        };
        let along = 1.0 - bend * py;
        let (x, y) = (placement_sum(py, -sin, x), placement_sum(py, cos, rise));

        // The ring: the third axis bent the same way about the line
        // through the rolled segment's centroid, so on a rolled sheet the
        // stretch `about` averages 1.
        let lift = y - axis;
        let about = 1.0 - wind * lift;
        let at = if wind == 0.0 {
            [x, y, pz]
        } else {
            let ([run, toward], (sin, cos)) = turned_arc(pz, wind);
            [
                x,
                axis + placement_sum(lift, cos, toward),
                placement_sum(lift, -sin, run),
            ]
        };
        (at, [along, about])
    }

    fn local_stretch(
        &self,
        relay: RelayShare,
        [along, about]: [f64; 2],
        py: f64,
        normal: [f64; 3],
    ) -> f64 {
        let RelayShare {
            held, total, seam, ..
        } = relay;
        let Self {
            form,
            ring: Ring { wind, .. },
            ..
        } = *self;
        // On a sheet only the roll, the height and the ring have moved:
        // nothing lies off the roll's neutral line, and `about` is the
        // relay's slope, so every share is held, even where both vanish at
        // a horn's inner circle. Folded, every share gets the same area, the
        // whole sheet's over the flat one's. A solid takes both factors
        // whole. A sheet takes each only across the direction it stretches:
        // by the cofactor rule its area grows by |(n₁, s·n₂, s·n₃)| under a
        // stretch s along the first axis. A line takes each only along its
        // own direction t, growing by |(s·t₁, t₂, t₃)|. Written about 1, so
        // a factor of exactly 1 stays exactly 1.
        let grown = |factor: f64, normal: f64| {
            // No stretch along this axis: the factor is exactly 1.
            if factor == 1.0 && normal.is_finite() {
                return 1.0;
            }
            placement_sum(square_less_one(factor), 1.0 - normal, 1.0)
                .max(0.0)
                .sqrt()
        };
        let sheet = form.fan == 0.0 && form.cap == 0.0 && form.slab == 0.0 && form.fill == 0.0;
        if self.reads == 1 {
            self.line_stretch(relay, along, about, sheet)
        } else if sheet && total == 1.0 {
            1.0
        } else if sheet {
            about.signum() * total
        } else if self.reads == 3
            && form.fan == 0.0
            && let Some(delta) = seam
        {
            // With no fan the slab offsets the neutral ring slope `held`
            // by −wind·depth·cos(φ), with cos(φ) = −cos(δ). Divide that
            // offset alone: the neutral layer cancels even at the seam.
            if py == 0.0 || along == 0.0 {
                along
            } else {
                along + along * wind * py * delta.cos() / held
            }
        } else if held == 0.0 {
            f64::INFINITY
        } else if self.reads == 3 {
            along * about / held
        } else {
            let rolled = grown(along, normal[0] * normal[0]);
            let third = if rolled > 0.0 {
                (along * normal[2] / rolled).powi(2)
            } else {
                0.0
            };
            let ringed = grown(about, third);
            rolled * ringed * along.signum() * about.signum() / held
        }
    }

    fn line_stretch(&self, relay: RelayShare, along: f64, about: f64, sheet: bool) -> f64 {
        let RelayShare { across, held, .. } = relay;
        let Self { k, rim, edge, .. } = *self;
        if held == 0.0 {
            f64::INFINITY
        } else if sheet || (along.abs() == 1.0 && about.abs() == 1.0) {
            1.0 / held
        } else {
            // A circle of latitude has the same unit tangent as the
            // flat sector's arc, tilted about the first axis through
            // the inner colatitude α, with rim = sin²(α/2). Read the
            // angle directly: a shallow cap's normals can be almost
            // parallel without its tangent vanishing.
            let (sin, cos) = (k * across).sin_cos();
            // The roll scales the first component and rotates the
            // first two together; the ring scales only the third.
            let tangent = [
                along * cos,
                2.0 * rim.sqrt() * edge * sin,
                about * (1.0 - 2.0 * rim) * sin,
            ];
            tangent.iter().map(|x| x * x).sum::<f64>().sqrt() / held
        }
    }

    /// Smallest singular value of the sampled placement Jacobian at
    /// `shares`, divided by the geometric mean of its `D` active singular
    /// values. This dimensionless ratio is 1 for equal scaling in every
    /// direction and falls toward 0 as one direction squeezes relative
    /// to the others. Unequal scales on orthogonal axes lower `pinch`
    /// without lowering [`Prepared::crossing`].
    ///
    /// The unsigned geometric mean is the `D`th root of the Jacobian's
    /// length, area or volume factor; it does not retain the fold sign.
    /// An equal-area sphere has [`Form::stretch`] equal to 1 even as the
    /// true ratio tends to 0 near a pole. If the sampled columns have
    /// zero computed length, area or volume for `D = 1, 2, 3`, the
    /// reading is 0. This includes the ball's centre, where stepping
    /// either angular share moves no point.
    ///
    /// At `n` dots spread evenly by share, `n^(1/D) · pinch` is how many
    /// local spacings fit across the narrowest side at the point: a local
    /// chart reading, not a count of actual neighbours. A cover need not
    /// spread evenly by share, so this is not a crowding test; for that use
    /// [`Prepared::reach`].
    ///
    /// The Jacobian is the difference over a step either side of each
    /// share, clipped to `[0, 1]` and one-sided at an endpoint. The step is
    /// [`PINCH_STEP`], shrunk within `2⁻⁹` of an end of the share to 1/256
    /// of the distance to it and no further than `2⁻²⁶`. For a smooth
    /// placement the symmetric derivative estimate has second-order
    /// truncation error in the step; a clipped asymmetric step is generally
    /// only first order. Where the placement runs as a power `p` of the
    /// distance `d` to the end, `0 < p < 1`, as a radius does from its
    /// centre and a height toward its pole, a step `h` reads the column
    /// too long by `(1 − p)(2 − p)/6 · (h/d)²` of itself to second order
    /// (**proved**: the difference of a power). At `2⁻¹⁸` or more from
    /// the end that is under `5.1·10⁻⁶`: it holds one value out to `2⁻⁹`,
    /// where `h` is `d/256`, and falls as `d⁻²` beyond. The error is
    /// largest nearer the end than `2⁻¹⁸`, where the step shrinks no
    /// further: at the end itself it reads a finite column where the true
    /// one is unbounded. None of these estimates bounds the relative
    /// error of a vanishing singular value or certifies the absence of a
    /// fold. `None` where [`Prepared::lay`] refuses the shares or a
    /// stepped neighbour.
    #[must_use]
    pub fn pinch(&self, shares: &[f64]) -> Option<f64> {
        Some(pinch_of(
            &self.jacobian(shares.get(..self.reads)?)?[..self.reads],
        ))
    }

    /// A measure of shear at `shares`: normalize each nonzero column of
    /// the sampled Jacobian to unit length, then take [`crossing`]. It
    /// reads 1 for orthogonal directions even at unequal scales, and
    /// falls as nonorthogonal directions approach dependence. It is 0
    /// for a zero column or dependent directions. Uses the same stencil,
    /// domain and limitations as [`Prepared::pinch`].
    #[must_use]
    pub fn crossing(&self, shares: &[f64]) -> Option<f64> {
        Some(crossing(
            &self.jacobian(shares.get(..self.reads)?)?[..self.reads],
        ))
    }

    /// [`Prepared::crossing`] over the shares whose step moves the point by
    /// more than [`LEAN_RESOLVED`]: the reading [`Route::lean`] searches. A
    /// share whose step moves the point less has no direction the
    /// difference can tell from rounding, and is left out as a share the
    /// form does not read is. `None` where [`Prepared::lay`] refuses the
    /// shares or a stepped neighbour, and where no share moves the point.
    fn lean(&self, shares: &[f64]) -> Option<f64> {
        let read = shares.get(..self.reads)?;
        let columns = self.jacobian(read)?;
        let mut resolved = [[0.0; 3]; 3];
        let mut count = 0;
        for (column, share) in columns.iter().zip(read) {
            let (low, high) = stencil(*share);
            let width = high - low;
            if column.iter().any(|x| x.abs() * width > LEAN_RESOLVED) {
                resolved[count] = *column;
                count += 1;
            }
        }
        (count > 0).then(|| crossing(&resolved[..count]))
    }

    /// Singular values of the placement Jacobian in descending order.
    /// Only the first [`Self::reads`] entries are active; the rest are zero.
    /// Uses the same share differences, domain and errors as [`Self::pinch`].
    /// At positive dot count `n` and full rank, divide each active value by
    /// their geometric mean, then multiply by `n^(1/D)` for `D` shares.
    /// The count at least one is the number of directions resolved at that
    /// spacing, not the exact differential rank. At zero measure the
    /// normalized rooms are undefined; the unnormalized values still apply.
    #[must_use]
    pub fn singular_values(&self, shares: &[f64]) -> Option<[f64; 3]> {
        Some(principal_stretches(
            &self.jacobian(shares.get(..self.reads)?)?[..self.reads],
        ))
    }

    /// Minimum test displacement in local spacings. This dimensionless
    /// ratio measures the placement, not the distance to a neighbour:
    /// `count` sets the scale, but no other site's coordinates enter the
    /// test. For actual cell radii, see [`fill`](crate::experimental::fill).
    ///
    /// For `D` shares the local spacing is `(m / count)^(1/D)`, where `m`
    /// is the measure factor of the Jacobian used by [`Self::pinch`].
    /// Vary one share at a time by the step predicted to move the point
    /// one spacing, capped at `0.5`. Step forward unless that would leave
    /// `[0, 1)`. Divide the shortest resulting chord by the spacing.
    /// An uncapped step on a straight, uniform layout gives 1. On a circle
    /// at `count = 2` the chord is a diameter, not a half-circumference,
    /// so the ratio is `2/π`. A zero computed spacing gives zero, even
    /// though the differenced Jacobian can disagree with the exact one.
    /// Returns `None` for zero `count` or if [`Self::lay`] rejects a sample.
    #[must_use]
    pub fn reach(&self, shares: &[f64], count: u64) -> Option<f64> {
        let read = shares.get(..self.reads)?;
        if count == 0 {
            return None;
        }
        let columns = self.jacobian(read)?;
        let length = |v: &[f64; 3]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
        let cross = |a: &[f64; 3], b: &[f64; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let [a, b, c] = &columns;
        let measure = match self.reads {
            1 => length(a),
            2 => length(&cross(a, b)),
            _ => {
                let across = cross(b, c);
                (a[0] * across[0] + a[1] * across[1] + a[2] * across[2]).abs()
            }
        };
        let spacing = (measure / count as f64).powf(1.0 / self.reads as f64);
        if spacing == 0.0 {
            return Some(0.0);
        }
        let at = self.lay(read)?.0;
        let mut moved = [0.0; 3];
        let mut least = f64::INFINITY;
        for (k, column) in columns.iter().enumerate().take(self.reads) {
            let step = (spacing / length(column)).min(0.5);
            moved[..self.reads].copy_from_slice(read);
            moved[k] += if read[k] + step < 1.0 { step } else { -step };
            let to = self.lay(&moved[..self.reads])?.0;
            least = least.min(distance(at, to) / spacing);
        }
        Some(least)
    }

    /// The Jacobian columns of the placement in each share read, by the
    /// difference [`Prepared::pinch`] states; unread columns are zero.
    fn jacobian(&self, read: &[f64]) -> Option<[[f64; 3]; 3]> {
        self.lay(read)?;
        let mut columns = [[0.0; 3]; 3];
        let mut moved = [0.0; 3];
        for (k, column) in columns.iter_mut().enumerate().take(self.reads) {
            moved[..self.reads].copy_from_slice(read);
            let (low, high) = stencil(read[k]);
            moved[k] = high;
            let up = self.lay(&moved[..self.reads])?.0;
            moved[k] = low;
            let down = self.lay(&moved[..self.reads])?.0;
            *column = [0, 1, 2].map(|axis| (up[axis] - down[axis]) / (high - low));
        }
        Some(columns)
    }
}

/// The distance between two points.
fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let [x, y, z] = [0, 1, 2].map(|axis| a[axis] - b[axis]);
    x.mul_add(x, y.mul_add(y, z * z)).sqrt()
}

/// The share step of [`Prepared::pinch`]'s differences away from a share's
/// ends, `2⁻¹⁷`.
pub const PINCH_STEP: f64 = 1.0 / 131_072.0;
/// The least step of [`Prepared::pinch`]'s differences, `2⁻²⁶`: the step at
/// an end and within `2⁻¹⁸` of one.
const PINCH_STEP_LEAST: f64 = 1.0 / 67_108_864.0;
/// How many of its own steps a difference keeps from the nearer end of
/// its share, where that asks a step under [`PINCH_STEP`].
const PINCH_NEAR: f64 = 256.0;

/// The two shares [`Prepared::pinch`]'s difference at `share` runs between.
fn stencil(share: f64) -> (f64, f64) {
    let step = (share.min(1.0 - share) / PINCH_NEAR).clamp(PINCH_STEP_LEAST, PINCH_STEP);
    ((share - step).max(0.0), (share + step).min(1.0))
}

/// The least singular value of the matrix with these columns over the
/// geometric mean of its singular values; 0 if it is singular.
fn pinch_of(columns: &[[f64; 3]]) -> f64 {
    let [a, b, c] = principal_stretches(columns);
    match columns.len() {
        1 if a > 0.0 => 1.0,
        2 if b > 0.0 => (b / a).sqrt(),
        3 if c > 0.0 => ((c / a) * (c / b)).cbrt(),
        _ => 0.0,
    }
}

/// How squarely up to three directions cross: 1 where they are
/// perpendicular, less as they lean together, and 0 where one vanishes or
/// they are dependent. Each direction is taken at unit length; the result
/// is the least singular value of those over the geometric mean of them
/// all.
///
/// **Proved.** A linear layout sends a difference `v` to the sum of
/// `vₖ · dₖ`. Taking each `dₖ` at unit length leaves `v` squeezed by the
/// lengths, and unit directions shorten no vector by more than their least
/// singular value. So points that stay `f` spacings apart under every
/// squeeze of their differences stay `f × crossing` spacings apart in the
/// layout, a spacing there being the `D`th root of the measure the `D`
/// directions span for each point.
#[must_use]
pub fn crossing(directions: &[[f64; 3]]) -> f64 {
    let mut unit = [[0.0; 3]; 3];
    let Some(unit) = unit.get_mut(..directions.len()) else {
        return 0.0;
    };
    for (unit, d) in unit.iter_mut().zip(directions) {
        // Normalize the direction, not its (possibly unrepresentable) length.
        let scale = d[0].abs().max(d[1].abs()).max(d[2].abs());
        if scale == 0.0 {
            return 0.0;
        }
        let scaled = d.map(|x| x / scale);
        let length = scaled.iter().map(|x| x * x).sum::<f64>().sqrt();
        *unit = scaled.map(|x| x / length);
    }
    pinch_of(unit)
}

fn principal_stretches(columns: &[[f64; 3]]) -> [f64; 3] {
    let dot = |a: &[f64; 3], b: &[f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: &[f64; 3], b: &[f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    match columns {
        [a] => [dot(a, a).sqrt(), 0.0, 0.0],
        [a, b] => {
            // The cross product avoids cancellation for nearly parallel columns.
            let normal = cross(a, b);
            let area = dot(&normal, &normal).sqrt();
            let (p, q, r) = (dot(a, a), dot(a, b), dot(b, b));
            let largest = 0.5 * (p + r + (p - r).hypot(2.0 * q));
            let first = largest.sqrt();
            [first, if first > 0.0 { area / first } else { 0.0 }, 0.0]
        }
        [a, b, c] => {
            let normals = [cross(b, c), cross(c, a), cross(a, b)];
            let volume = dot(a, &normals[0]).abs();
            // For singular values s1 ≥ s2 ≥ s3 the cofactor matrix has
            // largest singular value s1*s2. Recover s3 from the volume,
            // not by subtracting s1² from a trace that can round to s1².
            let op_norm = |cols: &[[f64; 3]; 3]| {
                let scale = cols.iter().flatten().fold(0.0_f64, |m, x| m.max(x.abs()));
                if scale == 0.0 {
                    return 0.0;
                }
                let [u, v, w] = cols.map(|n| n.map(|x| x / scale));
                let g = [
                    [dot(&u, &u), dot(&u, &v), dot(&u, &w)],
                    [dot(&u, &v), dot(&v, &v), dot(&v, &w)],
                    [dot(&u, &w), dot(&v, &w), dot(&w, &w)],
                ];
                let trace = g[0][0] + g[1][1] + g[2][2];
                let mean = trace / 3.0;
                let off = g[0][1].powi(2) + g[0][2].powi(2) + g[1][2].powi(2);
                let spread = (((g[0][0] - mean).powi(2)
                    + (g[1][1] - mean).powi(2)
                    + (g[2][2] - mean).powi(2)
                    + 2.0 * off)
                    / 6.0)
                    .sqrt();
                let largest = if spread > 0.0 {
                    let s =
                        |i: usize, j: usize| (g[i][j] - if i == j { mean } else { 0.0 }) / spread;
                    let half = 0.5
                        * (s(0, 0) * (s(1, 1) * s(2, 2) - s(1, 2) * s(2, 1))
                            - s(0, 1) * (s(1, 0) * s(2, 2) - s(1, 2) * s(2, 0))
                            + s(0, 2) * (s(1, 0) * s(2, 1) - s(1, 1) * s(2, 0)));
                    mean + 2.0 * spread * (half.clamp(-1.0, 1.0).acos() / 3.0).cos()
                } else {
                    mean
                };
                scale * largest.sqrt()
            };
            let area = op_norm(&normals);
            let first = op_norm(&[*a, *b, *c]);
            let second = if first > 0.0 {
                (area / first).min(first)
            } else {
                0.0
            };
            let third = if area > 0.0 {
                (volume / area).min(second)
            } else {
                0.0
            };
            [first, second, third]
        }
        _ => [0.0; 3],
    }
}

#[derive(Clone, Copy)]
struct RelayShare {
    across: f64,
    held: f64,
    total: f64,
    seam: Option<f64>,
}
