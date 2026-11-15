use std::collections::HashMap;

use crate::balloon::{measure_balloon, BalloonTail};
use crate::model::BalloonType;

#[derive(Debug, Clone, PartialEq)]
pub struct DialogueTurn {
    pub speaker: String,
    pub speaker_x: f64,
    pub mouth_y: f64,
    pub text: String,
    pub balloon_type: BalloonType,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DockedBalloon {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub text: String,
    pub balloon_type: BalloonType,
    pub tail: BalloonTail,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PanelBalloonLayout {
    pub balloons: Vec<DockedBalloon>,
}

/// Rastreia a continuidade espacial (Scene Continuity Lock) do elenco entre quadros
#[derive(Debug, Default, Clone)]
pub struct SceneContinuityTracker {
    last_backdrop: Option<String>,
    current_slots: HashMap<String, String>,
}

impl SceneContinuityTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn assign_slots(&mut self, backdrop_id: &str, cast: &[String]) -> HashMap<String, String> {
        let is_same_scene = self.last_backdrop.as_deref() == Some(backdrop_id);
        let same_cast = !cast.is_empty()
            && cast.len() == self.current_slots.len()
            && cast.iter().all(|c| self.current_slots.contains_key(c));

        if is_same_scene && same_cast {
            return self.current_slots.clone();
        }

        let mut new_slots = HashMap::new();
        match cast.len() {
            1 => {
                new_slots.insert(cast[0].clone(), "center".to_string());
            }
            2 => {
                new_slots.insert(cast[0].clone(), "left".to_string());
                new_slots.insert(cast[1].clone(), "right".to_string());
            }
            3 => {
                new_slots.insert(cast[0].clone(), "left".to_string());
                new_slots.insert(cast[1].clone(), "center".to_string());
                new_slots.insert(cast[2].clone(), "right".to_string());
            }
            _ => {
                for (i, member) in cast.iter().enumerate() {
                    let slot = if i == 0 {
                        "left"
                    } else if i == cast.len() - 1 {
                        "right"
                    } else {
                        "center"
                    };
                    new_slots.insert(member.clone(), slot.to_string());
                }
            }
        }

        self.last_backdrop = Some(backdrop_id.to_string());
        self.current_slots = new_slots.clone();
        new_slots
    }
}

/// Calcula o posicionamento e acoplamento em degrau (Stepped Docking) dos balões
pub fn calculate_stepped_docking(
    turns: &[DialogueTurn],
    panel_w: f64,
    _panel_h: f64,
    caption_h: Option<f64>,
) -> PanelBalloonLayout {
    let mut balloons: Vec<DockedBalloon> = Vec::new();
    let max_balloon_w = (panel_w * 0.70).clamp(200.0, panel_w - 24.0);

    let mut current_y = caption_h.map(|h| h + 8.0).unwrap_or(12.0);

    for (i, turn) in turns.iter().enumerate() {
        let (bw, bh, _) = measure_balloon(&turn.text, max_balloon_w);

        let bx = if i == 0 {
            // Ancorado no falante inicial
            if turn.speaker_x < panel_w * 0.45 {
                (turn.speaker_x - 30.0).clamp(12.0, panel_w - bw - 12.0)
            } else if turn.speaker_x > panel_w * 0.55 {
                (turn.speaker_x - bw + 30.0).clamp(12.0, panel_w - bw - 12.0)
            } else {
                ((panel_w - bw) * 0.5).clamp(12.0, panel_w - bw - 12.0)
            }
        } else {
            // Em degrau, desloca-se em direção ao interlocutor atual
            let prev = &balloons[i - 1];
            if turn.speaker_x > prev.x + (prev.w * 0.5) {
                // Desloca para a direita
                (prev.x + 35.0)
                    .max(turn.speaker_x - bw * 0.5)
                    .clamp(12.0, panel_w - bw - 12.0)
            } else {
                // Desloca para a esquerda
                (prev.x - 35.0)
                    .min(turn.speaker_x - bw * 0.5)
                    .clamp(12.0, panel_w - bw - 12.0)
            }
        };

        let by = if i == 0 {
            current_y
        } else {
            current_y - 2.0 // Leve sobreposição de 2px no degrau
        };

        // Margem de segurança facial: a ponta do rabicho nunca deve entrar no rosto/boca,
        // parando com um recuo de segurança de pelo menos 15px acima da âncora anatômica.
        let safe_tip_y = (turn.mouth_y - 15.0).max(by + bh + 14.0);
        let tail_base_x = if turn.speaker_x < bx + (bw * 0.35) {
            bx + 16.0
        } else if turn.speaker_x > bx + (bw * 0.65) {
            (bx + bw - 38.0).max(bx + 16.0)
        } else {
            bx + (bw * 0.5) - 11.0
        };

        let tail = BalloonTail {
            tip_x: turn.speaker_x,
            tip_y: safe_tip_y,
            base_x: tail_base_x,
            base_w: 22.0,
        };

        current_y = by + bh;

        balloons.push(DockedBalloon {
            x: bx,
            y: by,
            w: bw,
            h: bh,
            text: turn.text.clone(),
            balloon_type: turn.balloon_type,
            tail,
        });
    }

    PanelBalloonLayout { balloons }
}
