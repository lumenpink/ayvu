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

/// Caixa delimitadora alinhada aos eixos (Axis-Aligned Bounding Box)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f64 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.right()
            && self.right() > other.x
            && self.y < other.bottom()
            && self.bottom() > other.y
    }

    pub fn intersects_with_margin(&self, other: &Rect, margin: f64) -> bool {
        self.x < other.right() + margin
            && self.right() + margin > other.x
            && self.y < other.bottom() + margin
            && self.bottom() + margin > other.y
    }
}

/// Conjunto de obstáculos espaciais invioláveis no quadro (estilo Comic Chat SIGGRAPH '96)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PanelObstacles {
    pub captions: Vec<Rect>,
    pub characters: Vec<Rect>,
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

/// Calcula o posicionamento de balões com resolução geométrica de não-colisão (Comic Chat style)
pub fn calculate_cohesive_panel_layout(
    turns: &[DialogueTurn],
    panel_w: f64,
    panel_h: f64,
    obstacles: &PanelObstacles,
) -> PanelBalloonLayout {
    let mut balloons: Vec<DockedBalloon> = Vec::new();
    let max_balloon_w = (panel_w * 0.70).clamp(200.0, panel_w - 24.0);

    for (i, turn) in turns.iter().enumerate() {
        let is_same_speaker_continuation = i > 0 && turn.speaker == turns[i - 1].speaker;

        let (mut bw, bh, _) = measure_balloon(&turn.text, max_balloon_w);

        // 1. Posição inicial: fusão de borda compartilhada para o mesmo falante ou degrau
        let (mut bx, mut by) = if is_same_speaker_continuation {
            let prev = &balloons[i - 1];
            bw = prev.w; // Compartilha borda perfeitamente na mesma coluna
            (prev.x, prev.y + prev.h)
        } else if i == 0 {
            let init_x = if turn.speaker_x < panel_w * 0.45 {
                (turn.speaker_x - 30.0).clamp(12.0, panel_w - bw - 12.0)
            } else if turn.speaker_x > panel_w * 0.55 {
                (turn.speaker_x - bw + 30.0).clamp(12.0, panel_w - bw - 12.0)
            } else {
                ((panel_w - bw) * 0.5).clamp(12.0, panel_w - bw - 12.0)
            };
            (init_x, 12.0)
        } else {
            let prev = &balloons[i - 1];
            let stepped_x = if turn.speaker_x > prev.x + (prev.w * 0.5) {
                (prev.x + 35.0)
                    .max(turn.speaker_x - bw * 0.5)
                    .clamp(12.0, panel_w - bw - 12.0)
            } else {
                (prev.x - 35.0)
                    .min(turn.speaker_x - bw * 0.5)
                    .clamp(12.0, panel_w - bw - 12.0)
            };
            (stepped_x, prev.y + prev.h - 2.0)
        };

        // 2. Resolução de conflito contra narração/captions (Invariante 1)
        for cap in &obstacles.captions {
            // Se for legenda integrada no topo (flush-top)
            if cap.y <= 12.0 && cap.w >= panel_w * 0.75 {
                by = (cap.bottom() + 4.0).max(by);
            } else {
                let b_rect = Rect::new(bx, by, bw, bh);
                if b_rect.intersects_with_margin(cap, 4.0) {
                    if cap.right() + 10.0 + bw <= panel_w - 12.0 {
                        bx = cap.right() + 10.0;
                    } else if cap.x - bw - 10.0 >= 12.0 {
                        bx = cap.x - bw - 10.0;
                    } else {
                        by = (cap.bottom() + 4.0).max(by);
                    }
                }
            }
        }

        // 3. Resolução de conflito contra personagens (Invariante 2: balão NUNCA sobrepõe personagem)
        for char_rect in &obstacles.characters {
            let b_rect = Rect::new(bx, by, bw, bh);
            if b_rect.intersects_with_margin(char_rect, 6.0) {
                if char_rect.x > panel_w * 0.5 && char_rect.x - bw - 12.0 >= 12.0 {
                    bx = (char_rect.x - bw - 12.0).clamp(12.0, panel_w - bw - 12.0);
                } else if char_rect.x <= panel_w * 0.5
                    && char_rect.right() + 12.0 + bw <= panel_w - 12.0
                {
                    bx = (char_rect.right() + 12.0).clamp(12.0, panel_w - bw - 12.0);
                } else if by + bh > char_rect.y - 8.0 {
                    by = (char_rect.y - bh - 8.0).max(12.0);
                }
            }
        }

        // 4. Resolução de conflito contra balões anteriores (balões nunca se sobrepõem)
        if !is_same_speaker_continuation {
            for prev in &balloons {
                let b_rect = Rect::new(bx, by, bw, bh);
                let prev_rect = Rect::new(prev.x, prev.y, prev.w, prev.h);
                if b_rect.intersects_with_margin(&prev_rect, 2.0) {
                    by = (prev.y + prev.h + 4.0).max(by);
                }
            }
        }

        bx = bx.clamp(12.0, (panel_w - bw - 12.0).max(12.0));
        by = by.clamp(8.0, (panel_h - bh - 12.0).max(8.0));

        // 5. Canal de rabicho externo (Routing Channel):
        // Encontra a barreira de teto da cabeça do falante
        let mut head_limit_y = turn.mouth_y - 10.0;
        for char_rect in &obstacles.characters {
            if (turn.speaker_x - (char_rect.x + char_rect.w * 0.5)).abs() < char_rect.w * 0.6 {
                head_limit_y = head_limit_y.min(char_rect.y - 8.0);
            }
        }

        // Verifica se há falas posteriores do mesmo falante no painel
        let has_later_speech_same_speaker =
            turns.iter().skip(i + 1).any(|t| t.speaker == turn.speaker);

        // Se for uma fala anterior do mesmo falante (ex: balão 1 no bate-bola A-B-A),
        // o rabicho fica compacto apontando na direção do falante sem atravessar os balões abaixo
        let safe_tip_y = if has_later_speech_same_speaker {
            by + bh + 14.0
        } else {
            head_limit_y.max(by + bh + 14.0)
        };

        // Canal lateral externo para nunca cruzar o centro de balões intermediários
        let tail_base_x = if turn.speaker_x < panel_w * 0.45 {
            bx + 16.0
        } else if turn.speaker_x > panel_w * 0.55 {
            (bx + bw - 36.0).max(bx + 16.0)
        } else {
            bx + (bw * 0.5) - 11.0
        };

        let tip_x = if has_later_speech_same_speaker {
            if turn.speaker_x < panel_w * 0.45 {
                (tail_base_x - 8.0).max(bx + 4.0)
            } else {
                (tail_base_x + 18.0).min(bx + bw - 4.0)
            }
        } else {
            turn.speaker_x
        };

        let tail = BalloonTail {
            tip_x,
            tip_y: safe_tip_y,
            base_x: tail_base_x,
            base_w: 22.0,
        };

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

/// Calcula o posicionamento e acoplamento em degrau (Stepped Docking) dos balões (legado/retrocompatível)
pub fn calculate_stepped_docking(
    turns: &[DialogueTurn],
    panel_w: f64,
    panel_h: f64,
    caption_h: Option<f64>,
) -> PanelBalloonLayout {
    let mut captions = Vec::new();
    if let Some(h) = caption_h {
        captions.push(Rect::new(12.0, 12.0, panel_w - 24.0, h));
    }
    let obstacles = PanelObstacles {
        captions,
        characters: Vec::new(),
    };
    calculate_cohesive_panel_layout(turns, panel_w, panel_h, &obstacles)
}
