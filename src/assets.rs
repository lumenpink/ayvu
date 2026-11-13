//! Embedded and dynamic XDG character and backdrop packs for Ayvu

use crate::character::{clean_or_extract_svg, Anchor, CharacterManifest, CharacterPack};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Retorna a lista de diretórios de busca de dados ordenados pela especificação XDG Base Directory
pub fn get_xdg_data_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    // 1. XDG_DATA_HOME (default: ~/.local/share)
    if let Ok(val) = std::env::var("XDG_DATA_HOME") {
        if !val.trim().is_empty() {
            dirs.push(PathBuf::from(val).join("ayvu"));
        }
    } else if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            dirs.push(
                PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("ayvu"),
            );
        }
    }

    // 2. XDG_DATA_DIRS (default: /usr/local/share/:/usr/share/)
    if let Ok(val) = std::env::var("XDG_DATA_DIRS") {
        if !val.trim().is_empty() {
            for entry in val.split(':') {
                let trimmed = entry.trim();
                if !trimmed.is_empty() {
                    dirs.push(PathBuf::from(trimmed).join("ayvu"));
                }
            }
        }
    } else {
        dirs.push(PathBuf::from("/usr/local/share").join("ayvu"));
        dirs.push(PathBuf::from("/usr/share").join("ayvu"));
    }

    // 3. Fallback de desenvolvimento local
    let local_assets = PathBuf::from("assets");
    if !dirs.contains(&local_assets) {
        dirs.push(local_assets);
    }

    dirs
}

/// Descobre dinamicamente pacotes de personagens externos nos diretórios XDG
pub fn discover_external_characters() -> Vec<CharacterPack> {
    let mut packs = Vec::new();
    let mut discovered_ids = std::collections::HashSet::new();

    for base in get_xdg_data_dirs() {
        let chars_dir = base.join("characters");
        if chars_dir.is_dir() {
            if let Ok(entries) = fs::read_dir(&chars_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        let manifest_path = path.join("manifest.json");
                        if manifest_path.is_file() {
                            if let Ok(content) = fs::read_to_string(&manifest_path) {
                                if let Ok(manifest) =
                                    serde_json::from_str::<CharacterManifest>(&content)
                                {
                                    let id_lower = manifest.id.to_lowercase();
                                    if !discovered_ids.contains(&id_lower) {
                                        let mut poses = HashMap::new();
                                        for (emotion_name, file_rel) in &manifest.poses {
                                            let pose_file = path.join(file_rel);
                                            if let Ok(pose_svg) = fs::read_to_string(&pose_file) {
                                                poses.insert(
                                                    emotion_name.clone(),
                                                    clean_or_extract_svg(&pose_svg),
                                                );
                                            }
                                        }
                                        discovered_ids.insert(id_lower);
                                        packs.push(CharacterPack {
                                            id: manifest.id,
                                            name: manifest.name,
                                            author: manifest.author,
                                            license: manifest.license,
                                            description: manifest.description,
                                            balloon_anchor: manifest.balloon_anchor,
                                            hand_anchor: manifest.hand_anchor,
                                            pose_hand_anchors: manifest.pose_hand_anchors,
                                            poses,
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    packs.sort_by(|a, b| a.id.cmp(&b.id));
    packs
}

/// Carrega um cenário SVG a partir dos diretórios de backdrops XDG
pub fn load_backdrop_from_disk(name: &str) -> Option<String> {
    let target_file = format!("{}.svg", name.to_lowercase());
    for base in get_xdg_data_dirs() {
        let candidate = base.join("backdrops").join(&target_file);
        if candidate.is_file() {
            if let Ok(content) = fs::read_to_string(&candidate) {
                return Some(content);
            }
        }
    }
    None
}

pub fn list_available_characters() -> Vec<&'static str> {
    vec!["brisa", "maresia", "neblina"]
}

pub fn get_character(id: &str) -> Option<CharacterPack> {
    match id.to_lowercase().as_str() {
        "maresia" | "tubarao" | "tubarão" => Some(load_maresia()),
        "neblina" | "garoa" | "jacare" | "jacaré" => Some(load_neblina()),
        "brisa" | "capivara" => Some(load_brisa()),
        _ => None,
    }
}

pub fn load_official_packs() -> Vec<CharacterPack> {
    vec![load_maresia(), load_neblina(), load_brisa()]
}

pub fn get_backdrop_b64(_name: &str) -> Option<&'static str> {
    None
}

fn load_maresia() -> CharacterPack {
    let mut poses = HashMap::new();
    poses.insert(
        "neutral".to_string(),
        include_str!("../assets/characters/maresia/neutral.svg").to_string(),
    );
    poses.insert(
        "happy".to_string(),
        include_str!("../assets/characters/maresia/happy.svg").to_string(),
    );
    poses.insert(
        "laughing".to_string(),
        include_str!("../assets/characters/maresia/laughing.svg").to_string(),
    );
    poses.insert(
        "shouting".to_string(),
        include_str!("../assets/characters/maresia/shouting.svg").to_string(),
    );
    poses.insert(
        "thinking".to_string(),
        include_str!("../assets/characters/maresia/thinking.svg").to_string(),
    );
    poses.insert(
        "angry".to_string(),
        include_str!("../assets/characters/maresia/angry.svg").to_string(),
    );
    poses.insert(
        "sad".to_string(),
        include_str!("../assets/characters/maresia/sad.svg").to_string(),
    );
    poses.insert(
        "scared".to_string(),
        include_str!("../assets/characters/maresia/scared.svg").to_string(),
    );

    CharacterPack {
        id: "maresia".to_string(),
        name: "Maresia".to_string(),
        author: "Lumen Pink".to_string(),
        license: "CC-BY".to_string(),
        description:
            "Maresia, o tubarão atlético e musculoso da AAAMED-UFSC em estilo Graphic Novel Noir"
                .to_string(),
        balloon_anchor: Anchor { x: 0.50, y: 0.12 },
        hand_anchor: Anchor { x: 0.72, y: 0.52 },
        pose_hand_anchors: HashMap::new(),
        poses,
    }
}

fn load_neblina() -> CharacterPack {
    let mut poses = HashMap::new();
    poses.insert(
        "neutral".to_string(),
        include_str!("../assets/characters/neblina/neutral.svg").to_string(),
    );
    poses.insert(
        "happy".to_string(),
        include_str!("../assets/characters/neblina/happy.svg").to_string(),
    );
    poses.insert(
        "laughing".to_string(),
        include_str!("../assets/characters/neblina/laughing.svg").to_string(),
    );
    poses.insert(
        "shouting".to_string(),
        include_str!("../assets/characters/neblina/shouting.svg").to_string(),
    );
    poses.insert(
        "thinking".to_string(),
        include_str!("../assets/characters/neblina/thinking.svg").to_string(),
    );
    poses.insert(
        "angry".to_string(),
        include_str!("../assets/characters/neblina/angry.svg").to_string(),
    );
    poses.insert(
        "sad".to_string(),
        include_str!("../assets/characters/neblina/sad.svg").to_string(),
    );
    poses.insert(
        "scared".to_string(),
        include_str!("../assets/characters/neblina/scared.svg").to_string(),
    );

    CharacterPack {
        id: "neblina".to_string(),
        name: "Neblina".to_string(),
        author: "Lumen Pink".to_string(),
        license: "CC-BY".to_string(),
        description:
            "Neblina, o jacaré twink delicado e esguio da CALIMED em estilo Graphic Novel Noir"
                .to_string(),
        balloon_anchor: Anchor { x: 0.50, y: 0.16 },
        hand_anchor: Anchor { x: 0.68, y: 0.54 },
        pose_hand_anchors: HashMap::new(),
        poses,
    }
}

fn load_brisa() -> CharacterPack {
    let mut poses = HashMap::new();
    poses.insert(
        "neutral".to_string(),
        include_str!("../assets/characters/brisa/neutral.svg").to_string(),
    );
    poses.insert(
        "happy".to_string(),
        include_str!("../assets/characters/brisa/happy.svg").to_string(),
    );
    poses.insert(
        "laughing".to_string(),
        include_str!("../assets/characters/brisa/laughing.svg").to_string(),
    );
    poses.insert(
        "shouting".to_string(),
        include_str!("../assets/characters/brisa/shouting.svg").to_string(),
    );
    poses.insert(
        "thinking".to_string(),
        include_str!("../assets/characters/brisa/thinking.svg").to_string(),
    );
    poses.insert(
        "angry".to_string(),
        include_str!("../assets/characters/brisa/angry.svg").to_string(),
    );
    poses.insert(
        "sad".to_string(),
        include_str!("../assets/characters/brisa/sad.svg").to_string(),
    );
    poses.insert(
        "scared".to_string(),
        include_str!("../assets/characters/brisa/scared.svg").to_string(),
    );

    CharacterPack {
        id: "brisa".to_string(),
        name: "Brisa".to_string(),
        author: "Lumen Pink".to_string(),
        license: "CC-BY".to_string(),
        description:
            "Brisa, a capivara humanóide graciosa com blusão Villarrenal em estilo Graphic Novel Noir"
                .to_string(),
        balloon_anchor: Anchor { x: 0.50, y: 0.14 },
        hand_anchor: Anchor { x: 0.70, y: 0.58 },
        pose_hand_anchors: HashMap::new(),
        poses,
    }
}
