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
    let max_balloon_w = (panel_w * 0.44).clamp(130.0, 175.0);

    for (i, turn) in turns.iter().enumerate() {
        let is_same_speaker_continuation = i > 0 && turn.speaker == turns[i - 1].speaker;

        let (mut bw, bh, _) = measure_balloon(&turn.text, max_balloon_w);

        // 1. Posição inicial: fusão de borda compartilhada para o mesmo falante ou alocação no topo
        let top_ceiling_y = obstacles
            .captions
            .iter()
            .map(|c| c.bottom() + 4.0)
            .fold(12.0_f64, f64::max);

        let (mut bx, mut by) = if is_same_speaker_continuation {
            let prev = &balloons[i - 1];
            bw = prev.w;
            (prev.x, prev.y + prev.h + 2.0)
        } else {
            let ideal_x = turn.speaker_x - (bw * 0.5);
            let init_x = ideal_x.clamp(12.0, (panel_w - bw - 12.0).max(12.0));
            (init_x, top_ceiling_y)
        };

        // 2. Resolução de conflito contra narração/captions (Invariante 1)
        for cap in &obstacles.captions {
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

        // 3. Empacotamento 2D rigoroso: BALÕES NUNCA SE SOBREPÕEM
        let ideal_x = bx.clamp(12.0, (panel_w - bw - 12.0).max(12.0));
        let min_y = by;
        let placed: Vec<Rect> = balloons
            .iter()
            .map(|b| Rect::new(b.x, b.y, b.w, b.h))
            .collect();
        (bx, by) = find_non_overlapping_slot(
            ideal_x,
            min_y,
            bw,
            bh,
            panel_w,
            panel_h,
            &placed,
            &obstacles.characters,
        );

        balloons.push(DockedBalloon {
            x: bx,
            y: by,
            w: bw,
            h: bh,
            text: turn.text.clone(),
            balloon_type: turn.balloon_type,
            tail: BalloonTail {
                tip_x: turn.speaker_x,
                tip_y: turn.mouth_y,
                base_x: bx + bw * 0.5 - 3.5,
                base_w: 7.0,
            },
        });
    }

    // 5. Segundo passe: canal de rabicho estreito garantindo que NENHUM rabicho cruze outro balão
    let rects: Vec<Rect> = balloons
        .iter()
        .map(|b| Rect::new(b.x, b.y, b.w, b.h))
        .collect();

    for (i, b) in balloons.iter_mut().enumerate() {
        let turn = &turns[i];
        let bx = b.x;
        let by = b.y;
        let bw = b.w;
        let bh = b.h;
        let base_y = by + bh;
        let default_base_x = if turn.speaker_x < bx + (bw * 0.4) {
            (bx + 14.0).clamp(bx + 6.0, (bx + bw - 14.0).max(bx + 6.0))
        } else if turn.speaker_x > bx + (bw * 0.6) {
            ((bx + bw - 21.0).max(bx + 14.0)).clamp(bx + 6.0, (bx + bw - 14.0).max(bx + 6.0))
        } else {
            ((bx + bw * 0.5) - 3.5).clamp(bx + 6.0, (bx + bw - 14.0).max(bx + 6.0))
        };

        // SIGGRAPH '96 standoff: stop 10px short of the target mouth point along the ray
        let base_cx = default_base_x + 3.5;
        let dx = turn.speaker_x - base_cx;
        let dy = turn.mouth_y - base_y;
        let dist = (dx * dx + dy * dy).sqrt();
        let (target_tip_x, safe_mouth_y) = if dist > 26.0 {
            let scale = (dist - 10.0) / dist;
            (
                base_cx + dx * scale,
                (base_y + dy * scale).max(base_y + 14.0),
            )
        } else {
            (turn.speaker_x, (turn.mouth_y - 4.0).max(base_y + 14.0))
        };

        let default_crosses =
            tail_crosses_any_balloon(base_cx, base_y, target_tip_x, safe_mouth_y, &rects, i);

        let (tail_base_x, tip_x, safe_tip_y) = if !default_crosses {
            (default_base_x, target_tip_x, safe_mouth_y)
        } else {
            let left_opt = (bx + 6.0, (bx - 6.0).max(4.0), base_y + 8.0);
            let right_opt = (
                (bx + bw - 13.0).max(bx + 6.0),
                (bx + bw + 6.0).min(panel_w - 4.0),
                base_y + 8.0,
            );
            let prefer_left = turn.speaker_x < bx + bw * 0.5;
            let (first, second) = if prefer_left {
                (left_opt, right_opt)
            } else {
                (right_opt, left_opt)
            };

            if !tail_crosses_any_balloon(first.0 + 3.5, base_y, first.1, first.2, &rects, i) {
                first
            } else if !tail_crosses_any_balloon(
                second.0 + 3.5,
                base_y,
                second.1,
                second.2,
                &rects,
                i,
            ) {
                second
            } else {
                first
            }
        };

        b.tail = BalloonTail {
            tip_x,
            tip_y: safe_tip_y,
            base_x: tail_base_x,
            base_w: 7.0,
        };
    }

    PanelBalloonLayout { balloons }
}

#[allow(clippy::too_many_arguments)]
fn find_non_overlapping_slot(
    ideal_x: f64,
    min_y: f64,
    bw: f64,
    bh: f64,
    panel_w: f64,
    panel_h: f64,
    placed: &[Rect],
    characters: &[Rect],
) -> (f64, f64) {
    let min_x = 12.0;
    let max_x = (panel_w - bw - 12.0).max(min_x);
    let max_y = (panel_h - bh - 12.0).max(min_y);
    let gap = 6.0;

    let mut y_candidates = vec![min_y];
    for r in placed {
        let below = r.bottom() + gap;
        if below >= min_y && below <= max_y {
            y_candidates.push(below);
        }
    }
    let mut step_y = min_y + 18.0;
    while step_y <= max_y {
        y_candidates.push(step_y);
        step_y += 18.0;
    }
    y_candidates.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    y_candidates.dedup_by(|a, b| (*a - *b).abs() < 1.0);

    let mut best: Option<(f64, f64, f64)> = None; // (score, x, y)

    for &cy in &y_candidates {
        let mut x_candidates = vec![ideal_x.clamp(min_x, max_x), min_x, max_x];
        for r in placed {
            let right_of = r.right() + gap;
            if right_of >= min_x && right_of <= max_x {
                x_candidates.push(right_of);
            }
            let left_of = r.x - bw - gap;
            if left_of >= min_x && left_of <= max_x {
                x_candidates.push(left_of);
            }
        }
        let mut step_x = min_x;
        while step_x <= max_x {
            x_candidates.push(step_x);
            step_x += 16.0;
        }

        for &cx in &x_candidates {
            let cand = Rect::new(cx, cy, bw, bh);
            let overlaps_placed = placed.iter().any(|r| {
                cand.x < r.right() + gap
                    && cand.right() + gap > r.x
                    && cand.y < r.bottom() + gap
                    && cand.bottom() + gap > r.y
            });
            if overlaps_placed {
                continue;
            }

            let char_overlap_area: f64 = characters
                .iter()
                .map(|c| {
                    let ox = (cand.right().min(c.right()) - cand.x.max(c.x)).max(0.0);
                    let oy = (cand.bottom().min(c.bottom()) - cand.y.max(c.y)).max(0.0);
                    ox * oy
                })
                .sum();

            // Prioriza manter balões no alto (cy baixo), evitar rostos/corpos e ficar perto do ideal_x
            let score = (cy - min_y) * 4.0 + char_overlap_area * 0.25 + (cx - ideal_x).abs();
            if best.is_none_or(|(bs, _, _)| score < bs) {
                best = Some((score, cx, cy));
            }
        }
    }

    if let Some((_, bx, by)) = best {
        return (bx, by);
    }

    // Fallback extremo: empilha abaixo do balão mais baixo para nunca haver sobreposição
    let lowest = placed
        .iter()
        .map(|r| r.bottom() + gap)
        .fold(min_y, f64::max);
    (ideal_x.clamp(min_x, max_x), lowest)
}

fn tail_crosses_any_balloon(
    base_cx: f64,
    base_y: f64,
    tip_x: f64,
    tip_y: f64,
    rects: &[Rect],
    self_idx: usize,
) -> bool {
    for k in 1..=12 {
        let t = (k as f64) / 12.0;
        let px = base_cx + (tip_x - base_cx) * t;
        let py = base_y + (tip_y - base_y) * t;
        for (j, r) in rects.iter().enumerate() {
            if j != self_idx
                && px >= r.x - 1.0
                && px <= r.right() + 1.0
                && py >= r.y - 1.0
                && py <= r.bottom() + 1.0
            {
                return true;
            }
        }
    }
    false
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
