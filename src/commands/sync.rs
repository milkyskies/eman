use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn pull(root_only: bool, dry_run: bool) -> Result<(), String> {
    let main_tree = get_main_worktree()?;
    let current_tree = get_current_worktree()?;

    if main_tree == current_tree {
        return Err("Not in a worktree — already in the main working tree.\nUse `eman push <path>` to push envs to a worktree.".to_string());
    }

    sync_from_to(&main_tree, &current_tree, root_only, dry_run)
}

pub fn push(target: &str, root_only: bool, dry_run: bool) -> Result<(), String> {
    let main_tree = get_main_worktree()?;

    if target == "all" {
        return sync_to_all(&main_tree, root_only, dry_run);
    }

    let target_path = fs::canonicalize(target)
        .map_err(|e| format!("invalid path '{}': {e}", target))?;
    sync_from_to(&main_tree, &target_path, root_only, dry_run)
}

fn sync_to_all(main_tree: &Path, root_only: bool, dry_run: bool) -> Result<(), String> {
    let worktrees = get_all_worktrees()?;
    let others: Vec<_> = worktrees.iter().filter(|w| *w != main_tree).collect();

    if others.is_empty() {
        println!("No other worktrees found.");
        return Ok(());
    }

    for worktree in &others {
        println!("=== {} ===", worktree.display());
        sync_from_to(main_tree, worktree, root_only, dry_run)?;
        println!();
    }

    Ok(())
}

fn sync_from_to(source: &Path, dest: &Path, root_only: bool, dry_run: bool) -> Result<(), String> {
    println!("From: {}", source.display());
    println!("To:   {}", dest.display());

    let env_files = find_env_files(source, root_only)?;

    if env_files.is_empty() {
        println!("No .env files found.");
        return Ok(());
    }

    for src in &env_files {
        let relative = src
            .strip_prefix(source)
            .map_err(|e| format!("path error: {e}"))?;
        let dest_file = dest.join(relative);

        if dry_run {
            println!("  (dry-run) {}", relative.display());
        } else {
            if let Some(parent) = dest_file.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("failed to create dir {}: {e}", parent.display()))?;
            }
            fs::copy(src, &dest_file)
                .map_err(|e| format!("failed to copy {}: {e}", src.display()))?;
            println!("  Copied {}", relative.display());
        }
    }

    let action = if dry_run { "would copy" } else { "copied" };
    println!("{} {} file(s).", action, env_files.len());

    Ok(())
}

fn get_main_worktree() -> Result<PathBuf, String> {
    let output = Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .output()
        .map_err(|e| format!("failed to run git: {e}"))?;

    if !output.status.success() {
        return Err("not in a git repository".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        if let Some(path) = line.strip_prefix("worktree ") {
            return Ok(PathBuf::from(path));
        }
    }

    Err("could not determine main worktree".to_string())
}

fn get_current_worktree() -> Result<PathBuf, String> {
    let output = Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|e| format!("failed to run git: {e}"))?;

    if !output.status.success() {
        return Err("not in a git repository".to_string());
    }

    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(PathBuf::from(path))
}

fn get_all_worktrees() -> Result<Vec<PathBuf>, String> {
    let output = Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .output()
        .map_err(|e| format!("failed to run git: {e}"))?;

    if !output.status.success() {
        return Err("not in a git repository".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut worktrees = Vec::new();
    for line in stdout.lines() {
        if let Some(path) = line.strip_prefix("worktree ") {
            worktrees.push(PathBuf::from(path));
        }
    }

    Ok(worktrees)
}

fn find_env_files(dir: &Path, root_only: bool) -> Result<Vec<PathBuf>, String> {
    let mut results = Vec::new();

    if root_only {
        collect_env_files_in_dir(dir, &mut results);
    } else {
        collect_env_files_recursive(dir, &mut results);
    }

    Ok(results)
}

fn collect_env_files_in_dir(dir: &Path, results: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && is_real_env_file(&path) {
            results.push(path);
        }
    }
}

fn collect_env_files_recursive(dir: &Path, results: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.')
                || name == "node_modules"
                || name == "target"
                || name == "vendor"
                || name == "dist"
                || name == "build"
            {
                continue;
            }
            collect_env_files_recursive(&path, results);
        } else if is_real_env_file(&path) {
            results.push(path);
        }
    }
}

fn is_real_env_file(path: &Path) -> bool {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    if !name.starts_with(".env") {
        return false;
    }

    let skip_suffixes = ["example", "sample", "template"];
    for suffix in &skip_suffixes {
        if name.ends_with(suffix) {
            return false;
        }
    }

    true
}
