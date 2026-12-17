//! A hand-sized measurement and a control that needs no six-part state.

use super::{Golden, ONE, Plastic, Six, Ungolden, from_plastic, nearest, plastic_through};

fn read(label: &str, x: Six) {
    println!(
        "{label}: {x}; golden {:?}/3; plastic {:?}/2",
        x.golden_trace(),
        x.plastic_trace()
    );
}

pub(super) fn print() {
    println!("Columns: (one, plastic, plastic squared | golden times each of those).");
    let [h, k] = super::HIDDEN;
    for (label, blind) in [("h = (2φ−1)ρ", h), ("k = (2φ−1)(3ρ²−2)", k)] {
        read(label, blind);
        println!(
            "  after × golden, plastic {:?}/2",
            blind.step(Golden).plastic_trace()
        );
    }
    let x = ONE.add(h);
    read("one", ONE);
    println!(
        "  on a rational unit the raw trace difference is {} − {} = 1; on h it is 0 − 0, not h.",
        ONE.golden_trace()[0],
        ONE.plastic_trace()[0]
    );
    read("x = one + h", x);
    let y = x.step(Golden);
    read("x × golden", y);
    let recovered = from_plastic(plastic_through(x, Some(Golden))).unwrap();
    println!("  from the two plastic numerators alone: {recovered}");
    read("then × plastic", y.step(Plastic));

    let start = Six::whole(2);
    let late = start.step(Plastic).add(ONE).step(Golden);
    let early = start.add(ONE).step(Plastic).step(Golden);
    let rounded_late = nearest(nearest(2, Plastic) + 1, Golden);
    let rounded_early = nearest(nearest(2 + 1, Plastic), Golden);
    println!(
        "A unit credit added to 2, before or after the plastic step; both then take one golden step:"
    );
    println!("  credit late:  rounded {rounded_late}, exact {late}");
    println!("  credit early: rounded {rounded_early}, exact {early}");
    println!(
        "  same scale counts (+1,+1); early minus late = {}",
        early.sub(late)
    );

    let mut counters = [0_i128; 2];
    let mut exact = ONE;
    let mut rounded = 1;
    println!(
        "Control: no addition. Keep the original 1 and two signed exponents (golden, plastic)."
    );
    for (step, axis, delta) in [
        (Ungolden, 0, -1),
        (Plastic, 1, 1),
        (Plastic.reverse(), 1, -1),
        (Golden, 0, 1),
    ] {
        counters[axis] += delta;
        exact = exact.step(step);
        rounded = nearest(rounded, step);
        println!(
            "  {}: counts {counters:?}, exact {exact}, rounded {rounded}",
            step.name()
        );
    }
    let word = i128::BITS;
    println!(
        "Retained payload in i128s: rounded 1 ({word} bits); seed + two counters 3 ({} bits); exact 6 ({} bits). No transcript or scratch space counted.",
        3 * word,
        6 * word
    );
    println!(
        "Mixed example: largest exact coefficient on the two final paths needs {} and {} magnitude bits (sign excluded).",
        late.bits(),
        early.bits()
    );
}
