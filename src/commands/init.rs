use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::env_file;

pub fn run(
    base_dir: &Path,
    env_filename: &str,
    from: Option<String>,
    empty: bool,
) -> Result<(), String> {
    let target = base_dir.join(env_filename);

    if target.is_file() {
        return Err(format!("{} already exists.", target.display()));
    }

    // Explicit --from flag
    if let Some(template_name) = from {
        let template_path = base_dir.join(&template_name);
        if !template_path.is_file() {
            return Err(format!("template not found: {}", template_path.display()));
        }
        return copy_template(&template_path, &target);
    }

    // --empty flag: skip template detection
    if empty {
        return create_empty(&target);
    }

    // Auto-detect templates
    let templates = env_file::find_templates(base_dir);

    match templates.len() {
        0 => create_empty(&target),
        1 => {
            let template_path = base_dir.join(&templates[0]);
            println!("Found template: {}", templates[0]);
            copy_template(&template_path, &target)
        }
        _ => {
            println!("Multiple templates found:");
            for (i, name) in templates.iter().enumerate() {
                println!("  [{}] {}", i + 1, name);
            }
            print!("Pick one (or 0 for empty): ");
            io::stdout().flush().unwrap();

            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .map_err(|e| format!("failed to read input: {e}"))?;

            let choice: usize = input
                .trim()
                .parse()
                .map_err(|_| "invalid choice".to_string())?;

            if choice == 0 {
                create_empty(&target)
            } else if choice <= templates.len() {
                let template_path = base_dir.join(&templates[choice - 1]);
                copy_template(&template_path, &target)
            } else {
                Err("invalid choice".to_string())
            }
        }
    }
}

fn copy_template(from: &Path, to: &Path) -> Result<(), String> {
    fs::copy(from, to).map_err(|e| format!("failed to copy template: {e}"))?;
    println!("Created {} from {}", to.display(), from.display());
    Ok(())
}

fn create_empty(path: &Path) -> Result<(), String> {
    fs::write(path, "").map_err(|e| format!("failed to create {}: {e}", path.display()))?;
    println!("Created {}", path.display());
    Ok(())
}
