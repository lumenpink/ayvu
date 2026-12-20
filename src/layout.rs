use std::collections::HashMap;

use crate::balloon::{last_line_x_bounds, measure_balloon, BalloonTail};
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

/// Página de balões gerada por quebra automática de quadro (SIGGRAPH '96 Panel Break)
#[derive(Debug, Clone, PartialEq)]
pub struct PanelBalloonPage {
    pub turn_start: usize,
    pub turn_end: usize,
    pub layout: PanelBalloonLayout,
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

/// Planeja os balões com quebra automática de quadro (SIGGRAPH '96 Panel Break) quando
/// novas falas não cabem na faixa superior sem invadir cabeças ou sobrepor balões.
pub fn plan_panel_balloon_pages(
    turns: &[DialogueTurn],
    panel_w: f64,
    panel_h: f64,
    obstacles: &PanelObstacles,
) -> Vec<PanelBalloonPage> {
    if turns.is_empty() {
        return vec![PanelBalloonPage {
            turn_start: 0,
            turn_end: 0,
            layout: PanelBalloonLayout { balloons: vec![] },
        }];
    }

    let mut pages = Vec::new();
    let mut start = 0;

    while start < turns.len() {
        let page_captions = if start == 0 {
            obstacles.captions.clone()
        } else {
            Vec::new()
        };
        let page_obstacles = PanelObstacles {
            captions: page_captions,
            characters: obstacles.characters.clone(),
        };

        let mut end = start + 1;
        while end < turns.len() {
            // Regra literal do Comic Chat (v1.0/client/panel.cpp:378):
            // máximo 5 balões por quadro e no máximo 1 balão por personagem (AvatarInPanel)
            if end - start >= 5
                || turns[start..end]
                    .iter()
                    .any(|t| t.speaker == turns[end].speaker)
            {
                break;
            }

            let candidate_layout = calculate_cohesive_panel_layout(
                &turns[start..=end],
                panel_w,
                panel_h,
                &page_obstacles,
            );
            let overflows_zone = candidate_layout.balloons.iter().any(|b| {
                let extra = if b.balloon_type == BalloonType::Shout {
                    6.0
                } else {
                    0.0
                };
                let b_bottom = b.y + b.h + extra;
                let hits_local_char = page_obstacles
                    .characters
                    .iter()
                    .any(|c| b.x < c.right() && b.x + b.w > c.x && b_bottom > c.y - 10.0);
                hits_local_char || b_bottom > panel_h * 0.56
            });

            let candidate_rects: Vec<Rect> = candidate_layout
                .balloons
                .iter()
                .map(|b| Rect::new(b.x, b.y, b.w, b.h))
                .collect();
            let has_crossing_tail = candidate_layout
                .balloons
                .iter()
                .enumerate()
                .any(|(idx, b)| {
                    let tail_cx = b.tail.base_x + b.tail.base_w * 0.5;
                    let tail_by = b.y + b.h;
                    // Rabicho encadeado no balão imediatamente seguinte do mesmo
                    // falante atravessa a borda do degrau, não é cruzamento
                    let is_chained = candidate_rects.get(idx + 1).is_some_and(|r| {
                        turns[start + idx + 1].speaker == turns[start + idx].speaker
                            && (b.tail.tip_y - (r.y + 2.5)).abs() < 1.0
                    });
                    !is_chained
                        && tail_crosses_any_balloon(
                            tail_cx,
                            tail_by,
                            b.tail.tip_x,
                            b.tail.tip_y,
                            &candidate_rects,
                            idx,
                        )
                });

            let has_crossing_pair = (0..candidate_layout.balloons.len()).any(|i| {
                ((i + 1)..candidate_layout.balloons.len()).any(|j| {
                    turns[start + i].speaker != turns[start + j].speaker
                        && tails_cross(&candidate_layout.balloons[i], &candidate_layout.balloons[j])
                })
            });

            if overflows_zone || has_crossing_tail || has_crossing_pair {
                break;
            }
            end += 1;
        }

        let final_layout =
            calculate_cohesive_panel_layout(&turns[start..end], panel_w, panel_h, &page_obstacles);
        pages.push(PanelBalloonPage {
            turn_start: start,
            turn_end: end,
            layout: final_layout,
        });
        start = end;
    }

    pages
}

/// Calcula o posicionamento de balões com resolução geométrica de não-colisão (Comic Chat style)
pub fn calculate_cohesive_panel_layout(
    turns: &[DialogueTurn],
    panel_w: f64,
    panel_h: f64,
    obstacles: &PanelObstacles,
) -> PanelBalloonLayout {
    let mut balloons: Vec<DockedBalloon> = Vec::new();
    let mut route_rgns: Vec<(f64, f64)> = Vec::new();
    let max_balloon_w = (panel_w * 0.47).clamp(130.0, 182.0);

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
            // Acoplamento em degrau (spec 35, regra 3): nasce encostado na base
            // do anterior com sobreposição de borda de 2px
            (prev.x, prev.y + prev.h - 2.0)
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

        // 3. Empacotamento 2D rigoroso (SIGGRAPH '96): ordem de leitura estrita e zero sobreposição
        let ideal_x = bx.clamp(12.0, (panel_w - bw - 12.0).max(12.0));
        let min_y = by;
        let placed: Vec<Rect> = balloons
            .iter()
            .map(|b| Rect::new(b.x, b.y, b.w, b.h))
            .collect();
        let prev_rect = placed.last().copied();
        let earlier_tails: Vec<(Rect, &DialogueTurn)> = balloons
            .iter()
            .zip(turns.iter())
            .filter(|(_, t)| t.speaker != turn.speaker)
            .map(|(b, t)| (Rect::new(b.x, b.y, b.w, b.h), t))
            .collect();
        (bx, by) = find_non_overlapping_slot(
            ideal_x,
            min_y,
            bw,
            bh,
            panel_w,
            panel_h,
            &placed,
            prev_rect,
            &earlier_tails,
            &obstacles.characters,
        );

        // SetRouteRgn (portado de microsoft/comic-chat): encolhe o corredor livre dos balões acima
        for (j, prev_b) in balloons.iter().enumerate() {
            if turns[j].speaker != turn.speaker && by >= prev_b.y + prev_b.h - 2.0 {
                if turn.speaker_x > turns[j].speaker_x {
                    route_rgns[j].1 = route_rgns[j].1.min(bx - 2.0).max(route_rgns[j].0);
                } else {
                    route_rgns[j].0 = route_rgns[j].0.max(bx + bw + 2.0).min(route_rgns[j].1);
                }
            }
        }

        let rgn_left = bx + 8.0;
        let rgn_right = (bx + bw - 8.0).max(rgn_left);
        route_rgns.push((rgn_left, rgn_right));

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
        let (last_lx, last_rx) = last_line_x_bounds(bx, bw, &turn.text, bw);
        let min_base_x = last_lx + 4.5;
        let max_base_x = (last_rx - 4.5 - 7.0).max(min_base_x);
        let default_base_x = if turn.speaker_x < bx + (bw * 0.4) {
            (min_base_x + 4.0).clamp(min_base_x, max_base_x)
        } else if turn.speaker_x > bx + (bw * 0.6) {
            (max_base_x - 4.0).clamp(min_base_x, max_base_x)
        } else {
            ((last_lx + last_rx) * 0.5 - 3.5).clamp(min_base_x, max_base_x)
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

        // Se o balão IMEDIATAMENTE seguinte for do MESMO falante e estiver logo
        // abaixo, encadeia o rabicho nele (SIGGRAPH '96; doc: balões consecutivos
        // do mesmo falante). Balão posterior do mesmo falante após interlocutor
        // (A-B-A) NÃO encadeia: o rabicho vai à boca sem perfurar o balão de baixo.
        // Sob o acoplamento em degrau (spec 35, regra 3), o balão de baixo nasce
        // 2px acima da base deste: a faixa de busca cobre o encoste
        let chained_below = rects.get(i + 1).copied().filter(|r| {
            turns[i + 1].speaker == turn.speaker
                && r.y >= by + bh - 3.0
                && r.x < bx + bw - 8.0
                && r.right() > bx + 8.0
        });

        let (tail_base_x, tip_x, safe_tip_y) = if let Some(lower) = chained_below {
            let overlap_left = bx.max(lower.x) + 8.0;
            let overlap_right = (bx + bw).min(lower.right()) - 15.0;
            let stem_x = if overlap_right >= overlap_left {
                ((overlap_left + overlap_right) * 0.5)
                    .clamp(bx + 8.0, (bx + bw - 15.0).max(bx + 8.0))
            } else {
                default_base_x
            };
            // A ponta atravessa a borda compartilhada do degrau e pousa dentro
            // do balão de baixo (lower.y + 2.5 > base deste balão sob o encoste)
            (stem_x, stem_x + 3.5, lower.y + 2.5)
        } else {
            let (rgn_l, rgn_r) = route_rgns[i];
            let rgn_mid = ((rgn_l + rgn_r) * 0.5 - 3.5).clamp(min_base_x, max_base_x);
            // Limite angular de 45° (CBWoodringNormal::AddArrow): |dx| <= dy
            let tail_dy = (safe_mouth_y - base_y).max(14.0);
            let angle_clamped = (target_tip_x - 3.5)
                .clamp(target_tip_x - tail_dy - 3.5, target_tip_x + tail_dy - 3.5)
                .clamp(rgn_l, (rgn_r - 7.0).max(rgn_l))
                .clamp(min_base_x, max_base_x);

            let preferred_base_x = if turn.balloon_type == BalloonType::Thought {
                ((last_lx + last_rx) * 0.5 - 3.5).clamp(min_base_x, max_base_x)
            } else {
                default_base_x
            };
            // Tenta primeiro o ponto no route_rgn reservado (ou centro para pensamento), depois demais pontos
            let mut candidates = vec![
                preferred_base_x,
                angle_clamped,
                rgn_mid,
                default_base_x,
                min_base_x,
                ((last_lx + last_rx) * 0.5 - 3.5).clamp(min_base_x, max_base_x),
                max_base_x,
            ];
            let mut sx = min_base_x;
            while sx <= max_base_x {
                candidates.push(sx);
                sx += 8.0;
            }
            let chosen_base_x = candidates
                .into_iter()
                .filter(|&cand_bx| {
                    !tail_crosses_any_balloon(
                        cand_bx + 3.5,
                        base_y,
                        target_tip_x,
                        safe_mouth_y,
                        &rects,
                        i,
                    )
                })
                .min_by(|a, b| {
                    (*a - preferred_base_x)
                        .abs()
                        .partial_cmp(&(*b - preferred_base_x).abs())
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or(preferred_base_x);

            (chosen_base_x, target_tip_x, safe_mouth_y)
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
    prev_rect: Option<Rect>,
    earlier_tails: &[(Rect, &DialogueTurn)],
    characters: &[Rect],
) -> (f64, f64) {
    let min_x = 8.0;
    let max_x = (panel_w - bw - 8.0).max(min_x);
    let max_y = (panel_h - bh - 12.0).max(min_y);
    let h_gap = 6.0;
    let v_gap = 9.0;
    // Acoplamento em degrau (spec 35, regra 3): balão empilhado diretamente
    // abaixo de outro encosta na base dele com sobreposição de borda de 2px.
    // O v_gap de 9px (67686bc) segue valendo onde o degrau não se aplica.
    let dock_overlap = 2.0;

    let mut y_candidates = vec![min_y];
    if let Some(prev) = prev_rect {
        if prev.y >= min_y && prev.y <= max_y {
            y_candidates.push(prev.y);
        }
        let below_prev = prev.bottom() + v_gap;
        if below_prev >= min_y && below_prev <= max_y {
            y_candidates.push(below_prev);
        }
        let dock_prev = prev.bottom() - dock_overlap;
        if dock_prev >= min_y && dock_prev <= max_y {
            y_candidates.push(dock_prev);
        }
    }
    for r in placed {
        let below = r.bottom() + v_gap;
        if below >= min_y && below <= max_y {
            y_candidates.push(below);
        }
        let dock = r.bottom() - dock_overlap;
        if dock >= min_y && dock <= max_y {
            y_candidates.push(dock);
        }
    }
    let mut step_y = min_y + 16.0;
    while step_y <= max_y {
        y_candidates.push(step_y);
        step_y += 16.0;
    }
    y_candidates.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    y_candidates.dedup_by(|a, b| (*a - *b).abs() < 1.0);

    let mut best: Option<(f64, f64, f64)> = None; // (score, x, y)

    for &cy in &y_candidates {
        let mut x_candidates = vec![ideal_x.clamp(min_x, max_x), min_x, max_x];
        for r in placed {
            let right_of = r.right() + h_gap;
            if right_of >= min_x && right_of <= max_x {
                x_candidates.push(right_of);
            }
            let left_of = r.x - bw - h_gap;
            if left_of >= min_x && left_of <= max_x {
                x_candidates.push(left_of);
            }
        }
        let mut step_x = min_x;
        while step_x <= max_x {
            x_candidates.push(step_x);
            step_x += 14.0;
        }

        for &cx in &x_candidates {
            // Invariante SIGGRAPH '96: ordem de leitura estrita (esquerda->direita, topo->base)
            if let Some(prev) = prev_rect {
                let strictly_below = cy >= prev.bottom() + v_gap - 1.0;
                // Acoplado em degrau na base do anterior (spec 35, regra 3):
                // topo na faixa do encoste, com sobreposição horizontal
                let docked_below = cy >= prev.bottom() - dock_overlap - 1.0
                    && cy <= prev.bottom() + 1.0
                    && cy >= prev.y
                    && cx < prev.right() + h_gap
                    && cx + bw > prev.x - h_gap;
                let same_row_right =
                    cy >= prev.y && cy < prev.bottom() + v_gap && cx >= prev.right() + h_gap - 1.0;
                if !strictly_below && !docked_below && !same_row_right {
                    continue;
                }
            }

            let cand = Rect::new(cx, cy, bw, bh);
            let overlaps_placed = placed.iter().any(|r| {
                let h_overlap = cand.x < r.right() + h_gap && cand.right() + h_gap > r.x;
                if !h_overlap {
                    return false;
                }
                // Encoste em degrau na base de r (spec 35, regra 3) é relação
                // legal de empilhamento, não colisão
                let docked_below = cand.y >= r.bottom() - dock_overlap
                    && cand.y <= r.bottom() + 1.0
                    && cand.y >= r.y;
                if docked_below {
                    return false;
                }
                cand.y < r.bottom() + v_gap && cand.bottom() + v_gap > r.y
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

            // Penaliza bloquear corredores de rabicho de balões anteriores
            let mut tail_block_penalty = 0.0;
            for (er, eturn) in earlier_tails {
                let er_bottom = er.bottom();
                if cy >= er_bottom - 2.0 {
                    let tail_min_x = (er.x + 8.0).min(er.right() - 8.0);
                    let tail_max_x = (er.right() - 8.0).max(tail_min_x);
                    let any_clear = [
                        tail_min_x,
                        (tail_min_x + 8.0).min(tail_max_x),
                        (tail_min_x + tail_max_x) * 0.5,
                        (tail_max_x - 8.0).max(tail_min_x),
                        tail_max_x,
                    ]
                    .iter()
                    .any(|&ax| {
                        !tail_crosses_any_balloon(
                            ax,
                            er_bottom,
                            eturn.speaker_x,
                            eturn.mouth_y,
                            &[cand],
                            usize::MAX,
                        )
                    });
                    if !any_clear {
                        tail_block_penalty += 800.0;
                    }
                }
            }

            let score = (cy - min_y) * 8.0
                + char_overlap_area * 0.01
                + tail_block_penalty
                + (cx - ideal_x).abs() * 1.2;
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
        .map(|r| r.bottom() + v_gap)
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
    let t_dx = tip_x - base_cx;
    let t_dy = (tip_y - base_y).max(10.0);
    let tail_len = (t_dx * t_dx + t_dy * t_dy).sqrt().max(10.0);
    let nx_perp = -t_dy / tail_len;
    let ny_perp = t_dx / tail_len;
    let sign = if tip_x >= base_cx { 1.0 } else { -1.0 };
    let alt = 0.08 * tail_len * sign;

    for offset_x in [-3.5_f64, 0.0, 3.5] {
        let bx0 = base_cx + offset_x;
        let cp1_x = bx0 + (tip_x - bx0) * 0.33 + nx_perp * alt;
        let cp1_y = base_y + t_dy * 0.33 + ny_perp * alt;
        let cp2_x = bx0 + (tip_x - bx0) * 0.67 + nx_perp * alt;
        let cp2_y = base_y + t_dy * 0.67 + ny_perp * alt;

        for k in 1..=14 {
            let t = (k as f64) / 14.0;
            let u = 1.0 - t;
            let px = u * u * u * bx0
                + 3.0 * u * u * t * cp1_x
                + 3.0 * u * t * t * cp2_x
                + t * t * t * tip_x;
            let py = u * u * u * base_y
                + 3.0 * u * u * t * cp1_y
                + 3.0 * u * t * t * cp2_y
                + t * t * t * tip_y;
            for (j, r) in rects.iter().enumerate() {
                if j != self_idx
                    && px >= r.x - 3.0
                    && px <= r.right() + 3.0
                    && py >= r.y - 1.0
                    && py <= r.bottom() + 1.0
                {
                    return true;
                }
            }
        }
    }
    false
}

fn sample_tail_curve(b: &DockedBalloon) -> [(f64, f64); 9] {
    let bx0 = b.tail.base_x + b.tail.base_w * 0.5;
    let base_y = b.y + b.h;
    let tip_x = b.tail.tip_x;
    let tip_y = b.tail.tip_y;
    let t_dx = tip_x - bx0;
    let t_dy = (tip_y - base_y).max(10.0);
    let tail_len = (t_dx * t_dx + t_dy * t_dy).sqrt().max(10.0);
    let nx_perp = -t_dy / tail_len;
    let ny_perp = t_dx / tail_len;
    let sign = if tip_x >= bx0 { 1.0 } else { -1.0 };
    let alt = 0.08 * tail_len * sign;
    let cp1_x = bx0 + t_dx * 0.33 + nx_perp * alt;
    let cp1_y = base_y + t_dy * 0.33 + ny_perp * alt;
    let cp2_x = bx0 + t_dx * 0.67 + nx_perp * alt;
    let cp2_y = base_y + t_dy * 0.67 + ny_perp * alt;

    let mut pts = [(0.0, 0.0); 9];
    for (k, slot) in pts.iter_mut().enumerate() {
        let t = (k as f64) / 8.0;
        let u = 1.0 - t;
        let px =
            u * u * u * bx0 + 3.0 * u * u * t * cp1_x + 3.0 * u * t * t * cp2_x + t * t * t * tip_x;
        let py = u * u * u * base_y
            + 3.0 * u * u * t * cp1_y
            + 3.0 * u * t * t * cp2_y
            + t * t * t * tip_y;
        *slot = (px, py);
    }
    pts
}

fn tails_cross(a: &DockedBalloon, b: &DockedBalloon) -> bool {
    let pa = sample_tail_curve(a);
    let pb = sample_tail_curve(b);

    let cross = |p1: (f64, f64), p2: (f64, f64), p3: (f64, f64)| -> f64 {
        (p2.0 - p1.0) * (p3.1 - p1.1) - (p2.1 - p1.1) * (p3.0 - p1.0)
    };

    for i in 0..8 {
        for j in 0..8 {
            let d1 = cross(pa[i], pa[i + 1], pb[j]);
            let d2 = cross(pa[i], pa[i + 1], pb[j + 1]);
            let d3 = cross(pb[j], pb[j + 1], pa[i]);
            let d4 = cross(pb[j], pb[j + 1], pa[i + 1]);
            if (d1 * d2) < 0.0 && (d3 * d4) < 0.0 {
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
