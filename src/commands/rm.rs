use std::path::Path;

use crate::env_file::EnvFile;

pub fn run(base_dir: &Path, env_filename: &str, key: &str) -> Result<(), String> {
    let path = base_dir.join(env_filename);
    let mut env = EnvFile::load(&path)?;

    if env.remove(key) {
        env.save(&path)?;
        println!("Removed {key}");
        Ok(())
    } else {
        Err(format!("{key} not found"))
    }
}
