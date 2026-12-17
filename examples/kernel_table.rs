//! Compare public calls with independent fixed readouts.
use morph::{
    credit,
    cubic::{CubicStep, Orientation},
    cut, split, turn,
};

// (factor, scale(-3), shares, margin, half cut), first end, pick, first balance.
// The integer oracle used rational allocation, a modular rotor and direct settlement;
// the float oracle used a dyadic cubic bracket and a Cl(1,1) sandwich, not crate calls.
#[rustfmt::skip]
const ORACLE: [([f64; 6], u64, usize, i64); 10] = [
    ([0.4533976515164039,-1.3601929545492117,0.3119570552789534,0.6880429447210467,-0.3760858894420932,0.2696791375615239],5,1,15),
    ([2.2055694304005904,-6.616708291201771,0.6880429447210467,0.3119570552789534,0.3760858894420932,0.783200915499964],11,0,-15),
    ([0.6823278038280193,-2.0469834114840584,0.4055855239837504,0.5944144760162496,-0.18882895203249914,0.37684101082897403],6,1,18),
    ([1.4655712318767682,-4.396713695630305,0.5944144760162496,0.4055855239837504,0.18882895203249914,0.6379078593222209],10,0,-18),
    ([1.,-3.,0.5,0.5,0.,0.5],8,0,-24),
    ([1.,-3.,0.5,0.5,0.,0.5],8,0,-24),
    ([1.3247179572447463,-3.974153871734238,0.5698402909980533,0.4301597090019467,0.13968058199610656,0.6007727666676703],9,0,-21),
    ([0.7548776662466927,-2.2646329987400784,0.4301597090019467,0.5698402909980533,-0.13968058199610656,0.407403367252609],7,1,21),
    ([1.618033988749895,-4.854101966249686,0.6180339887498948,0.38196601125010515,0.2360679774997897,0.6742208878468527],10,0,-18),
    ([0.6180339887498949,-1.8541019662496847,0.38196601125010515,0.6180339887498948,-0.2360679774997897,0.3484417756937055],6,1,18),
];

fn main() {
    for q in -2..=2 {
        for orientation in [Orientation::Forward, Orientation::Reciprocal] {
            let scale = CubicStep::new(f64::from(q), orientation).unwrap().scale();
            let parts = split::shares(scale);
            let transported = cut::transport(0.5, scale).unwrap();
            let [a, b] = parts;
            let mut ends = [0; 2];
            let view = split::Weights::of(&parts)
                .unwrap()
                .partition(16, &mut ends)
                .unwrap();
            let phase = turn::golden(2).wrapping_add(turn::golden(3));
            let rank = turn::rank(phase, view.total());
            let (cell, offset) = view.locate(rank).unwrap();
            let mut balance = [0; 2];
            let pick = credit::serve(&mut balance, view).unwrap();
            credit::settle(&mut balance, view, pick, 1, 3).unwrap();
            let row =
                2 * (q + 2) as usize + usize::from(matches!(orientation, Orientation::Reciprocal));
            let (expected, end, winner, first) = ORACLE[row];
            let actual = [
                scale.factor().unwrap(),
                scale.apply(-3.).unwrap(),
                a,
                b,
                split::margin(scale),
                transported,
            ];
            for (value, reference) in actual.into_iter().zip(expected) {
                assert!(
                    (value - reference).abs() < 5e-14,
                    "{q} {orientation:?}: {value} vs {reference}"
                );
            }
            assert_eq!(
                (ends, phase, rank, cell, offset),
                ([end, 16], 1_663_341_875_487_337_577, 1, 0, 1)
            );
            assert_eq!((pick, balance), (winner, [first, -first]));
            println!(
                "{q} {orientation:?} {a} {transported} {} {phase} {rank} {cell} {offset} {pick} {} {}",
                ends[0], balance[0], balance[1]
            );
        }
    }
}
