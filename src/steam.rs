use std::{collections::BTreeMap, fs, path::PathBuf, process::Command};

#[derive(Debug, Clone)]
pub struct Game {
    pub id: u32,
    pub name: String,
}

fn quoted_pair(line: &str) -> Option<(String, String)> {
    let mut chars = line.trim_start().chars();
    let quoted = |chars: &mut std::str::Chars<'_>| {
        if chars.find(|ch| !ch.is_whitespace())? != '"' {
            return None;
        }
        let mut value = String::new();
        while let Some(ch) = chars.next() {
            match ch {
                '"' => return Some(value),
                '\\' => match chars.next()? {
                    escaped @ ('"' | '\\') => value.push(escaped),
                    other => {
                        value.push('\\');
                        value.push(other);
                    }
                },
                other => value.push(other),
            }
        }
        None
    };
    Some((quoted(&mut chars)?, quoted(&mut chars)?))
}

pub fn discover() -> Vec<Game> {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return vec![];
    };
    let roots = [
        home.join(".steam/steam"),
        home.join(".local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ];
    let mut games = BTreeMap::new();
    for root in roots {
        let mut libraries = vec![root.clone()];
        if let Ok(vdf) = fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
            for line in vdf.lines() {
                if let Some((key, path)) = quoted_pair(line) {
                    if key == "path" {
                        libraries.push(PathBuf::from(path));
                    }
                }
            }
        }
        for library in libraries {
            let Ok(entries) = fs::read_dir(library.join("steamapps")) else {
                continue;
            };
            for entry in entries.flatten() {
                let filename = entry.file_name();
                let filename = filename.to_string_lossy();
                let Some(id) = filename
                    .strip_prefix("appmanifest_")
                    .and_then(|s| s.strip_suffix(".acf"))
                    .and_then(|s| s.parse::<u32>().ok())
                else {
                    continue;
                };
                let Ok(manifest) = fs::read_to_string(entry.path()) else {
                    continue;
                };
                let name = manifest.lines().find_map(|line| {
                    let (key, value) = quoted_pair(line)?;
                    (key == "name").then_some(value)
                });
                if let Some(name) = name {
                    games.insert(id, Game { id, name });
                }
            }
        }
    }
    let mut games: Vec<_> = games.into_values().collect();
    games.sort_by_key(|g| g.name.to_lowercase());
    games
}

pub fn launch(id: u32) -> Result<(), String> {
    let uri = format!("steam://rungameid/{id}");
    let status = Command::new("xdg-open")
        .arg(uri)
        .status()
        .map_err(|err| err.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(status.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::quoted_pair;

    #[test]
    fn reads_escaped_steam_manifest_fields() {
        assert_eq!(
            quoted_pair(r#"  "name" "A \"quoted\" game" "#),
            Some(("name".into(), r#"A "quoted" game"#.into())),
        );
        assert_eq!(
            quoted_pair(r#"   "path" "/mnt/Steam Library" "#),
            Some(("path".into(), "/mnt/Steam Library".into())),
        );
        assert_eq!(quoted_pair(r#"  "name" "incomplete"#), None);
    }
}
