//! Which property of a split of one survives each reading?
use morph::split::Weights;

const DEN: u8 = 16;
type Triple = [u8; 3];

fn ends(raw: Triple, slots: u64) -> [u8; 2] {
    let weights = raw.map(f64::from);
    let mut cuts = Weights::of(&weights).unwrap().ends(slots);
    std::array::from_fn(|_| cuts.next().unwrap() as u8)
}

fn count(name: &str, observe: impl Fn(Triple) -> [u8; 2]) {
    let mut buckets = [[0_u16; 17]; 17];
    let (mut inputs, mut distinct, mut collisions, mut largest) = (0_u32, 0_u32, 0_u32, 0);
    for a in 1..DEN - 1 {
        for b in 1..DEN - a {
            let [x, y] = observe([a, b, DEN - a - b]);
            let size = &mut buckets[x as usize][y as usize];
            distinct += u32::from(*size == 0);
            collisions += u32::from(*size);
            *size += 1;
            largest = largest.max(*size);
            inputs += 1;
        }
    }
    let pairs = inputs * (inputs - 1) / 2;
    println!(
        "{name:18} {distinct:3} {collisions:4} {:4} {largest:3} {:2}",
        pairs - collisions,
        distinct.next_power_of_two().ilog2()
    );
}

fn shape(mut parts: Triple) -> [u8; 2] {
    parts.sort_unstable();
    [parts[0], parts[1]]
}

fn main() {
    println!(
        "positive labeled triples (a,b,c)/16; reading: distinct, colliding pairs, distinguishable pairs, largest bucket, fixed-width bits for reading"
    );
    count("total", |_| [DEN, 0]);
    count("unordered shape", shape);
    count("four-slot ends", |p| ends(p, 4));
    count("one named lane", |[a, _, _]| [a, 0]);
    count("two named ends", |p| ends(p, DEN.into()));
    count("one lane + rotate", |mut p| {
        let first = p[0];
        p.rotate_left(1);
        let second = p[0];
        assert_eq!(p[1], DEN - first - second);
        [first, second]
    });

    let start = [3, 5, 8];
    let scaled = start.map(|x| 2 * x);
    let near = [4, 4, 8];
    let relabel = [5, 3, 8];
    for (name, raw) in [
        ("start", start),
        ("scale x2", scaled),
        ("deform", near),
        ("swap A/B", relabel),
    ] {
        println!(
            "{name:10} {raw:?}: raw total {}, normalized ends /16 {:?}, ends /4 {:?}",
            raw.iter().sum::<u8>(),
            ends(raw, 16),
            ends(raw, 4)
        );
    }
    assert_eq!(ends(start, 16), ends(scaled, 16));
    assert_eq!(shape(start), shape(relabel));
    assert_ne!(shape(start), shape(near));
    assert_eq!(ends(start, 4), ends(near, 4));
    assert_ne!(ends(start, 16), ends(near, 16));
}
