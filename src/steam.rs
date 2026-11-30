use std::{collections::BTreeMap, fs, path::PathBuf, process::Command};

#[derive(Debug, Clone)]
pub struct Game {
    pub id: u32,
    pub name: String,
}

fn quoted(line: &str) -> Vec<&str> {
    line.split('"').skip(1).step_by(2).collect()
}

pub fn discover() -> Vec<Game> {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else { return vec![] };
    let roots = [home.join(".steam/steam"), home.join(".local/share/Steam"), home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam")];
    let mut games = BTreeMap::new();
    for root in roots {
        let mut libraries = vec![root.clone()];
        if let Ok(vdf) = fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
            for line in vdf.lines() {
                let fields = quoted(line);
                if fields.len() >= 2 && fields[0] == "path" {
                    libraries.push(PathBuf::from(fields[1]));
                }
            }
        }
        for library in libraries {
            let Ok(entries) = fs::read_dir(library.join("steamapps")) else { continue };
            for entry in entries.flatten() {
                let filename = entry.file_name();
                let filename = filename.to_string_lossy();
                let Some(id) = filename.strip_prefix("appmanifest_").and_then(|s| s.strip_suffix(".acf")).and_then(|s| s.parse::<u32>().ok()) else { continue };
                let Ok(manifest) = fs::read_to_string(entry.path()) else { continue };
                let name = manifest.lines().find_map(|line| {
                    let fields = quoted(line);
                    if fields.len() >= 2 && fields[0] == "name" { Some(fields[1].to_owned()) } else { None }
                });
                if let Some(name) = name { games.insert(id, Game { id, name }); }
            }
        }
    }
    let mut games: Vec<_> = games.into_values().collect();
    games.sort_by_key(|g| g.name.to_lowercase());
    games
}

pub fn launch(id: u32) -> std::io::Result<()> {
    let uri = format!("steam://rungameid/{id}");
    let mut child = Command::new("xdg-open").arg(uri).spawn()?;
    std::thread::spawn(move || { let _ = child.wait(); });
    Ok(())
}
