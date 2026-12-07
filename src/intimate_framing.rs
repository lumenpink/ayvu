//! Extended framing templates (4 intimate plans) and sequential ship heuristics (ADR-003, ADR-008).

use serde::{Deserialize, Serialize};

/// Canonical 7 framing plans (3 Ayvu base + 4 intimate templates).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FramingPlan {
    CenaToda,
    FalantesApenas,
    Solo,
    OlhoNoOlho,
    Abraco,
    Beijo,
    Colo,
}

impl FramingPlan {
    /// Parses a framing plan name, defaulting to `FalantesApenas`.
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "cena_toda" => Self::CenaToda,
            "solo" => Self::Solo,
            "olho_no_olho" => Self::OlhoNoOlho,
            "abraco" => Self::Abraco,
            "beijo" => Self::Beijo,
            "colo" => Self::Colo,
            _ => Self::FalantesApenas,
        }
    }
}

/// Resolved placement of a character inside the target viewport (used by Sarau for wgpu & stereo pan).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterPlacement {
    pub id: String,
    pub anchor_olhos_x: f32,
    pub anchor_olhos_y: f32,
    pub scale: f32,
    pub flip_x: bool,
}

/// Spatial composition result for a frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComposedFrame {
    pub plano: FramingPlan,
    pub placements: Vec<CharacterPlacement>,
    pub vignette: bool,
    pub suppress_center_balloons: bool,
}

/// Heuristic recommendation triggered when a declared ship speaks sequentially.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShipSuggestion {
    pub plano: FramingPlan,
    pub clima: Option<String>,
}

/// Computes deterministic character anchor coordinates for base and intimate framing templates.
pub fn compose_frame_placements(
    plano: FramingPlan,
    primary_char: &str,
    secondary_char: Option<&str>,
    viewport_w: f32,
    viewport_h: f32,
) -> ComposedFrame {
    let cx = viewport_w * 0.5;
    let cy = viewport_h * 0.5;
    let mut placements = Vec::new();
    let mut vignette = false;
    let mut suppress_center_balloons = false;

    match plano {
        FramingPlan::Solo => {
            placements.push(CharacterPlacement {
                id: primary_char.to_string(),
                anchor_olhos_x: cx,
                anchor_olhos_y: viewport_h * 0.38,
                scale: 1.0,
                flip_x: false,
            });
        }
        FramingPlan::OlhoNoOlho => {
            let eye_y = viewport_h * 0.44;
            placements.push(CharacterPlacement {
                id: primary_char.to_string(),
                anchor_olhos_x: cx - viewport_w * 0.16,
                anchor_olhos_y: eye_y,
                scale: 1.35,
                flip_x: false,
            });
            if let Some(sec) = secondary_char {
                placements.push(CharacterPlacement {
                    id: sec.to_string(),
                    anchor_olhos_x: cx + viewport_w * 0.16,
                    anchor_olhos_y: eye_y,
                    scale: 1.35,
                    flip_x: true,
                });
            }
        }
        FramingPlan::Abraco => {
            let eye_y = viewport_h * 0.42;
            placements.push(CharacterPlacement {
                id: primary_char.to_string(),
                anchor_olhos_x: cx - viewport_w * 0.09,
                anchor_olhos_y: eye_y,
                scale: 1.15,
                flip_x: false,
            });
            if let Some(sec) = secondary_char {
                placements.push(CharacterPlacement {
                    id: sec.to_string(),
                    anchor_olhos_x: cx + viewport_w * 0.09,
                    anchor_olhos_y: eye_y + 18.0,
                    scale: 1.15,
                    flip_x: true,
                });
            }
        }
        FramingPlan::Beijo => {
            vignette = true;
            suppress_center_balloons = true;
            let eye_y = viewport_h * 0.46;
            placements.push(CharacterPlacement {
                id: primary_char.to_string(),
                anchor_olhos_x: cx - viewport_w * 0.06,
                anchor_olhos_y: eye_y,
                scale: 1.55,
                flip_x: false,
            });
            if let Some(sec) = secondary_char {
                placements.push(CharacterPlacement {
                    id: sec.to_string(),
                    anchor_olhos_x: cx + viewport_w * 0.06,
                    anchor_olhos_y: eye_y,
                    scale: 1.55,
                    flip_x: true,
                });
            }
        }
        FramingPlan::Colo => {
            placements.push(CharacterPlacement {
                id: primary_char.to_string(),
                anchor_olhos_x: cx - viewport_w * 0.05,
                anchor_olhos_y: cy + viewport_h * 0.04,
                scale: 1.1,
                flip_x: false,
            });
            if let Some(sec) = secondary_char {
                placements.push(CharacterPlacement {
                    id: sec.to_string(),
                    anchor_olhos_x: cx + viewport_w * 0.04,
                    anchor_olhos_y: cy - viewport_h * 0.10,
                    scale: 1.1,
                    flip_x: true,
                });
            }
        }
        FramingPlan::CenaToda | FramingPlan::FalantesApenas => {
            let eye_y = viewport_h * 0.40;
            placements.push(CharacterPlacement {
                id: primary_char.to_string(),
                anchor_olhos_x: cx - viewport_w * 0.22,
                anchor_olhos_y: eye_y,
                scale: 0.9,
                flip_x: false,
            });
            if let Some(sec) = secondary_char {
                placements.push(CharacterPlacement {
                    id: sec.to_string(),
                    anchor_olhos_x: cx + viewport_w * 0.22,
                    anchor_olhos_y: eye_y,
                    scale: 0.9,
                    flip_x: true,
                });
            }
        }
    }

    ComposedFrame {
        plano,
        placements,
        vignette,
        suppress_center_balloons,
    }
}

/// Applies the `ships:` heuristic when two members of a declared pair speak in sequence.
pub fn apply_ship_heuristic(
    ships: &[String],
    priorizar_dupla: bool,
    clima_ship_sequencial: Option<&str>,
    prev_speaker: Option<&str>,
    curr_speaker: &str,
) -> Option<ShipSuggestion> {
    if !priorizar_dupla {
        return None;
    }
    let prev = prev_speaker?.trim().to_lowercase();
    let curr = curr_speaker.trim().to_lowercase();
    if prev == curr {
        return None;
    }

    let is_ship = ships.iter().any(|pair| {
        if let Some((a, b)) = pair.split_once('_') {
            let a_l = a.trim().to_lowercase();
            let b_l = b.trim().to_lowercase();
            (a_l == prev && b_l == curr) || (b_l == prev && a_l == curr)
        } else {
            false
        }
    });

    if is_ship {
        Some(ShipSuggestion {
            plano: FramingPlan::FalantesApenas,
            clima: clima_ship_sequencial.map(|s| s.to_string()),
        })
    } else {
        None
    }
}
