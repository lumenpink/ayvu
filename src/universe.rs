//! Closed universe manifest loader and deterministic asset resolution (ADR-004, ADR-008).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Errors produced when loading or resolving assets inside a closed universe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UniverseError {
    Io(String),
    Parse(String),
    CharacterNotFound { universe: String, character: String },
    ScenarioNotFound { universe: String, scenario: String },
    PathEscape { path: String },
}

impl fmt::Display for UniverseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UniverseError::Io(msg) => write!(f, "Universe I/O error: {}", msg),
            UniverseError::Parse(msg) => write!(f, "Universe manifest parse error: {}", msg),
            UniverseError::CharacterNotFound {
                universe,
                character,
            } => write!(
                f,
                "Character '{}' does not exist in closed universe '{}'",
                character, universe
            ),
            UniverseError::ScenarioNotFound { universe, scenario } => write!(
                f,
                "Scenario '{}' does not exist in closed universe '{}'",
                scenario, universe
            ),
            UniverseError::PathEscape { path } => {
                write!(f, "Path '{}' escapes closed universe root", path)
            }
        }
    }
}

impl std::error::Error for UniverseError {}

/// Top-level `manifesto.toml` schema for a closed universe.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct UniverseManifest {
    pub universo: UniverseInfo,
    pub estilo: StyleConfig,
    #[serde(default)]
    pub climas: HashMap<String, ClimateConfig>,
    #[serde(default)]
    pub regras_cena: SceneRules,
    #[serde(default)]
    pub camadas_comuns: CommonLayers,
    #[serde(default)]
    pub personagens: HashMap<String, UniverseCharacter>,
    #[serde(default)]
    pub cenarios: HashMap<String, UniverseScenario>,
}

/// Core metadata of a universe.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct UniverseInfo {
    pub id: String,
    pub nome: String,
    pub versao: String,
    #[serde(default)]
    pub descricao: String,
}

/// Visual theme and canonical anchor coordinates for the universe.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct StyleConfig {
    pub tema_padrao: String,
    pub folha_css: String,
    pub raster_res: [u32; 2],
    pub pivo_olhos: [i32; 2],
    pub pivo_boca: [i32; 2],
    /// Optional character halo/outline width in SVG user units (universe-level parameter).
    #[serde(default)]
    pub borda_personagem_px: Option<f64>,
    /// Optional character halo/outline color (defaults to `"#ffffff"` when width > 0).
    #[serde(default)]
    pub borda_personagem_cor: Option<String>,
}

/// Lighting and color-grading modifier for a named climate.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct ClimateConfig {
    pub iluminacao_css: String,
    pub fator_ambiente: f32,
    pub tint_rgba: [u8; 4],
}

/// Allowed framing, expressions, and ship heuristics in the universe.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct SceneRules {
    #[serde(default)]
    pub planos_permitidos: Vec<String>,
    #[serde(default)]
    pub expressoes_permitidas: Vec<String>,
    #[serde(default)]
    pub ships: Vec<String>,
    #[serde(default)]
    pub priorizar_dupla_em_ship: bool,
    #[serde(default)]
    pub clima_ship_sequencial: Option<String>,
}

/// Shared base SVG layers used across modular paper-doll characters.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct CommonLayers {
    #[serde(default)]
    pub cabeca_base_svg: String,
    #[serde(default)]
    pub corpo_padrao_svg: String,
    #[serde(default)]
    pub roupa_padrao_svg: String,
    #[serde(default)]
    pub expressoes_dir: String,
}

/// Character declaration inside a closed universe.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct UniverseCharacter {
    pub nome_exibicao: String,
    pub cor_destaque: String,
    #[serde(default)]
    pub cabelo_svg: String,
    #[serde(default)]
    pub sprite_svg: Option<String>,
    #[serde(default)]
    pub pivo_boca: Option<[f64; 2]>,
    #[serde(default)]
    pub pivo_olhos: Option<[f64; 2]>,
    #[serde(default)]
    pub busto_path: Option<String>,
    #[serde(default)]
    pub expressoes_disponiveis: Vec<String>,
    #[serde(default)]
    pub voz_perfil: Option<String>,
}

/// Scenario declaration inside a closed universe.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct UniverseScenario {
    pub nome_exibicao: String,
    pub fundo_svg: String,
    #[serde(default)]
    pub climas_permitidos: Vec<String>,
    pub clima_padrao: String,
}

/// Resolved standalone character SVG with viewBox dimensions and normalized mouth pivot.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedSpriteSvg {
    pub inner_svg: String,
    pub width: f64,
    pub height: f64,
    pub mouth_x_ratio: f64,
    pub mouth_y_ratio: f64,
}

/// Loaded closed universe bound to its root directory on disk.
#[derive(Debug, Clone)]
pub struct UniversePackage {
    pub root: PathBuf,
    pub manifest: UniverseManifest,
}

impl UniversePackage {
    /// Loads `manifesto.toml` from `root` and validates basic integrity.
    pub fn load_from_dir(root: &Path) -> Result<Self, UniverseError> {
        let manifest_path = root.join("manifesto.toml");
        let raw = fs::read_to_string(&manifest_path)
            .map_err(|e| UniverseError::Io(format!("{}: {}", manifest_path.display(), e)))?;
        let manifest: UniverseManifest =
            toml::from_str(&raw).map_err(|e| UniverseError::Parse(e.to_string()))?;

        Ok(Self {
            root: root.to_path_buf(),
            manifest,
        })
    }

    /// Resolves a relative asset path strictly inside `self.root`, rejecting escapes.
    pub fn resolve_asset_path(&self, rel: &str) -> Result<PathBuf, UniverseError> {
        let candidate = Path::new(rel);
        if candidate.is_absolute() {
            return Err(UniverseError::PathEscape {
                path: rel.to_string(),
            });
        }
        for comp in candidate.components() {
            if matches!(
                comp,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            ) {
                return Err(UniverseError::PathEscape {
                    path: rel.to_string(),
                });
            }
        }
        Ok(self.root.join(candidate))
    }

    /// Returns a character strictly from this universe (never falls back to other rosters).
    pub fn get_character(&self, id: &str) -> Result<&UniverseCharacter, UniverseError> {
        let key = id.trim().to_lowercase();
        self.manifest
            .personagens
            .get(&key)
            .ok_or_else(|| UniverseError::CharacterNotFound {
                universe: self.manifest.universo.id.clone(),
                character: key,
            })
    }

    /// Resolves standalone SVG content, viewBox dimensions, and normalized mouth pivot for a character.
    pub fn resolve_character_svg(
        &self,
        id: &str,
    ) -> Result<Option<ResolvedSpriteSvg>, UniverseError> {
        let ch = self.get_character(id)?;
        let Some(ref rel_path) = ch.sprite_svg else {
            return Ok(None);
        };
        let abs_path = self.resolve_asset_path(rel_path)?;
        let raw = fs::read_to_string(&abs_path)
            .map_err(|e| UniverseError::Io(format!("{}: {}", abs_path.display(), e)))?;
        let (width, height) = parse_svg_viewbox(&raw).unwrap_or((200.0, 350.0));
        let inner_svg = extract_svg_inner(&raw);
        let [mouth_x_ratio, mouth_y_ratio] = ch.pivo_boca.unwrap_or([0.50, 0.04]);
        Ok(Some(ResolvedSpriteSvg {
            inner_svg,
            width,
            height,
            mouth_x_ratio,
            mouth_y_ratio,
        }))
    }

    /// Resolves scenario SVG inner content and viewBox dimensions strictly inside this universe.
    pub fn resolve_scenario_svg(&self, id: &str) -> Result<(String, f64, f64), UniverseError> {
        let key = id.trim().to_lowercase();
        let sc =
            self.manifest
                .cenarios
                .get(&key)
                .ok_or_else(|| UniverseError::ScenarioNotFound {
                    universe: self.manifest.universo.id.clone(),
                    scenario: id.to_string(),
                })?;
        let abs_path = self.resolve_asset_path(&sc.fundo_svg)?;
        let raw = fs::read_to_string(&abs_path)
            .map_err(|e| UniverseError::Io(format!("{}: {}", abs_path.display(), e)))?;
        let (w, h) = parse_svg_viewbox(&raw).unwrap_or((420.0, 340.0));
        Ok((extract_svg_inner(&raw), w, h))
    }

    /// Resolves a character expression, falling back deterministically to `"neutro"`.
    pub fn resolve_expression(
        &self,
        char_id: &str,
        requested: &str,
    ) -> Result<(String, Option<String>), UniverseError> {
        let ch = self.get_character(char_id)?;
        let req = requested.trim().to_lowercase();
        let allowed_in_universe = self
            .manifest
            .regras_cena
            .expressoes_permitidas
            .iter()
            .any(|e| e == &req);
        let available_on_char = ch.expressoes_disponiveis.iter().any(|e| e == &req);

        if allowed_in_universe && available_on_char {
            return Ok((req, None));
        }

        let warn = format!(
            "Expression '{}' unavailable for '{}' in universe '{}'; falling back to 'neutro'",
            req, char_id, self.manifest.universo.id
        );
        Ok(("neutro".to_string(), Some(warn)))
    }

    /// Resolves a framing `plano`, falling back deterministically to `"falantes_apenas"`.
    pub fn resolve_plano(&self, requested: &str) -> (String, Option<String>) {
        let req = requested.trim().to_lowercase();
        if self
            .manifest
            .regras_cena
            .planos_permitidos
            .iter()
            .any(|p| p == &req)
        {
            return (req, None);
        }

        let warn = format!(
            "Plano '{}' not allowed in universe '{}'; falling back to 'falantes_apenas'",
            req, self.manifest.universo.id
        );
        ("falantes_apenas".to_string(), Some(warn))
    }

    /// Resolves a scenario climate, falling back deterministically to `clima_padrao`.
    pub fn resolve_scenario_climate(
        &self,
        scenario_id: &str,
        requested: &str,
    ) -> Result<(String, Option<String>), UniverseError> {
        let key = scenario_id.trim().to_lowercase();
        let scenario =
            self.manifest
                .cenarios
                .get(&key)
                .ok_or_else(|| UniverseError::ScenarioNotFound {
                    universe: self.manifest.universo.id.clone(),
                    scenario: key,
                })?;

        let req = requested.trim().to_lowercase();
        if scenario.climas_permitidos.iter().any(|c| c == &req) {
            return Ok((req, None));
        }

        let warn = format!(
            "Climate '{}' not allowed for scenario '{}' in universe '{}'; falling back to '{}'",
            req, scenario_id, self.manifest.universo.id, scenario.clima_padrao
        );
        Ok((scenario.clima_padrao.clone(), Some(warn)))
    }
}

fn parse_svg_viewbox(raw: &str) -> Option<(f64, f64)> {
    let idx = raw.find("viewBox=\"")?;
    let rest = &raw[idx + 9..];
    let end = rest.find('"')?;
    let parts: Vec<f64> = rest[..end]
        .split_whitespace()
        .filter_map(|p| p.parse::<f64>().ok())
        .collect();
    if parts.len() == 4 && parts[2] > 0.0 && parts[3] > 0.0 {
        Some((parts[2], parts[3]))
    } else {
        None
    }
}

fn extract_svg_inner(raw: &str) -> String {
    if let Some(start_tag_end) = raw
        .find("<svg")
        .and_then(|s| raw[s..].find('>').map(|e| s + e + 1))
    {
        if let Some(end) = raw.rfind("</svg>") {
            return raw[start_tag_end..end].trim().to_string();
        }
    }
    raw.to_string()
}
