use std::path::Path;

use crate::env_file::EnvFile;

pub fn run(base_dir: &Path, env_filename: &str) -> Result<(), String> {
    let path = base_dir.join(env_filename);
    let env = EnvFile::load(&path)?;

    let keys = env.keys();
    if keys.is_empty() {
        println!("No variables found.");
    } else {
        for key in keys {
            println!("{key}");
        }
    }

    Ok(())
}
