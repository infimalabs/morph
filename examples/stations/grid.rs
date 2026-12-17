//! One fixed column order across the experiments. Use exact dyadic steps when possible;
//! otherwise the nearest odd multiple of 2^-64, including the kernel's golden and plastic steps.
use morph::turn::{golden, plastic};
use std::fmt::Display;

pub(super) fn run<T: Display>(measure: &str, mut probe: impl FnMut(f64, u64) -> T) -> bool {
    if std::env::args_os().len() != 2
        || std::env::args_os().nth(1).as_deref() != Some(std::ffi::OsStr::new("--stations"))
    {
        return false;
    }
    let grid = [
        ("gold", golden(1)),
        ("plastic", plastic(1).0),
        ("supergold", 0xaead08f297c4cbcb),
        ("supersilver", 0x7411de55589de023),
        ("unity", 0),
        ("1/2", 1 << 63),
        ("3/5", 0x9999999999999999),
        ("8/13", 0x9d89d89d89d89d89),
        ("5/8", 0xa000000000000000),
        ("3/4", 0xc000000000000000),
        ("1/sqrt2", 0xb504f333f9de6485),
        ("1/sqrt3", 0x93cd3a2c8198e269),
        ("1/Lehmer", 0xd9a2964672692827),
    ];
    println!("{measure}");
    for (name, k) in grid {
        let x = if k == 0 {
            1.
        } else {
            k as f64 / 18446744073709551616.
        };
        print!("  {name}={}", probe(x, k));
    }
    println!();
    true
}
