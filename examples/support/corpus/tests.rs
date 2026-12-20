use super::*;
use crate::cache::{entry, hex, path, sha256, verify_raw};
use std::io::Write;
use std::sync::{Barrier, LazyLock};

fn fixture() -> (Manifest, Vec<Object>) {
    static HASH: LazyLock<String> = LazyLock::new(|| {
        hex(&sha256::digest(
            &[sha256::digest(b"abc"), sha256::digest(b"de")].concat(),
        ))
    });
    (
        Manifest {
            name: "test",
            size: 5,
            sha256: &HASH,
            license: "fixture",
            source: Source::Rennes,
        },
        ["abc", "de"]
            .into_iter()
            .map(|file| Object {
                file: file.into(),
                url: file.into(),
                prefix: None,
            })
            .collect(),
    )
}

fn local(object: &Object, out: &mut File, limit: u64) -> io::Result<u64> {
    copy_bounded(&mut object.url.as_bytes(), out, limit)
}

#[test]
fn prefetched_entry_is_a_verified_hit_without_any_transport() {
    with_scratch(|root| {
        let (manifest, objects) = fixture();
        assert!(!entry(root, manifest).exists());
        let dir = sync_with(root, manifest, &objects, local).unwrap();
        assert_eq!(fs::read(dir.join("abc")).unwrap(), b"abc");
        let forbidden = |_: &Object, _: &mut File, _: u64| panic!("transport on cache hit");
        assert_eq!(sync_with(root, manifest, &objects, forbidden).unwrap(), dir);
        fs::write(dir.join("de"), b"xx").unwrap();
        let error = sync_with(root, manifest, &objects, forbidden).unwrap_err();
        assert!(error.to_string().contains(manifest.sha256));
        assert_eq!(fs::read(dir.join("abc")).unwrap(), b"abc");
    });
}

#[test]
fn offline_miss_does_not_create_a_cache_and_oversize_is_not_a_hit() {
    with_scratch(|tmp| {
        let root = tmp.join("missing");
        let manifest = Manifest {
            size: 3,
            ..manifest::RENNES
        };
        let file = &manifest.objects()[0].file;
        let error = path(&root, manifest).unwrap_err();
        assert!(error.to_string().contains(file));
        assert!(!root.exists());

        let dir = entry(&root, manifest);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(file), b"abcd").unwrap();
        let error = path(&root, manifest).unwrap_err();
        assert!(error.to_string().contains("3-byte allowance"));
        assert_eq!(fs::read(dir.join(file)).unwrap(), b"abcd");
    });
}

#[test]
fn valid_raw_bytes_cannot_admit_a_corrupt_prepared_file() {
    with_scratch(|root| {
        let manifest = Manifest {
            size: 3,
            sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ..manifest::HELIOS
        };
        let dir = entry(root, manifest);
        let objects = manifest.objects();
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join(&objects[0].file), b"abc").unwrap();
        let (file, size, _) = cache::derived::outputs(manifest.source)[0];
        fs::write(dir.join(file), vec![0; size as usize]).unwrap();
        let hit = sync_with(root, manifest, &objects, |_, _, _| panic!("refetch"));
        for result in [path(root, manifest), hit] {
            assert!(result.unwrap_err().to_string().contains(file));
        }
    });
}

#[test]
fn losing_publisher_checks_the_winner_instead_of_trusting_its_own_bytes() {
    with_scratch(|root| {
        let (manifest, objects) = fixture();
        let dir = entry(root, manifest);
        let result = sync_with(root, manifest, &objects, |object, file, limit| {
            if object.file == "de" {
                fs::create_dir(&dir)?;
                fs::write(dir.join("abc"), b"abc")?;
                fs::write(dir.join("de"), b"ed")?;
            }
            local(object, file, limit)
        });
        assert!(result.unwrap_err().to_string().contains(manifest.sha256));
        assert_eq!(fs::read(dir.join("de")).unwrap(), b"ed");
        assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    });
}

#[test]
fn a_single_recording_uses_the_file_digest_and_rejects_a_changed_sample() {
    with_scratch(|root| {
        let manifest = Manifest {
            size: 3,
            sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ..manifest::RENNES
        };
        let mut objects = manifest.objects();
        objects[0].url = "abc".into();
        let dir = sync_with(root, manifest, &objects, local).unwrap();
        assert_eq!(path(root, manifest).unwrap(), dir);
        fs::write(dir.join(&objects[0].file), b"abd").unwrap();
        let error = path(root, manifest).unwrap_err();
        assert!(error.to_string().contains("SHA-256"));
    });
}

#[test]
fn an_interruption_short_read_overrun_or_wrong_digest_never_publishes() {
    let root = Stage::new(&std::env::temp_dir(), "morph-corpus-test").unwrap();
    let (manifest, objects) = fixture();
    let overrun =
        |_: &Object, output: &mut File, limit| copy_bounded(&mut &b"abcdef"[..], output, limit);
    assert!(
        sync_with(&root.0, manifest, &objects, overrun)
            .unwrap_err()
            .to_string()
            .contains("allowance")
    );
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 0);
    let mut capped = Vec::new();
    assert!(copy_bounded(&mut &b"abcdef"[..], &mut capped, 5).is_err());
    assert_eq!(capped, b"abcde");

    let interrupted = |object: &Object, output: &mut File, limit| {
        if object.file == "de" {
            output.write_all(b"d")?;
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "interrupted transfer",
            ));
        }
        local(object, output, limit)
    };
    assert!(
        sync_with(&root.0, manifest, &objects, interrupted)
            .unwrap_err()
            .to_string()
            .contains("interrupted transfer")
    );
    let short = |object: &Object, output: &mut File, limit| {
        if object.file == "de" {
            Ok(0)
        } else {
            local(object, output, limit)
        }
    };
    assert!(
        sync_with(&root.0, manifest, &objects, short)
            .unwrap_err()
            .to_string()
            .contains("3 bytes")
    );
    let bad = Manifest {
        sha256: "0000000000000000000000000000000000000000000000000000000000000000000000",
        ..manifest
    };
    let error = sync_with(&root.0, bad, &objects, local)
        .unwrap_err()
        .to_string();
    assert!(error.contains(bad.sha256) && error.contains(manifest.sha256));
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 0);
}

#[test]
fn concurrent_sync_cannot_publish_a_partial_or_use_abandoned_bytes() {
    let root = Stage::new(&std::env::temp_dir(), "morph-corpus-test").unwrap();
    let (manifest, objects) = fixture();
    let abandoned = Stage::new(&root.0, manifest.name).unwrap();
    fs::write(abandoned.0.join("abc"), b"a partial object").unwrap();
    let barrier = Barrier::new(2);
    let dir = entry(&root.0, manifest);
    std::thread::scope(|scope| {
        let sync = || {
            sync_with(&root.0, manifest, &objects, |object, file, limit| {
                if object.file == "abc" {
                    assert!(!dir.exists());
                    barrier.wait();
                }
                local(object, file, limit)
            })
            .unwrap()
        };
        let a = scope.spawn(sync);
        let b = scope.spawn(sync);
        assert_eq!(a.join().unwrap(), dir);
        assert_eq!(b.join().unwrap(), dir);
    });
    drop(abandoned);
    verify_raw(&dir, manifest, &objects).unwrap();
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 1);
}
