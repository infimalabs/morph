/// Binary logarithm of a positive count, in units of 2^-FRACTION.
/// Each squaring truncates the Q63 mantissa; neither receipt rounds via float.
pub(super) fn log2<const FRACTION: u32>(x: u64) -> u64 {
    let whole = x.ilog2();
    let mut mantissa = u128::from(x) << (63 - whole);
    let mut out = u64::from(whole);
    for _ in 0..FRACTION {
        mantissa = (mantissa * mantissa) >> 63;
        out <<= 1;
        if mantissa >= 1 << 64 {
            out |= 1;
            mantissa >>= 1;
        }
    }
    out
}
