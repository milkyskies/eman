use std::fs;
use std::path::Path;

/// A line in a .env file — either a key-value entry or a non-data line (comment/blank).
#[derive(Clone)]
enum Line {
    Entry { key: String, value: String, raw: String },
    Other(String),
}

/// Represents a parsed .env file that preserves formatting.
pub struct EnvFile {
    lines: Vec<Line>,
}

impl EnvFile {
    /// Read and parse a .env file. Returns an empty EnvFile if the file doesn't exist.
    pub fn load(path: &Path) -> Result<Self, String> {
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(format!(
                    "{} not found. Run `eman init` to create one.",
                    path.display()
                ));
            }
            Err(e) => return Err(format!("failed to read {}: {e}", path.display())),
        };

        Ok(Self::parse(&content))
    }

    fn parse(content: &str) -> Self {
        let mut lines = Vec::new();

        for raw_line in content.lines() {
            let trimmed = raw_line.trim();

            if trimmed.is_empty() || trimmed.starts_with('#') {
                lines.push(Line::Other(raw_line.to_string()));
                continue;
            }

            if let Some((key, value)) = parse_entry(trimmed) {
                lines.push(Line::Entry {
                    key,
                    value,
                    raw: raw_line.to_string(),
                });
            } else {
                lines.push(Line::Other(raw_line.to_string()));
            }
        }

        Self { lines }
    }

    /// Get a value by key.
    pub fn get(&self, key: &str) -> Option<&str> {
        for line in &self.lines {
            if let Line::Entry { key: k, value, .. } = line {
                if k == key {
                    return Some(value);
                }
            }
        }
        None
    }

    /// Set a key-value pair. Updates in-place if the key exists, appends otherwise.
    pub fn set(&mut self, key: &str, value: &str) {
        let new_raw = format!("{key}={value}");

        for line in &mut self.lines {
            if let Line::Entry {
                key: k,
                value: v,
                raw,
            } = line
            {
                if k == key {
                    *v = value.to_string();
                    *raw = new_raw;
                    return;
                }
            }
        }

        self.lines.push(Line::Entry {
            key: key.to_string(),
            value: value.to_string(),
            raw: new_raw,
        });
    }

    /// Remove a key. Returns true if the key was found and removed.
    pub fn remove(&mut self, key: &str) -> bool {
        let before = self.lines.len();
        self.lines.retain(|line| {
            if let Line::Entry { key: k, .. } = line {
                k != key
            } else {
                true
            }
        });
        self.lines.len() != before
    }

    /// List all keys in file order.
    pub fn keys(&self) -> Vec<&str> {
        self.lines
            .iter()
            .filter_map(|line| {
                if let Line::Entry { key, .. } = line {
                    Some(key.as_str())
                } else {
                    None
                }
            })
            .collect()
    }

    /// Write the env file back to disk, preserving formatting.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let mut output = String::new();
        for (i, line) in self.lines.iter().enumerate() {
            if i > 0 {
                output.push('\n');
            }
            match line {
                Line::Entry { raw, .. } => output.push_str(raw),
                Line::Other(s) => output.push_str(s),
            }
        }
        if !self.lines.is_empty() {
            output.push('\n');
        }
        fs::write(path, &output).map_err(|e| format!("failed to write {}: {e}", path.display()))
    }
}

/// Parse a single env entry line into (key, value).
fn parse_entry(line: &str) -> Option<(String, String)> {
    let line = line.strip_prefix("export ").unwrap_or(line);

    let eq_pos = line.find('=')?;
    let key = line[..eq_pos].trim().to_string();

    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }

    let value_raw = line[eq_pos + 1..].trim();
    let value = unquote(value_raw);

    Some((key, value))
}

/// Remove surrounding quotes from a value if present.
fn unquote(s: &str) -> String {
    if s.len() >= 2 {
        if (s.starts_with('"') && s.ends_with('"'))
            || (s.starts_with('\'') && s.ends_with('\''))
        {
            return s[1..s.len() - 1].to_string();
        }
    }
    s.to_string()
}

/// Find template files in a directory.
pub fn find_templates(dir: &Path) -> Vec<String> {
    let candidates = [
        ".env.example",
        "env.example",
        ".env.sample",
        "env.sample",
        ".env.template",
        "env.template",
    ];

    let mut found = Vec::new();
    for name in &candidates {
        if dir.join(name).is_file() {
            found.push(name.to_string());
        }
    }
    found
}
