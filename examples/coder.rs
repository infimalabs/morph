//! Arithmetic coding with Morph partitions. Every possible byte must have a nonempty issued
//! cell: a sufficient condition is R times each represented cut gap strictly greater than one.
//! Positive weights alone do not suffice. The smoothed, bounded models below meet this margin.
#[path = "coder/study.rs"]
mod adaptive_study;
#[path = "coder/interval.rs"]
mod interval;
#[path = "coder/model.rs"]
mod model;
#[path = "support/patterns.rs"]
mod patterns;
use interval::{HEADER, UNIT, decode, encode};
use model::{Model, partition};
use std::{
    error::Error,
    ffi::OsString,
    fs,
    io::{self, Write},
    path::Path,
    process::{Command, Stdio},
};

#[path = "support/snapshot.rs"]
pub mod snapshot;

type Result<T, E = Box<dyn Error>> = std::result::Result<T, E>;
const FIELD_RECORDS: &str = "examples/support/snapshot/field-records.txt";

fn gzip_size(data: &[u8]) -> Result<u64> {
    let mut child = Command::new("gzip")
        .args(["-n", "-6", "-c"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().unwrap();
    std::thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(data));
        let size = io::copy(&mut child.stdout.take().unwrap(), &mut io::sink());
        if !child.wait()?.success() {
            return Err("gzip reference failed".into());
        }
        writer.join().unwrap()?;
        Ok(size?)
    })
}
fn study(path: &Path) -> Result<()> {
    let data = snapshot::read(path)?;
    println!(
        "{}: {} raw bytes; gzip -6: {} bytes",
        path.display(),
        data.len(),
        gzip_size(&data)?
    );
    compare(&data)
}
fn compare(data: &[u8]) -> Result<()> {
    println!("  model       frame B   code bits    issued bits      real bits  issued-real bits");
    for (label, kind) in [
        ("even", Model::Even),
        ("global", Model::Global),
        ("previous", Model::Previous),
        ("mix:70", Model::Mix(70)),
    ] {
        let packet = encode::<true>(data, kind)?;
        let mut i = 0;
        decode(&packet.frame, |b| {
            assert_eq!(data[i], b);
            i += 1;
            Ok(())
        })?;
        assert_eq!(i, data.len());
        assert_eq!(
            packet.frame.len() as u64,
            HEADER as u64 + packet.bits.div_ceil(8)
        );
        assert!(packet.width > UNIT / 4 && packet.width <= UNIT);
        println!(
            "  {label:8} {:10} {:11} {:14.5} {:14.5} {:+17.5}  exact",
            packet.frame.len(),
            packet.bits,
            packet.issued,
            packet.real,
            packet.issued - packet.real
        );
    }
    Ok(())
}
fn edges() -> Result<()> {
    let weights = [3., 2., 3.];
    let cell = |r| partition(&weights, r, &mut [0; 3]).range(1).unwrap();
    assert_eq!(cell(5), 2..3);
    assert_eq!(cell(4), 2..2);
    println!(
        "weights [3,2,3]: R=5 byte 0x01 gets [2,3); R=4 gets [2,2): {}",
        interval::refusal(cell(4), 1)
    );
    // Two adjacent binary64 results for expm1(5/32): Darwin libm and a rational series enclosure.
    let rank = 188_439_241;
    let owner = |p: f64| {
        partition(&[p, 1. - p], 1_114_244_163, &mut [0; 2])
            .locate(rank)
            .unwrap()
            .0
    };
    let owners = [0x3fc5_a5ac_59b9_63ca, 0x3fc5_a5ac_59b9_63cb].map(|u| owner(f64::from_bits(u)));
    assert_eq!(owners, [1, 0]);
    println!(
        "expm1(5/32): local bits {:016x}; one ulp changes rank {rank} from byte {} to {}",
        (5. / 32_f64).exp_m1().to_bits(),
        owners[0],
        owners[1]
    );
    let data: Vec<_> = (0..=255).collect();
    let even = encode::<true>(&data, Model::Even)?;
    let adaptive = encode::<true>(&data, Model::Global)?;
    assert!(adaptive.bits > even.bits);
    println!(
        "one of each byte: global {} code bits, even {} (including termination, excluding header and pad)",
        adaptive.bits, even.bits
    );
    Ok(())
}
fn parse(s: &std::ffi::OsStr) -> Result<Model> {
    match s.to_str() {
        Some("even") => Ok(Model::Even),
        Some("global") => Ok(Model::Global),
        Some("previous") => Ok(Model::Previous),
        Some("adaptive") => Ok(Model::Adaptive),
        Some(m) if m.starts_with("mix:") => {
            let p: u8 = m[4..].parse()?;
            if p <= 100 {
                Ok(Model::Mix(p))
            } else {
                Err("mix percentage exceeds 100".into())
            }
        }
        _ => Err("model must be even, global, previous, adaptive or mix:0..100".into()),
    }
}
fn main() -> Result<()> {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [cmd, model, path] if cmd == "pack" => io::stdout()
            .lock()
            .write_all(&encode::<false>(&snapshot::read(path)?, parse(model)?)?.frame)?,
        [cmd, path] if cmd == "unpack" => {
            let mut out = io::BufWriter::new(io::stdout().lock());
            decode(&fs::read(path)?, |b| out.write_all(&[b]))?;
            out.flush()?;
        }
        [cmd] if cmd == "--adaptive-study" => adaptive_study::run(Path::new(FIELD_RECORDS))?,
        [cmd, path] if cmd == "--adaptive-study" => adaptive_study::run(Path::new(path))?,
        [] => {
            edges()?;
            study(Path::new(FIELD_RECORDS))?;
            for (name, pixels) in patterns::planes() {
                println!("{name}: {} raw bytes", pixels.len());
                compare(&pixels)?;
            }
        }
        [path] => {
            edges()?;
            study(Path::new(path))?;
        }
        _ => {
            return Err(
                "usage: coder [FILE] | --adaptive-study [FILE] | pack MODEL FILE | unpack FRAME"
                    .into(),
            );
        }
    }
    Ok(())
}
