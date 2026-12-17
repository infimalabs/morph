//! HOST.MODE: causal policy kernels only. Input is one aligned charge per line;
//! `?` means an unusable receipt, `reset` a new tape. No outcomes or actuator.
use morph::experimental::pump;
use std::io::{self, BufRead};

const REFLECT: &str = "reflect";

fn main() {
    let mut state = 1.0;
    let mut ordinary = REFLECT;
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        if line == "reset" || line == "?" {
            state = 1.0;
            ordinary = REFLECT;
            if line == "?" {
                println!("none none none");
            }
            continue;
        }
        let charge: i8 = line.parse().expect("expected an integer charge");
        ordinary = match charge {
            -2 => "compress",
            0 => REFLECT,
            2 => "expand",
            -1 | 1 => ordinary,
            _ => panic!("charge outside the two-child model"),
        };
        let mode = if let Some(next) = pump::tick(state, f64::from(charge)) {
            state = next;
            if state >= 1.35 {
                "expand"
            } else if state > 0.0 && state <= 0.8 {
                "compress"
            } else {
                REFLECT
            }
        } else {
            state = 1.0;
            "none"
        };
        println!("none {ordinary} {mode}");
    }
}
