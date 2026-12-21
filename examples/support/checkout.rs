//! Repository paths for targets owned by the checkout package.
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub(crate) fn root() -> &'static Path {
    // Cargo runs tests in the selected package, not necessarily the build tree.
    #[cfg(test)]
    static ROOT: LazyLock<PathBuf> = LazyLock::new(|| {
        let mut package = std::env::current_dir().unwrap();
        assert!(package.pop());
        package
    });
    #[cfg(not(test))]
    static ROOT: LazyLock<PathBuf> = LazyLock::new(command_root);
    &ROOT
}

// `cargo run` supplies the package even with a separate target directory.
// A directly launched example normally lives inside the checkout's target tree.
#[cfg(not(test))]
fn command_root() -> PathBuf {
    if let Some(package) = std::env::var_os("CARGO_MANIFEST_DIR") {
        return Path::new(&package).parent().unwrap().to_owned();
    }
    let exe = std::env::current_exe().unwrap();
    let cwd = std::env::current_dir().unwrap();
    exe.ancestors()
        .chain(cwd.ancestors())
        .find(|dir| dir.join("tests/Cargo.toml").is_file() && dir.join("Cargo.toml").is_file())
        .expect("run the example from the Morph checkout")
        .to_owned()
}
