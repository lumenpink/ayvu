//! Ativos vetoriais 1-bit hermeticamente embutidos no binário (WASM & Nativo)
//!
//! Permite que o Ayvu renderize tirinhas completas com personagens e cenários
//! sem depender de chamadas externas de I/O ou scripts auxiliares em Python.

pub struct CharacterAsset {
    pub name: &'static str,
    pub width: f64,
    pub height: f64,
    pub mouth_x_ratio: f64,
    pub mouth_y_ratio: f64,
    pub inner_svg: &'static str,
}

pub const MARESIA_SVG: &str =
    include_str!("../assets/graphic_novel_noir/characters/tubarao_aaamed_noir.svg");
pub const ARTI_SVG: &str =
    include_str!("../assets/graphic_novel_noir/characters/arti_sarouel_noir.svg");
pub const BILLI_SVG: &str =
    include_str!("../assets/graphic_novel_noir/characters/billi_detailed_ink_noir.svg");
pub const BRISA_SVG: &str =
    include_str!("../assets/graphic_novel_noir/characters/brisa_villarrenal_noir.svg");
pub const NEBLINA_SVG: &str =
    include_str!("../assets/graphic_novel_noir/characters/garoa_twink_calimed.svg");
pub const ALY_SVG: &str =
    include_str!("../assets/graphic_novel_noir/characters/aly_detailed_v2_noir.svg");

pub const HU_BACKDROP_SVG: &str =
    include_str!("../assets/backdrops/hu_fachada_chiaroscuro_noir.svg");

/// Extrai os nós <g> de silhueta e ink de dentro do <svg>
pub fn extract_svg_content(raw_svg: &'static str) -> &'static str {
    if let Some(start_idx) = raw_svg.find("<!-- 1. Silhueta") {
        if let Some(end_idx) = raw_svg.rfind("</svg>") {
            return &raw_svg[start_idx..end_idx];
        }
    }
    if let Some(start_idx) = raw_svg.find("<g ") {
        if let Some(end_idx) = raw_svg.rfind("</svg>") {
            return &raw_svg[start_idx..end_idx];
        }
    }
    raw_svg
}

/// Extrai o grupo principal de nanquim do cenário HU
pub fn extract_hu_backdrop_ink() -> &'static str {
    if let Some(start_idx) = HU_BACKDROP_SVG.find("<g fill=\"#000000\"") {
        if let Some(end_idx) = HU_BACKDROP_SVG.rfind("</svg>") {
            return &HU_BACKDROP_SVG[start_idx..end_idx];
        }
    }
    HU_BACKDROP_SVG
}

/// Retorna o ativo de personagem correspondente ao nome ou alias
pub fn get_character_asset(name: &str) -> Option<CharacterAsset> {
    let normalized = name.trim().to_lowercase();
    match normalized.as_str() {
        "maresia" | "tubarao" | "shark" => Some(CharacterAsset {
            name: "maresia",
            width: 310.0,
            height: 423.0,
            mouth_x_ratio: 0.45,
            mouth_y_ratio: 0.13,
            inner_svg: extract_svg_content(MARESIA_SVG),
        }),
        "arti" => Some(CharacterAsset {
            name: "arti",
            width: 205.0,
            height: 396.0,
            mouth_x_ratio: 0.48,
            mouth_y_ratio: 0.13,
            inner_svg: extract_svg_content(ARTI_SVG),
        }),
        "billi" => Some(CharacterAsset {
            name: "billi",
            width: 127.0,
            height: 387.0,
            mouth_x_ratio: 0.50,
            mouth_y_ratio: 0.13,
            inner_svg: extract_svg_content(BILLI_SVG),
        }),
        "brisa" | "capivara" => Some(CharacterAsset {
            name: "brisa",
            width: 162.0,
            height: 320.0,
            mouth_x_ratio: 0.50,
            mouth_y_ratio: 0.14,
            inner_svg: extract_svg_content(BRISA_SVG),
        }),
        "neblina" | "garoa" | "jacare" => Some(CharacterAsset {
            name: "neblina",
            width: 183.0,
            height: 310.0,
            mouth_x_ratio: 0.48,
            mouth_y_ratio: 0.14,
            inner_svg: extract_svg_content(NEBLINA_SVG),
        }),
        "aly" => Some(CharacterAsset {
            name: "aly",
            width: 115.0,
            height: 343.0,
            mouth_x_ratio: 0.50,
            mouth_y_ratio: 0.14,
            inner_svg: extract_svg_content(ALY_SVG),
        }),
        _ => None,
    }
}
