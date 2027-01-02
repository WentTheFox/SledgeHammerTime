use std::path::Path;

/// Sets a key in an environment file, replacing its line when there is one
pub fn write_value(path: &Path, key: &str, value: &str) -> std::io::Result<()> {
    let content = std::fs::read_to_string(path).unwrap_or_default();
    let line = format!("{key}={value}");
    let mut found = false;
    let mut lines: Vec<String> = content
        .lines()
        .map(|existing| {
            if existing.starts_with(&format!("{key}=")) {
                found = true;
                line.clone()
            } else {
                existing.to_owned()
            }
        })
        .collect();
    if !found {
        lines.push(line);
    }

    std::fs::write(path, lines.join("\n") + "\n")
}
