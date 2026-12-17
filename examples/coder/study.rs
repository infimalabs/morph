use super::interval::{Encoded, HEADER, UNIT, decode, encode};
use super::model::Model;
use super::{Path, Result, snapshot};

const BLOCK: usize = 8_192;
const MODELS: [(&str, Model); 5] = [
    ("even", Model::Even),
    ("global", Model::Global),
    ("previous", Model::Previous),
    ("mix:70", Model::Mix(70)),
    ("adaptive", Model::Adaptive),
];

fn repeating() -> impl Iterator<Item = u8> {
    (0..16).cycle().take(BLOCK)
}

fn noise() -> impl Iterator<Item = u8> {
    let mut state = 0xdcb4_0cc1_c30f_a911_u64;
    (0..BLOCK).map(move |_| {
        // SplitMix64; retain the high byte. Fixed seed, not a security source.
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 56) as u8
    })
}

fn switches() -> Vec<u8> {
    repeating().chain(noise()).chain(repeating()).collect()
}

fn golden() -> Vec<u8> {
    (0..BLOCK)
        .scan((1_u8, 0_u8), |(a, b), _| {
            let out = *a;
            (*a, *b) = (a.wrapping_add(*b), *a);
            Some(out)
        })
        .collect()
}

fn checked(data: &[u8], model: Model) -> Result<Encoded> {
    let packet = encode::<true>(data, model)?;
    let mut expected = data.iter().copied();
    decode(&packet.frame, |decoded| {
        assert_eq!(Some(decoded), expected.next());
        Ok(())
    })?;
    assert!(expected.next().is_none());
    assert_eq!(
        packet.frame.len() as u64,
        HEADER as u64 + packet.bits.div_ceil(8)
    );
    assert!(packet.width > UNIT / 4 && packet.width <= UNIT);
    Ok(packet)
}

fn compare(label: &str, data: &[u8]) -> Result<()> {
    println!("{label}: {} source bytes", data.len());
    for (name, model) in MODELS {
        let packet = checked(data, model)?;
        let work = packet.work;
        let scored = work.choices.iter().sum::<usize>();
        println!(
            "  {name:<8} frame={} B predictor={} B [even/global/previous]={:?} switches={} extra ratio divisions={} score updates={}",
            packet.frame.len(),
            work.state_bytes,
            work.choices,
            work.switches,
            2 * scored,
            3 * scored,
        );
    }
    Ok(())
}

pub(super) fn run(path: &Path) -> Result<()> {
    println!(
        "Full frames include the existing five-byte header and padding. Predictor bytes include the allocated histograms, not I/O buffers. Decision work is additional to histogram maintenance and interval coding."
    );
    compare(
        &format!("prose ({})", path.display()),
        &snapshot::read(path)?,
    )?;
    compare("repeating binary", &repeating().collect::<Vec<_>>())?;
    compare("pseudorandom binary", &noise().collect::<Vec<_>>())?;
    compare("repeat/noise/repeat", &switches())?;
    compare("golden modulo 256", &golden())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Predictor;

    #[test]
    fn independent_decoder_recovers_edges_and_regime_changes() -> Result<()> {
        let all: Vec<_> = (0..=255).collect();
        let repeat = vec![255; BLOCK]; // crosses both histogram rescale thresholds
        for data in [&[][..], &all, &repeat, &switches()] {
            let result = checked(data, Model::Adaptive)?;
            assert_eq!(result.frame[0], 104);
            assert_eq!(result.work.choices.iter().sum::<usize>(), data.len());
        }
        Ok(())
    }

    #[test]
    fn complete_packets_restart_at_either_change() -> Result<()> {
        assert_eq!(checked(b"A", Model::Even)?.frame, b"\0\x01\0\0\0A\x40");
        let tape = switches();
        for (_, model) in MODELS {
            let whole = checked(&tape, model)?;
            let mut split = 0;
            // Read the last block first: no prefix and no inherited histogram.
            for block in tape.rchunks_exact(BLOCK) {
                let packet = checked(block, model)?;
                split += packet.frame.len();
            }
            println!(
                "id={} whole={} split={split} predictor={}",
                model.id(),
                whole.frame.len(),
                whole.work.state_bytes
            );
        }
        Ok(())
    }

    #[test]
    fn pre_adaptive_frames_decode_and_reencode_byte_for_byte() -> Result<()> {
        for (model, hex) in [
            (Model::Even, "000b000000616272616361646162726140"),
            (Model::Global, "010b000000616310694a8cf54d24df"),
            (Model::Previous, "020b0000006162726163fd682da3e9b8"),
            (Model::Mix(70), "490b0000006162a1ca635b6d58007cb0"),
        ] {
            let prior: Vec<_> = (0..hex.len())
                .step_by(2)
                .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
                .collect();
            let mut read = Vec::new();
            decode(&prior, |byte| {
                read.push(byte);
                Ok(())
            })?;
            assert_eq!(read, b"abracadabra");
            assert_eq!(encode::<false>(&read, model)?.frame, prior);
        }
        Ok(())
    }

    #[test]
    fn repeat_noise_repeat_changes_the_choice_from_decoded_history() {
        let mut model = Predictor::new(Model::Adaptive);
        assert_eq!(model.choice(), Some(0));
        for byte in repeating() {
            model.learn(byte);
        }
        assert_eq!(model.choice(), Some(2));
        for byte in noise() {
            model.learn(byte);
        }
        assert_eq!(model.choice(), Some(0));
        for byte in repeating() {
            model.learn(byte);
        }
        assert_eq!(model.choice(), Some(2));
    }

    #[test]
    fn after_rescaling_all_cells_remain_nonempty_and_invertible() {
        let mut model = Predictor::new(Model::Adaptive);
        for _ in 0..BLOCK {
            model.learn(255);
        }
        let dist = model.distribution();
        let width = UNIT / 4 + 1;
        for byte in 0..=255 {
            let (cell, ..) = dist.cell(byte, width);
            assert!(!cell.is_empty());
            assert_eq!(dist.locate(cell.start, width), (byte, cell));
        }
    }
}
