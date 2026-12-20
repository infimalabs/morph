use super::*;
use std::{fmt::Write as _, fs};

const FIXTURE: Manifest = Manifest {
    name: "synthetic-arctic",
    size: 661_544,
    sha256: "aa04addf2b11353060152cb62c9697e5cde27226f9207385024f920fea988e81",
    license: "synthetic fixture",
    ..ARCTIC
};

fn wave() -> Vec<u8> {
    let samples = 32 * FRAME;
    let size = (2 * samples) as u32;
    let mut bytes = Vec::with_capacity(44 + size as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + size).to_le_bytes());
    bytes
        .extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data");
    bytes.extend_from_slice(&size.to_le_bytes());
    for i in 0..samples {
        bytes.extend_from_slice(&(((i % 64) as i16 - 32) * 256).to_le_bytes());
    }
    bytes
}

#[test]
fn prefetch_first_use_and_offline_replay_agree_without_network() {
    acquire::with_scratch(|tmp| {
        let prefetch = tmp.join("prefetch");
        let first_use = tmp.join("first use");
        let objects = FIXTURE.objects();
        let wave = wave();
        let mut onsets = String::new();
        for frame in 1..=32 {
            writeln!(onsets, "0.{:02} 0 t", 2 * frame).unwrap();
        }
        let bytes = |name: &str| -> &[u8] {
            let (stem, ext) = name.rsplit_once('.').unwrap();
            if ext == "wav" {
                return &wave;
            }
            match stem.as_bytes().last().unwrap() {
                b'1' | b'2' => b"0.64 0 aa\n",
                b'3' | b'4' => b"0.64 0 pau\n",
                _ => onsets.as_bytes(),
            }
        };
        let sync = |root: &Path, manifest: Manifest| {
            acquire::sync_with(root, manifest, &objects, |object, out, limit| {
                cache::copy_bounded(&mut bytes(&object.file), out, limit)
            })
        };
        let prefetched = sync(&prefetch, FIXTURE).unwrap();
        let mut first_report = Vec::new();
        let args =
            |flag: &str, dir: &Path| [flag.into(), dir.as_os_str().into(), "--untimed".into()];
        assert_eq!(
            replay(
                &args("--fetch", &first_use),
                FIXTURE,
                sync,
                &mut first_report
            ),
            ExitCode::SUCCESS
        );
        let fetched = cache::path(&first_use, FIXTURE).unwrap();
        assert_ne!(fetched, prefetched);
        for object in &objects {
            let expected = bytes(&object.file);
            assert_eq!(fs::read(prefetched.join(&object.file)).unwrap(), expected);
            assert_eq!(fs::read(fetched.join(&object.file)).unwrap(), expected);
        }

        let forbidden = |_: &Path, _: Manifest| panic!("offline replay attempted to sync");
        let mut offline_report = Vec::new();
        assert_eq!(
            replay(
                &args("--cache", &prefetched),
                FIXTURE,
                forbidden,
                &mut offline_report
            ),
            ExitCode::SUCCESS
        );
        assert_eq!(first_report, offline_report);
        let report = std::str::from_utf8(&offline_report).unwrap();
        let counts: Vec<_> = report
            .lines()
            .filter_map(|line| {
                let (row, _) = line.rsplit_once(';')?;
                matches!(row.as_bytes().first(), Some(b'1' | b'3')).then_some(row)
            })
            .collect();
        assert_eq!(
            counts,
            [
                "1; continuation; 14",
                "1; consonant onset; 22",
                "1; other; 12",
                "3; continuation; 8",
                "3; consonant onset; 20",
                "3; other; 12",
            ]
        );

        let hit = |root: &Path, manifest: Manifest| {
            acquire::sync_with(root, manifest, &objects, |_, _, _| {
                panic!("a verified hit called the transport")
            })
        };
        let mut hit_report = Vec::new();
        assert_eq!(
            replay(&args("--fetch", &first_use), FIXTURE, hit, &mut hit_report),
            ExitCode::SUCCESS
        );
        assert_eq!(hit_report, offline_report);
    });
}
