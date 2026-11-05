use std::fs;
use std::io::Result;
use std::path::Path;

const DEFAULT_SOUL: &str = include_str!("../assets/SOUL.md");

pub fn load(dir: &Path) -> Result<String> {
    let path = dir.join("SOUL.md");

    if !path.exists() {
        fs::create_dir_all(dir)?;
        fs::write(&path, DEFAULT_SOUL)?;
    }

    fs::read_to_string(path)
}
