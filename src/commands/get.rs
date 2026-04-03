use std::path::Path;

use crate::env_file::EnvFile;

pub fn run(base_dir: &Path, env_filename: &str, key: &str, reveal: bool) -> Result<(), String> {
    let path = base_dir.join(env_filename);
    let env = EnvFile::load(&path)?;

    match env.get(key) {
        Some(value) => {
            if reveal {
                println!("{key}={value}");
            } else {
                println!("{key}=******");
            }
            Ok(())
        }
        None => Err(format!("{key} not found")),
    }
}
