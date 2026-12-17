//! Three polarizer projections around a closed loop, applied directly to the
//! carried Jones field: the Pauli trace formula, the hidden orientation and
//! the pair powers that cannot see it.

type C = [f64; 2];
type Field = [C; 2];

fn mul(a: C, b: C) -> C {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn conj(a: C) -> C {
    [a[0], -a[1]]
}

fn add(a: C, b: C) -> C {
    [a[0] + b[0], a[1] + b[1]]
}

fn norm(a: C) -> f64 {
    a[0] * a[0] + a[1] * a[1]
}

fn inner(u: Field, v: Field) -> C {
    add(mul(conj(u[0]), v[0]), mul(conj(u[1]), v[1]))
}

fn scale(s: C, u: Field) -> Field {
    [mul(s, u[0]), mul(s, u[1])]
}

/// ⟨a|P_c P_b P_a ⋯⟩: project onto b, then c, then back onto a.
fn amplitude(a: Field, b: Field, c: Field) -> C {
    let mut v = a;
    for u in [b, c, a] {
        v = scale(inner(u, v), u);
    }
    inner(a, v)
}

fn stokes(u: Field) -> [f64; 3] {
    let p = mul(conj(u[0]), u[1]);
    [2.0 * p[0], 2.0 * p[1], norm(u[0]) - norm(u[1])]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn triple(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    (0..3)
        .map(|i| a[i] * (b[(i + 1) % 3] * c[(i + 2) % 3] - b[(i + 2) % 3] * c[(i + 1) % 3]))
        .sum()
}

fn close(x: C, y: C) {
    assert!(
        norm([x[0] - y[0], x[1] - y[1]]).sqrt() < 1e-12,
        "{x:?} vs {y:?}"
    );
}

fn real(x: f64) -> C {
    [x, 0.0]
}

#[test]
fn three_powers_miss_the_orientation_the_loop_amplitude_keeps() {
    let r = 0.5f64.sqrt();
    let (h, d) = ([real(1.0), real(0.0)], [real(r), real(r)]);
    for sign in [1.0, -1.0] {
        let c = [real(r), [0.0, sign * r]];
        let amp = amplitude(h, d, c);
        let (a, b, k) = (stokes(h), stokes(c), stokes(d));
        let dots = dot(a, b) + dot(b, k) + dot(k, a);
        close(amp, [(1.0 + dots) / 4.0, triple(a, b, k) / 4.0]);
        for (u, v) in [(h, d), (d, c), (c, h)] {
            close(real(norm(inner(u, v))), real(0.5));
        }
        close(amp, [0.25, -sign * 0.25]);
        close(real(norm(amp)), real(1.0 / 8.0));
        close(
            real(norm(add([0.0, 1.0], amp))),
            real((9.0 - 4.0 * sign) / 8.0),
        );
        close(real(norm(add(real(1.0), amp))), real(13.0 / 8.0));
        // Reversing the loop conjugates the amplitude; rephasing each
        // projector's representative leaves it unchanged.
        close(amplitude(h, c, d), conj(amp));
        let (s, co) = 0.3f64.sin_cos();
        let rephased = amplitude(
            scale([0.0, 1.0], h),
            scale([co, s], d),
            scale(real(-1.0), c),
        );
        close(rephased, amp);
    }
    close(amplitude(h, [real(0.0), real(1.0)], d), real(0.0));
}
