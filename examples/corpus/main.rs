//! Sync or inspect a named checkout replay corpus.
#[path = "../support/corpus/acquire.rs"]
mod acquire;
#[path = "../support/corpus.rs"]
mod cache;

use cache::manifest::{
    ARCTIC, BATTERY, FAULTS, HELIOS, MOTION, Manifest, NASA, OCCUPANCY, RENNES, SEATTLE, TRACE,
};
use std::{
    ffi::{OsStr, OsString},
    path::Path,
    process::ExitCode,
};

const CORPORA: [Manifest; 10] = [
    ARCTIC, OCCUPANCY, TRACE, RENNES, BATTERY, FAULTS, HELIOS, NASA, SEATTLE, MOTION,
];

fn named(name: &OsStr) -> Option<Manifest> {
    CORPORA.into_iter().find(|corpus| name == corpus.name)
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    run(&args)
}

fn run(args: &[OsString]) -> ExitCode {
    match args {
        [command] if command == "list" => {
            for m in CORPORA {
                println!(
                    "{}: {} bytes; SHA-256 {}; {}",
                    m.name, m.size, m.sha256, m.license
                );
                for object in m.objects() {
                    println!("  {}", object.url);
                }
            }
        }
        [command, root, name] if command == "sync" || command == "path" => {
            let Some(m) = named(name) else {
                eprintln!("unknown corpus: {}", name.to_string_lossy());
                return ExitCode::from(2);
            };
            if let Err(e) = access(Path::new(root), m, command == "sync") {
                eprintln!("{}: {e}", m.name);
                return ExitCode::FAILURE;
            }
        }
        _ => {
            eprintln!("usage: corpus list | sync ROOT NAME | path ROOT NAME");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

fn access(root: &Path, manifest: Manifest, download: bool) -> std::io::Result<()> {
    let path = if download {
        acquire::sync(root, manifest)?
    } else {
        cache::path(root, manifest)?
    };
    println!("{}", path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_without_name_is_a_usage_error() {
        acquire::with_scratch(|dir| {
            // A regular file prevents a regression from reaching the downloader.
            let root = dir.join("not-a-directory");
            std::fs::write(&root, []).unwrap();
            assert_eq!(
                run(&["sync".into(), root.into_os_string()]),
                ExitCode::from(2)
            );
        });
    }
}
