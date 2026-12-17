use std::{error::Error, fs};

/// A file's path and the bytes of each line, including its line ending.
type Files = Vec<(String, Vec<u64>)>;

/// Nonempty UTF-8 files directly inside each folder, sorted within that folder.
pub(super) fn load(folders: &[String]) -> Result<Files, Box<dyn Error>> {
    let mut files = Vec::new();
    for folder in folders {
        let entries = fs::read_dir(folder).map_err(|error| format!("{folder}: {error}"))?;
        let mut paths = entries
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        for path in paths
            .into_iter()
            .filter(|path| crate::snapshot::is_file(path))
        {
            let Ok(text) = crate::snapshot::text(&path) else {
                continue;
            };
            if !text.is_empty() {
                let lines = text.split_inclusive('\n').map(|line| line.len() as u64);
                files.push((path.display().to_string(), lines.collect()));
            }
        }
    }
    Ok(files)
}
