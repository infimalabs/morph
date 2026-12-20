use std::{env, fs, path::PathBuf};

mod builds;
mod captures;
mod policy;

fn main() {
    let root = PathBuf::from(env::args_os().nth(1).expect("generated fixture root"));
    fs::create_dir(&root).unwrap();
    captures::run(&root);
    builds::run(&root);
}
