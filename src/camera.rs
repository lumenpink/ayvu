//! Módulo de gestão de câmeras virtuais e manifestos de cenários
//!
//! Desacopla o arquivo vetorial bruto (.svg) de um manifesto declarativo (.json)
//! que define as câmeras virtuais pré-calibradas e os slots horizontais de posicionamento.

use serde::{Deserialize, Serialize};

/// Os 4 planos canônicos de enquadramento da tirinha
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraPlan {
    /// 1.0x - Abertura de cena, entrada de elenco ou grupos (3+ atores no chão)
    Establishing,
    /// 1.25x–1.35x - Padrão da tira para bate-bola entre 2 atores (corte no joelho/coxa)
    TwoShot,
    /// 1.5x–1.65x - Monólogo ou fala enfática de 1 único ator (corte na cintura)
    SoloMedium,
    /// 2.2x+ - Reação extrema ou grito (corte no busto, mirando zona limpa/céu)
    Closeup,
}

impl CameraPlan {
    /// Converte um identificador textual no enum correspondente
    pub fn from_identifier(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "establishing" | "geral" | "plano_geral" => Some(Self::Establishing),
            "two_shot" | "duplo" | "plano_duplo" => Some(Self::TwoShot),
            "solo_medium" | "medio" | "plano_medio" => Some(Self::SoloMedium),
            "closeup" | "close" | "detalhe" => Some(Self::Closeup),
            _ => None,
        }
    }

    pub fn identifier(&self) -> &'static str {
        match self {
            Self::Establishing => "establishing",
            Self::TwoShot => "two_shot",
            Self::SoloMedium => "solo_medium",
            Self::Closeup => "closeup",
        }
    }
}

/// Dimensões inteiras do cenário base
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackdropDimensions {
    pub width: u32,
    pub height: u32,
}

/// Coordenadas de um recorte retangular de câmera
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ViewBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Conjunto das 4 câmeras pré-calibradas
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraPlans {
    pub establishing: ViewBox,
    pub two_shot: ViewBox,
    pub solo_medium: ViewBox,
    pub closeup: ViewBox,
}

/// Slot horizontal de ancoragem de personagem no cenário
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BackdropSlot {
    pub x: f32,
    pub ground_y: f32,
}

/// Conjunto de slots padrão (esquerda, centro, direita)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackdropSlots {
    pub left: BackdropSlot,
    pub center: BackdropSlot,
    pub right: BackdropSlot,
}

/// Manifesto declarativo de um cenário
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackdropManifest {
    pub id: String,
    pub name: String,
    pub svg: String,
    pub dimensions: BackdropDimensions,
    pub ground_y: f32,
    pub cameras: CameraPlans,
    pub slots: BackdropSlots,
}

impl BackdropManifest {
    /// Retorna o recorte de ViewBox para o plano solicitado
    pub fn get_camera_viewbox(&self, plan: CameraPlan) -> ViewBox {
        match plan {
            CameraPlan::Establishing => self.cameras.establishing,
            CameraPlan::TwoShot => self.cameras.two_shot,
            CameraPlan::SoloMedium => self.cameras.solo_medium,
            CameraPlan::Closeup => self.cameras.closeup,
        }
    }

    /// Retorna o slot solicitado ("left", "center", "right")
    pub fn get_slot(&self, slot: &str) -> Option<BackdropSlot> {
        match slot.trim().to_lowercase().as_str() {
            "left" | "esquerda" => Some(self.slots.left),
            "center" | "centro" => Some(self.slots.center),
            "right" | "direita" => Some(self.slots.right),
            _ => None,
        }
    }

    /// Aplica o recorte de câmera a um SVG de cenário, encapsulando-o
    /// nas dimensões do quadro com viewBox ajustado e preservação de aspecto.
    pub fn render_cropped_backdrop(
        &self,
        raw_svg: &str,
        plan: CameraPlan,
        target_width: f32,
        target_height: f32,
    ) -> String {
        let vb = self.get_camera_viewbox(plan);

        // Se o SVG bruto já possui tags de grupo, extraímos o conteúdo interno
        let inner = if let Some(start) = raw_svg.find("<svg") {
            if let Some(content_start) = raw_svg[start..].find('>') {
                let rest = &raw_svg[start + content_start + 1..];
                if let Some(end) = rest.rfind("</svg>") {
                    rest[..end].trim()
                } else {
                    raw_svg.trim()
                }
            } else {
                raw_svg.trim()
            }
        } else {
            raw_svg.trim()
        };

        // Escala e translação para enquadrar a câmera selecionada no target
        let scale_x = target_width / vb.width;
        let scale_y = target_height / vb.height;
        let scale = scale_x.max(scale_y);

        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}" width="{}" height="{}">
  <defs>
    <clipPath id="camera-clip-{}">
      <rect x="0" y="0" width="{}" height="{}" />
    </clipPath>
  </defs>
  <g clip-path="url(#camera-clip-{})">
    <g transform="translate({}, {}) scale({})">
      {}
    </g>
  </g>
</svg>"#,
            target_width,
            target_height,
            target_width,
            target_height,
            self.id,
            target_width,
            target_height,
            self.id,
            -vb.x * scale,
            -vb.y * scale,
            scale,
            inner
        )
    }
}
