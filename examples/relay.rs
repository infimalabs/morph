//! Transmit a measurement between already-built sibling Rust examples.
use std::error::Error;
use std::ffi::OsString;
use std::fmt::Write;
use std::io::Read;
use std::path::Path;
use std::process::Command;

fn read_reply(cmd: &mut Command) -> Result<String, Box<dyn Error>> {
    let output = cmd.output().map_err(|e| {
        format!("could not launch {:?}: {e}; build examples summary_basis and clock_packet in the same profile", cmd.get_program())
    })?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }
    let mut reply = String::from_utf8(output.stdout)?;
    reply.truncate(reply.trim_end().len());
    Ok(reply)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let file = args.next().ok_or("usage: relay FILE [golden|plastic]")?;
    let clock_arg = args.next().unwrap_or_else(|| OsString::from("golden"));
    let (clock, short) = match clock_arg.to_str() {
        Some("golden") => ("golden", 1),
        Some("plastic") => ("plastic", 2),
        _ => return Err("expected golden or plastic".into()),
    };
    if args.next().is_some() {
        return Err("usage: relay FILE [golden|plastic]".into());
    }
    let enough = std::fs::File::open(&file).and_then(|mut f| f.read_exact(&mut [0; 64]));
    if let Err(e) = enough {
        return Err(format!("need a readable file of at least 64 bytes: {e}").into());
    }
    let exe = std::env::current_exe()?;
    let sibling =
        |name: &str| exe.with_file_name(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let basis = sibling("summary_basis");
    let channel = sibling("clock_packet");
    let packet = read_reply(Command::new(&basis).arg("measure").arg(&file))?;
    println!(
        "Producer: first 64 bytes of {} -> eight cell sums -> {packet}",
        Path::new(&file).display()
    );
    if packet.is_empty()
        || !packet.len().is_multiple_of(2)
        || !packet.bytes().all(|c| c.is_ascii_hexdigit())
    {
        return Err("producer did not send a hex packet".into());
    }
    let mut received = String::with_capacity(packet.len());
    let mut elapsed = 0;
    let mut last = String::new();
    for byte in packet.as_bytes().chunks_exact(2) {
        let hex = std::str::from_utf8(byte)?;
        let value = u8::from_str_radix(hex, 16)?;
        let word =
            read_reply(Command::new(&channel).args(["--encode", clock, "8", &value.to_string()]))?;
        // The receiver sees the clock, byte width and labels, not the input file.
        let reply = read_reply(Command::new(&channel).args(["--decode", clock, "8", &word]))?;
        let decoded: u8 = reply.parse()?;
        for label in word.bytes() {
            elapsed += match label {
                b'A' => short,
                b'B' => short + 1,
                _ => return Err("unexpected label".into()),
            };
        }
        println!("  {hex} -> {word:15} -> {decoded:02x}");
        write!(received, "{decoded:02x}")?;
        last = word;
    }
    if received != packet {
        return Err("packet changed in transit".into());
    }
    let sums = read_reply(Command::new(basis).arg("decode").arg(received))?;
    println!("Receiver: {elapsed} wire ticks, recovered sums {sums}");
    last.pop().ok_or("empty word")?;
    let refusal = Command::new(channel)
        .args(["--decode", clock, "8", &last])
        .output()?;
    if refusal.status.code() != Some(1) {
        return Err("expected ordinary decoder refusal after removing a label".into());
    }
    println!(
        "Negative control: {}",
        String::from_utf8_lossy(&refusal.stderr).trim_end()
    );
    Ok(())
}
