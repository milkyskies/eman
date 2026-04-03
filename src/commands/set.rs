use std::path::Path;

use crate::env_file::EnvFile;

pub fn run(base_dir: &Path, env_filename: &str, pairs: &[String]) -> Result<(), String> {
    let path = base_dir.join(env_filename);
    let mut env = if path.is_file() {
        EnvFile::load(&path)?
    } else {
        return Err(format!(
            "{} not found. Run `eman init` to create one.",
            path.display()
        ));
    };

    for pair in pairs {
        let eq_pos = pair
            .find('=')
            .ok_or_else(|| format!("invalid format: {pair} (expected KEY=VALUE)"))?;

        let key = &pair[..eq_pos];
        let value = &pair[eq_pos + 1..];

        if key.is_empty() {
            return Err(format!("invalid format: {pair} (empty key)"));
        }

        env.set(key, value);
        println!("Set {key}");
    }

    env.save(&path)
}
