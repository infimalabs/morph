use super::{Frame, N, packet, shape};
use std::error::Error;
use std::io::Read;

fn send(mass: [i32; N + 1], sums: [i32; N + 1]) {
    let f = Frame { mass, sums };
    let (_, id) = f.choose(|_, _, _, _| ());
    for byte in packet::pack(&f, &shape(id), id).bytes() {
        print!("{byte:02x}");
    }
    println!();
}

pub(super) fn run(
    mode: &str,
    mut args: impl Iterator<Item = String>,
    mass: [i32; N + 1],
) -> Result<(), Box<dyn Error>> {
    match mode {
        "measure" => {
            let path = args
                .next()
                .ok_or("expected one file with at least 64 bytes")?;
            if args.next().is_some() {
                return Err("expected one input file".into());
            }
            let mut input = [0u8; 64];
            std::fs::File::open(path)?.read_exact(&mut input)?;
            let mut sums = [0; N + 1];
            for (i, span) in mass.windows(2).enumerate() {
                sums[i + 1] = sums[i]
                    + input[span[0] as usize..span[1] as usize]
                        .iter()
                        .map(|&b| i32::from(b))
                        .sum::<i32>();
            }
            send(mass, sums);
        }
        "encode" => {
            let mut sums = [0; N + 1];
            for i in 0..N {
                let value = args
                    .next()
                    .ok_or("expected eight cell sums")?
                    .parse::<i32>()?;
                if !(0..=255 * (mass[i + 1] - mass[i])).contains(&value) {
                    return Err("cell sum outside its byte-sample range".into());
                }
                sums[i + 1] = sums[i] + value;
            }
            if args.next().is_some() {
                return Err("expected eight cell sums".into());
            }
            send(mass, sums);
        }
        "decode" => {
            let hex = args.next().ok_or("expected one hex frame")?;
            if args.next().is_some() || !hex.is_ascii() || hex.len() > 64 || hex.len() % 2 != 0 {
                return Err("expected one hex frame, up to 32 bytes".into());
            }
            let mut bytes = [0; 32];
            for (i, slot) in bytes[..hex.len() / 2].iter_mut().enumerate() {
                *slot = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16)?;
            }
            let sums =
                packet::unpack(&bytes[..hex.len() / 2], &mass).ok_or("invalid summary frame")?;
            println!("{sums:?}");
        }
        _ => {
            return Err(
                "use measure FILE, encode SUM... or decode HEX, or no arguments for controls"
                    .into(),
            );
        }
    }
    Ok(())
}
