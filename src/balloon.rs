use crate::model::BalloonType;
use crate::typography::{measure_text_width, wrap_text as typo_wrap_text};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BalloonTail {
    pub tip_x: f64,
    pub tip_y: f64,
    pub base_x: f64,
    pub base_w: f64,
}

pub fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Renderiza o contorno orgânico abaulado (Organic Squircle) com cantos suavizados
/// e rabicho unificado em um único `<path>` contínuo.
pub fn render_squircle_path(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    bow: f64,
    r: f64,
    tail: Option<BalloonTail>,
) -> String {
    let r = r.min(w / 4.0).min(h / 4.0);
    let mut d = String::new();

    // Top-left start
    d.push_str(&format!("M {:.1} {:.1} ", x + r, y));

    // Top edge (bowed upwards)
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + w * 0.25,
        y - bow,
        x + w * 0.75,
        y - bow,
        x + w - r,
        y
    ));

    // Top-right corner
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + w - r * 0.45,
        y,
        x + w,
        y + r * 0.45,
        x + w,
        y + r
    ));

    // Right edge (bowed rightwards)
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + w + bow,
        y + h * 0.25,
        x + w + bow,
        y + h * 0.75,
        x + w,
        y + h - r
    ));

    // Bottom-right corner
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + w,
        y + h - r * 0.45,
        x + w - r * 0.45,
        y + h,
        x + w - r,
        y + h
    ));

    // Bottom edge with integrated tail
    if let Some(t) = tail {
        let safe_tip_y = t.tip_y.max(y + h + 18.0);
        let t_base_x1 = t.base_x.clamp(x + r, (x + w - r - t.base_w).max(x + r));
        let t_base_x2 = (t_base_x1 + t.base_w).min(x + w - r);

        // Segment before tail (moving right to left)
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            (x + w - r + t_base_x2) * 0.5,
            y + h + bow * 0.5,
            (x + w - r + t_base_x2) * 0.5,
            y + h + bow * 0.5,
            t_base_x2,
            y + h
        ));

        // Tail wedge going down to tip and back up to base_x1
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            t_base_x2 * 0.7 + t.tip_x * 0.3,
            y + h + (safe_tip_y - (y + h)) * 0.3,
            t.tip_x * 0.8 + t_base_x2 * 0.2,
            safe_tip_y - 6.0,
            t.tip_x,
            safe_tip_y
        ));
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            t.tip_x * 0.8 + t_base_x1 * 0.2,
            safe_tip_y - 6.0,
            t_base_x1 * 0.7 + t.tip_x * 0.3,
            y + h + (safe_tip_y - (y + h)) * 0.3,
            t_base_x1,
            y + h
        ));

        // Segment after tail to bottom-left corner
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            (t_base_x1 + x + r) * 0.5,
            y + h + bow * 0.5,
            (t_base_x1 + x + r) * 0.5,
            y + h + bow * 0.5,
            x + r,
            y + h
        ));
    } else {
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            x + w * 0.75,
            y + h + bow,
            x + w * 0.25,
            y + h + bow,
            x + r,
            y + h
        ));
    }

    // Bottom-left corner
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + r * 0.45,
        y + h,
        x,
        y + h - r * 0.45,
        x,
        y + h - r
    ));

    // Left edge (bowed leftwards)
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x - bow,
        y + h * 0.75,
        x - bow,
        y + h * 0.25,
        x,
        y + r
    ));

    // Top-left corner
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} Z",
        x,
        y + r * 0.45,
        x + r * 0.45,
        y,
        x + r,
        y
    ));

    d
}

/// Subdivide uma aresta reta em ondas orgânicas para fora (portado de `AddWavies`, `v1.0/client/balloon.cpp:398`)
fn push_wavy_edge(d: &mut String, x1: f64, y1: f64, x2: f64, y2: f64, interval: f64, amp: f64) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < 2.0 {
        d.push_str(&format!("L {:.1} {:.1} ", x2, y2));
        return;
    }
    let steps = ((dist / interval).round() as usize).max(2);
    // Normal apontando para fora no sentido horário
    let nx = dy / dist;
    let ny = -dx / dist;
    let mut px = x1;
    let mut py = y1;
    for i in 0..steps {
        let t_next = ((i + 1) as f64) / (steps as f64);
        let qx = x1 + dx * t_next;
        let qy = y1 + dy * t_next;
        // No CC original: !(i & 1) projeta para fora (0 -> +amp -> 0) formando lóbulos orgânicos
        let offset = if i % 2 == 0 { amp } else { amp * 0.35 };
        let cp1_x = px + (qx - px) * 0.33 + nx * offset;
        let cp1_y = py + (qy - py) * 0.33 + ny * offset;
        let cp2_x = px + (qx - px) * 0.67 + nx * offset;
        let cp2_y = py + (qy - py) * 0.67 + ny * offset;
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            cp1_x, cp1_y, cp2_x, cp2_y, qx, qy
        ));
        px = qx;
        py = qy;
    }
}

/// Subdivide uma aresta reta em arcos convexos de nuvem (meias-elipses para fora).
fn push_cloud_edge(d: &mut String, x1: f64, y1: f64, x2: f64, y2: f64) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < 4.0 {
        d.push_str(&format!("L {:.1} {:.1} ", x2, y2));
        return;
    }
    let steps = ((dist / 22.0).round() as usize).max(1);
    let nx = dy / dist;
    let ny = -dx / dist;
    for i in 0..steps {
        let t0 = (i as f64) / (steps as f64);
        let t1 = ((i + 1) as f64) / (steps as f64);
        let mx = x1 + dx * ((t0 + t1) * 0.5) + nx * 6.5;
        let my = y1 + dy * ((t0 + t1) * 0.5) + ny * 6.5;
        let qx = x1 + dx * t1;
        let qy = y1 + dy * t1;
        d.push_str(&format!("Q {:.1} {:.1}, {:.1} {:.1} ", mx, my, qx, qy));
    }
}

/// Subdivide uma aresta reta em pontas assimétricas ligadas por semi-elipses côncavas para dentro.
fn push_shout_edge(d: &mut String, x1: f64, y1: f64, x2: f64, y2: f64, phase: usize) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < 6.0 {
        d.push_str(&format!("L {:.1} {:.1} ", x2, y2));
        return;
    }
    let steps = ((dist / 22.0).round() as usize).max(1);
    let nx = dy / dist;
    let ny = -dx / dist;
    let amps = [4.5, 8.0, 4.0, 7.5];
    for i in 0..steps {
        let t0 = (i as f64) / (steps as f64);
        let t1 = ((i + 1) as f64) / (steps as f64);
        let valley_in = 3.5 + (((i + phase) % 2) as f64) * 1.5;
        let cx = x1 + dx * ((t0 + t1) * 0.5) - nx * valley_in;
        let cy = y1 + dy * ((t0 + t1) * 0.5) - ny * valley_in;
        let peak = if i + 1 == steps {
            0.0
        } else {
            amps[(i + phase) % amps.len()]
        };
        let qx = x1 + dx * t1 + nx * peak;
        let qy = y1 + dy * t1 + ny * peak;
        d.push_str(&format!("Q {:.1} {:.1}, {:.1} {:.1} ", cx, cy, qx, qy));
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SteppedEdgeStyle {
    Wavy,
    Cloud,
    Shout,
}

fn compute_stepped_runs(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    line_widths: &[f64],
    line_height: f64,
) -> Vec<(f64, f64, f64, f64)> {
    let mut smoothed = line_widths.to_vec();
    if smoothed.len() >= 3 {
        for i in 1..(smoothed.len() - 1) {
            let neighbor_min = smoothed[i - 1].min(smoothed[i + 1]);
            if smoothed[i] < neighbor_min {
                smoothed[i] = neighbor_min;
            }
        }
    }

    let cx = x + w * 0.5;
    let mut runs: Vec<(f64, f64, f64, f64)> = Vec::new();
    for (idx, &lw) in smoothed.iter().enumerate() {
        let half_w = ((lw + 22.0) * 0.5).clamp(22.5, w * 0.5);
        let lx = (cx - half_w).max(x);
        let rx = (cx + half_w).min(x + w);
        let yt = if idx == 0 {
            y
        } else {
            y + 9.0 + (idx as f64) * line_height
        };
        let yb = if idx + 1 == smoothed.len() {
            y + h
        } else {
            y + 9.0 + ((idx + 1) as f64) * line_height
        };
        if let Some(last) = runs.last_mut() {
            if (last.2 - lx).abs() < 10.0 && (last.3 - rx).abs() < 10.0 {
                last.1 = yb;
                last.2 = last.2.min(lx);
                last.3 = last.3.max(rx);
                continue;
            }
        }
        runs.push((yt, yb, lx, rx));
    }
    runs
}

fn push_styled_edge(
    d: &mut String,
    p1: Point,
    p2: Point,
    style: SteppedEdgeStyle,
    amp: f64,
    phase: usize,
) {
    match style {
        SteppedEdgeStyle::Wavy => push_wavy_edge(d, p1.x, p1.y, p2.x, p2.y, 14.0, amp),
        SteppedEdgeStyle::Cloud => push_cloud_edge(d, p1.x, p1.y, p2.x, p2.y),
        SteppedEdgeStyle::Shout => push_shout_edge(d, p1.x, p1.y, p2.x, p2.y, phase),
    }
}

fn render_stepped_styled_path(
    origin: Point,
    size: (f64, f64),
    line_widths: &[f64],
    line_height: f64,
    tail: Option<BalloonTail>,
    style: SteppedEdgeStyle,
) -> String {
    let (x, y) = (origin.x, origin.y);
    let (w, h) = size;
    let fallback = |t: Option<BalloonTail>| match style {
        SteppedEdgeStyle::Wavy => render_organic_ink_rect_path(x, y, w, h, t),
        SteppedEdgeStyle::Cloud => render_cloud_balloon_path(x, y, w, h),
        SteppedEdgeStyle::Shout => render_jagged_squircle_path(x, y, w, h, t),
    };

    if line_widths.len() <= 1 {
        return fallback(tail);
    }

    let mut runs = compute_stepped_runs(x, y, w, h, line_widths, line_height);
    if runs.len() <= 1 {
        return fallback(tail);
    }
    // Dá folga vertical extra nos degraus onde a faixa larga extrapola a vizinha curta.
    for idx in 0..(runs.len() - 1) {
        let cur_rx = runs[idx].3;
        let next_rx = runs[idx + 1].3;
        let boundary_y = runs[idx].1;
        let step_y = if next_rx > cur_rx + 1.0 {
            (boundary_y - 9.0).max(runs[idx].0 + 4.0)
        } else if next_rx < cur_rx - 1.0 {
            (boundary_y + 4.5).min(runs[idx + 1].1 - 4.0)
        } else {
            boundary_y
        };
        runs[idx].1 = step_y;
        runs[idx + 1].0 = step_y;
    }

    let mut d = String::new();
    let r = if style == SteppedEdgeStyle::Wavy {
        4.5
    } else {
        0.0
    };
    let first_lx = runs[0].2;
    let first_rx = runs[0].3;
    let last_lx = runs.last().map(|run| run.2).unwrap_or(x);
    let last_rx = runs.last().map(|run| run.3).unwrap_or(x + w);

    // Topo
    d.push_str(&format!("M {:.1} {:.1} ", first_lx + r, y));
    push_styled_edge(
        &mut d,
        Point::new(first_lx + r, y),
        Point::new(first_rx - r, y),
        style,
        1.5,
        0,
    );
    if r > 0.0 {
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            first_rx - 0.8,
            y,
            first_rx,
            y + 0.8,
            first_rx,
            y + r
        ));
    }

    // Lado direito descendo em degraus
    for idx in 0..runs.len() {
        let (yt, yb, _, rx) = runs[idx];
        let seg_top = if idx == 0 { yt + r } else { yt };
        let seg_bot = if idx + 1 == runs.len() { yb - r } else { yb };
        if seg_bot > seg_top + 1.0 {
            push_styled_edge(
                &mut d,
                Point::new(rx, seg_top),
                Point::new(rx, seg_bot),
                style,
                1.5,
                idx + 1,
            );
        }
        if idx + 1 < runs.len() {
            let next_rx = runs[idx + 1].3;
            push_styled_edge(
                &mut d,
                Point::new(rx, yb),
                Point::new(next_rx, yb),
                style,
                1.3,
                idx + 2,
            );
        }
    }

    if r > 0.0 {
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            last_rx,
            y + h - 0.8,
            last_rx - 0.8,
            y + h,
            last_rx - r,
            y + h
        ));
    }

    // Base com rabicho
    if let Some(t) = tail {
        let safe_tip_y = t.tip_y.max(y + h + 14.0);
        let t_base_x1 = t
            .base_x
            .clamp(last_lx + r, (last_rx - r - t.base_w).max(last_lx + r));
        let t_base_x2 = (t_base_x1 + t.base_w).min(last_rx - r);

        push_styled_edge(
            &mut d,
            Point::new(last_rx - r, y + h),
            Point::new(t_base_x2, y + h),
            style,
            1.5,
            3,
        );

        let base_cx = (t_base_x1 + t_base_x2) * 0.5;
        let base_y = y + h;
        let t_dx = t.tip_x - base_cx;
        let t_dy = (safe_tip_y - base_y).max(10.0);
        let tail_len = (t_dx * t_dx + t_dy * t_dy).sqrt().max(10.0);
        let nx_perp = -t_dy / tail_len;
        let ny_perp = t_dx / tail_len;
        let sign = if t.tip_x >= base_cx { 1.0 } else { -1.0 };
        let alt = 0.08 * tail_len * sign;

        let cp1_x = t_base_x2 + (t.tip_x - t_base_x2) * 0.33 + nx_perp * alt;
        let cp1_y = base_y + t_dy * 0.33 + ny_perp * alt;
        let cp2_x = t_base_x2 + (t.tip_x - t_base_x2) * 0.67 + nx_perp * alt;
        let cp2_y = base_y + t_dy * 0.67 + ny_perp * alt;
        let cp3_x = t.tip_x + (t_base_x1 - t.tip_x) * 0.33 + nx_perp * alt;
        let cp3_y = safe_tip_y - t_dy * 0.33 + ny_perp * alt;
        let cp4_x = t.tip_x + (t_base_x1 - t.tip_x) * 0.67 + nx_perp * alt;
        let cp4_y = safe_tip_y - t_dy * 0.67 + ny_perp * alt;

        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            cp1_x, cp1_y, cp2_x, cp2_y, t.tip_x, safe_tip_y
        ));
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            cp3_x, cp3_y, cp4_x, cp4_y, t_base_x1, base_y
        ));

        push_styled_edge(
            &mut d,
            Point::new(t_base_x1, y + h),
            Point::new(last_lx + r, y + h),
            style,
            1.5,
            5,
        );
    } else {
        push_styled_edge(
            &mut d,
            Point::new(last_rx - r, y + h),
            Point::new(last_lx + r, y + h),
            style,
            1.5,
            3,
        );
    }

    if r > 0.0 {
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            last_lx + 0.8,
            y + h,
            last_lx,
            y + h - 0.8,
            last_lx,
            y + h - r
        ));
    }

    // Lado esquerdo subindo em degraus
    for idx in (0..runs.len()).rev() {
        let (yt, yb, lx, _) = runs[idx];
        let seg_bot = if idx + 1 == runs.len() { yb - r } else { yb };
        let seg_top = if idx == 0 { yt + r } else { yt };
        if seg_bot > seg_top + 1.0 {
            push_styled_edge(
                &mut d,
                Point::new(lx, seg_bot),
                Point::new(lx, seg_top),
                style,
                1.5,
                idx + 4,
            );
        }
        if idx > 0 {
            let prev_lx = runs[idx - 1].2;
            push_styled_edge(
                &mut d,
                Point::new(lx, yt),
                Point::new(prev_lx, yt),
                style,
                1.3,
                idx + 5,
            );
        }
    }

    if r > 0.0 {
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} Z",
            first_lx,
            y + 0.8,
            first_lx + 0.8,
            y,
            first_lx + r,
            y
        ));
    } else {
        d.push('Z');
    }
    d
}

/// Renderiza o contorno retangular orgânico de nanquim manual (Comic Chat / AddWavies)
pub fn render_organic_ink_rect_path(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    tail: Option<BalloonTail>,
) -> String {
    let mut d = String::new();
    let r = 4.5; // Cantos retangulares levemente suavizados (estilo Comic Chat)

    // Ponto inicial no topo esquerdo após o chanfro
    d.push_str(&format!("M {:.1} {:.1} ", x + r, y));

    // Aresta Superior (AddWavies suave e uniforme: 14px, 1.5px)
    push_wavy_edge(&mut d, x + r, y, x + w - r, y, 14.0, 1.5);

    // Canto superior-direito com leve chanfro manual
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + w - 0.8,
        y,
        x + w,
        y + 0.8,
        x + w,
        y + r
    ));

    // Aresta Direita (AddWavies)
    push_wavy_edge(&mut d, x + w, y + r, x + w, y + h - r, 14.0, 1.5);

    // Canto inferior-direito
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + w,
        y + h - 0.8,
        x + w - 0.8,
        y + h,
        x + w - r,
        y + h
    ));

    // Aresta Inferior (com rabicho se houver)
    if let Some(t) = tail {
        let safe_tip_y = t.tip_y.max(y + h + 14.0);
        let t_base_x1 = t.base_x.clamp(x + r, (x + w - r - t.base_w).max(x + r));
        let t_base_x2 = (t_base_x1 + t.base_w).min(x + w - r);

        // Segmento da direita até o rabicho
        push_wavy_edge(&mut d, x + w - r, y + h, t_base_x2, y + h, 14.0, 1.5);

        let base_cx = (t_base_x1 + t_base_x2) * 0.5;
        let base_y = y + h;
        let t_dx = t.tip_x - base_cx;
        let t_dy = (safe_tip_y - base_y).max(10.0);
        let tail_len = (t_dx * t_dx + t_dy * t_dy).sqrt().max(10.0);
        let nx_perp = -t_dy / tail_len;
        let ny_perp = t_dx / tail_len;
        let sign = if t.tip_x >= base_cx { 1.0 } else { -1.0 };
        let alt = 0.08 * tail_len * sign;

        let cp1_x = t_base_x2 + (t.tip_x - t_base_x2) * 0.33 + nx_perp * alt;
        let cp1_y = base_y + t_dy * 0.33 + ny_perp * alt;
        let cp2_x = t_base_x2 + (t.tip_x - t_base_x2) * 0.67 + nx_perp * alt;
        let cp2_y = base_y + t_dy * 0.67 + ny_perp * alt;

        let cp3_x = t.tip_x + (t_base_x1 - t.tip_x) * 0.33 + nx_perp * alt;
        let cp3_y = safe_tip_y - t_dy * 0.33 + ny_perp * alt;
        let cp4_x = t.tip_x + (t_base_x1 - t.tip_x) * 0.67 + nx_perp * alt;
        let cp4_y = safe_tip_y - t_dy * 0.67 + ny_perp * alt;

        // Descida em curva suave até a boca (estilo Comic Chat)
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            cp1_x, cp1_y, cp2_x, cp2_y, t.tip_x, safe_tip_y
        ));
        // Subida em curva afunilada de volta à base
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            cp3_x, cp3_y, cp4_x, cp4_y, t_base_x1, base_y
        ));

        // Segmento do rabicho até o canto inferior-esquerdo
        push_wavy_edge(&mut d, t_base_x1, y + h, x + r, y + h, 14.0, 1.5);
    } else {
        // Aresta inferior sem rabicho (AddWavies)
        push_wavy_edge(&mut d, x + w - r, y + h, x + r, y + h, 14.0, 1.5);
    }

    // Canto inferior-esquerdo
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + 0.8,
        y + h,
        x,
        y + h - 0.8,
        x,
        y + h - r
    ));

    // Aresta Esquerda (AddWavies)
    push_wavy_edge(&mut d, x, y + h - r, x, y + r, 14.0, 1.5);

    // Fechamento no canto superior-esquerdo
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} Z",
        x,
        y + 0.8,
        x + 0.8,
        y,
        x + r,
        y
    ));

    d
}

/// Contorno simétrico em degraus (portado de `GetFilters`/`PermuteFilters`/`CreateBalloonSpline`, `v1.0/client/balloon.cpp`)
/// Abraça a largura de cada linha centralizada com margem equidistante dos dois lados.
fn render_symmetric_stepped_cc_path(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    line_widths: &[f64],
    line_height: f64,
    tail: Option<BalloonTail>,
) -> String {
    render_stepped_styled_path(
        Point::new(x, y),
        (w, h),
        line_widths,
        line_height,
        tail,
        SteppedEdgeStyle::Wavy,
    )
}

pub const BALLOON_FONT_SIZE: f64 = 11.5;
pub const BALLOON_LINE_HEIGHT: f64 = 13.0;

/// Renderiza um balão retangular com traço de nanquim manual e tipografia Comic Relief
pub fn render_rectangular_balloon_svg(
    text: &str,
    balloon_type: BalloonType,
    origin: Point,
    target: Point,
    max_width: f64,
) -> String {
    let (bw, _, _) = measure_balloon(text, max_width);
    let bx = origin.x;
    let tail = if balloon_type == BalloonType::Thought {
        None
    } else {
        let (tail_base_x, tail_base_w) = if target.x < bx + (bw * 0.35) {
            (bx + 14.0, 7.0)
        } else if target.x > bx + (bw * 0.65) {
            ((bx + bw - 21.0).max(bx + 14.0), 7.0)
        } else {
            let mid = bx + (bw * 0.5);
            (mid - 3.5, 7.0)
        };
        Some(BalloonTail {
            tip_x: target.x,
            tip_y: target.y,
            base_x: tail_base_x,
            base_w: tail_base_w,
        })
    };
    render_rectangular_balloon_svg_with_tail(text, balloon_type, origin, tail, target, max_width)
}

/// Renderiza um balão retangular com cauda calibrada explicitamente pelo layout solver
pub fn render_rectangular_balloon_svg_with_tail(
    text: &str,
    balloon_type: BalloonType,
    origin: Point,
    tail: Option<BalloonTail>,
    target: Point,
    max_width: f64,
) -> String {
    let font_size = BALLOON_FONT_SIZE;
    let line_height = BALLOON_LINE_HEIGHT;
    let (bw, bh, lines) = measure_balloon(text, max_width);
    let line_widths: Vec<f64> = lines
        .iter()
        .map(|l| (measure_text_width(l, font_size as f32) as f64) * 1.08)
        .collect();

    let bx = origin.x;
    let by = origin.y;

    let mut out = String::new();

    match balloon_type {
        BalloonType::Speech => {
            let path_d =
                render_symmetric_stepped_cc_path(bx, by, bw, bh, &line_widths, line_height, tail);
            out.push_str(&format!(
                r##"<path d="{}" fill="#ffffff" stroke="#000000" stroke-width="1.8" stroke-linejoin="round" />"##,
                path_d
            ));
        }
        BalloonType::Shout => {
            let path_d = render_stepped_styled_path(
                Point::new(bx, by),
                (bw, bh),
                &line_widths,
                line_height,
                tail,
                SteppedEdgeStyle::Shout,
            );
            out.push_str(&format!(
                r##"<path d="{}" fill="#ffffff" stroke="#000000" stroke-width="1.9" stroke-linejoin="miter" />"##,
                path_d
            ));
        }
        BalloonType::Thought => {
            let path_d = render_stepped_styled_path(
                Point::new(bx, by),
                (bw, bh),
                &line_widths,
                line_height,
                None,
                SteppedEdgeStyle::Cloud,
            );
            out.push_str(&format!(
                r##"<path d="{}" fill="#ffffff" stroke="#000000" stroke-width="1.8" stroke-linejoin="round" />"##,
                path_d
            ));

            let runs = compute_stepped_runs(bx, by, bw, bh, &line_widths, line_height);
            let (last_lx, last_rx) = runs.last().map(|r| (r.2, r.3)).unwrap_or((bx, bx + bw));
            let mid_x = (last_lx + last_rx) * 0.5;
            let start_x = if let Some(t) = tail {
                let tail_cx = t.base_x + t.base_w * 0.5;
                if (tail_cx - mid_x).abs() > 10.0 {
                    tail_cx.clamp(last_lx + 14.0, (last_rx - 14.0).max(last_lx + 14.0))
                } else {
                    mid_x
                }
            } else {
                mid_x
            };
            let start_y = by + bh + 7.5;
            let safe_target_y = target.y.max(start_y + 20.0);
            let dx = target.x - start_x;
            let dy = safe_target_y - start_y;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let nx_perp = -dy / len;
            let ny_perp = dx / len;
            let sign = if target.x >= start_x { 1.0 } else { -1.0 };
            let alt = 0.08 * len * sign;
            let ctrl_x = start_x + dx * 0.5 + nx_perp * alt;
            let ctrl_y = start_y + dy * 0.5 + ny_perp * alt;
            let end_x = start_x + dx * 0.95;
            let end_y = start_y + dy * 0.95;

            let n_bubbles = ((len / 15.5).ceil() as usize).max(3);
            for idx in 0..n_bubbles {
                let t = (idx as f64) / ((n_bubbles - 1).max(1) as f64);
                let omt = 1.0 - t;
                let cx = omt * omt * start_x + 2.0 * omt * t * ctrl_x + t * t * end_x;
                let cy = omt * omt * start_y + 2.0 * omt * t * ctrl_y + t * t * end_y;
                let rx = 8.5 - 5.9 * t;
                let ry = 4.0 - 1.4 * t;
                let sw = 1.8 - 0.2 * t;
                out.push_str(&format!(
                    r##"<ellipse cx="{:.1}" cy="{:.1}" rx="{:.1}" ry="{:.1}" fill="#ffffff" stroke="#000000" stroke-width="{:.1}" />"##,
                    cx, cy, rx, ry, sw
                ));
            }
        }
        BalloonType::Whisper => {
            let path_d =
                render_symmetric_stepped_cc_path(bx, by, bw, bh, &line_widths, line_height, tail);
            // m_nimbusPen (v1.0/client/balloon.cpp): halo branco por trás do tracejado preto
            out.push_str(&format!(
                r##"<path d="{}" fill="#ffffff" stroke="#ffffff" stroke-width="4.2" stroke-linejoin="round" />"##,
                path_d
            ));
            out.push_str(&format!(
                r##"<path d="{}" fill="#ffffff" stroke="#000000" stroke-width="1.8" stroke-dasharray="4,3" stroke-linejoin="round" />"##,
                path_d
            ));
        }
    }

    let text_center_x = bx + bw * 0.5;
    let text_start_y = by + 17.5;
    let font_weight_attr = if balloon_type == BalloonType::Shout {
        r#" font-weight="bold""#
    } else {
        ""
    };
    out.push_str(&format!(
        r##"<text x="{:.1}" y="{:.1}" text-anchor="middle" font-family="'Comic Relief', 'Comic Sans MS', sans-serif" font-size="{font_size}"{font_weight_attr} fill="#000000">"##,
        text_center_x,
        text_start_y
    ));

    for (i, line) in lines.iter().enumerate() {
        if i == 0 {
            out.push_str(&escape_xml(line));
        } else {
            out.push_str(&format!(
                r##"<tspan x="{:.1}" dy="{line_height}">{}</tspan>"##,
                text_center_x,
                escape_xml(line)
            ));
        }
    }
    out.push_str("</text>");

    out
}

/// Renderiza contorno serrilhado/pontiagudo (Jagged Squircle) para gritos e pânico
pub fn render_jagged_squircle_path(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    tail: Option<BalloonTail>,
) -> String {
    let mut d = String::new();
    let spikes_h = 8;
    let spikes_v = 4;
    let amp = 4.0;
    let h_amps = [4.0, 8.0, 4.5, 8.5, 4.0, 7.5, 5.0, 8.0];
    let v_amps = [4.5, 8.0, 4.5, 7.5];

    d.push_str(&format!("M {:.1} {:.1} ", x - 3.0, y - 3.0));

    // Borda superior: semi-elipses côncavas para dentro (Q) ligando pontas externas assimétricas
    let seg_w = w / (spikes_h as f64);
    for i in 0..spikes_h {
        let sx = x + (i as f64) * seg_w;
        let end_x = sx + seg_w;
        let ctrl_x = (sx + end_x) * 0.5;
        let peak_next = if i + 1 == spikes_h {
            3.5
        } else {
            h_amps[(i + 1) % h_amps.len()]
        };
        let end_px = if i + 1 == spikes_h {
            x + w + 3.0
        } else {
            end_x
        };
        let valley_in = 3.5 + ((i % 2) as f64) * 1.5;
        d.push_str(&format!(
            "Q {:.1} {:.1}, {:.1} {:.1} ",
            ctrl_x,
            y + valley_in,
            end_px,
            y - peak_next
        ));
    }

    // Borda direita: semi-elipses côncavas para dentro
    let seg_h = h / (spikes_v as f64);
    for i in 0..spikes_v {
        let sy = y + (i as f64) * seg_h;
        let end_y = sy + seg_h;
        let ctrl_y = (sy + end_y) * 0.5;
        let peak_next = if i + 1 == spikes_v {
            3.5
        } else {
            v_amps[(i + 1) % v_amps.len()]
        };
        let end_py = if i + 1 == spikes_v {
            y + h + 3.0
        } else {
            end_y
        };
        let valley_in = 3.5 + ((i % 2) as f64) * 1.5;
        d.push_str(&format!(
            "Q {:.1} {:.1}, {:.1} {:.1} ",
            x + w - valley_in,
            ctrl_y,
            x + w + peak_next,
            end_py
        ));
    }

    // Borda inferior com rabicho ou semi-elipses côncavas
    let end_y = y + h - amp;
    if let Some(t) = tail {
        let safe_tip_y = t.tip_y.max(y + h + 14.0);
        let t_base_x1 = t
            .base_x
            .clamp(x + amp, (x + w - amp - t.base_w).max(x + amp));
        let t_base_x2 = (t_base_x1 + t.base_w).min(x + w - amp);

        let right_span = (x + w - t_base_x2).max(0.0);
        let right_steps = ((right_span / seg_w).round() as usize).max(1);
        for i in 0..right_steps {
            let sx = (x + w + 3.0) - (right_span + 3.0) * (i as f64) / (right_steps as f64);
            let ex = (x + w + 3.0) - (right_span + 3.0) * ((i + 1) as f64) / (right_steps as f64);
            let cx = (sx + ex) * 0.5;
            let valley_in = 3.5 + ((i % 2) as f64) * 1.5;
            let peak_next = if i + 1 == right_steps {
                0.0
            } else {
                h_amps[(i + 2) % h_amps.len()]
            };
            let ey = if i + 1 == right_steps {
                end_y
            } else {
                y + h + peak_next
            };
            if i + 1 == right_steps {
                d.push_str(&format!(
                    "Q {:.1} {:.1}, {:.1} {:.1} ",
                    cx,
                    y + h - valley_in,
                    ex,
                    ey
                ));
                d.push_str(&format!("L {:.1} {:.1} ", t_base_x2, end_y));
            } else {
                d.push_str(&format!(
                    "Q {:.1} {:.1}, {:.1} {:.1} ",
                    cx,
                    y + h - valley_in,
                    ex,
                    ey
                ));
            }
        }

        let base_cx = (t_base_x1 + t_base_x2) * 0.5;
        let base_y = end_y;
        let t_dx = t.tip_x - base_cx;
        let t_dy = (safe_tip_y - base_y).max(10.0);
        let tail_len = (t_dx * t_dx + t_dy * t_dy).sqrt().max(10.0);
        let nx_perp = -t_dy / tail_len;
        let ny_perp = t_dx / tail_len;
        let sign = if t.tip_x >= base_cx { 1.0 } else { -1.0 };
        let alt = 0.08 * tail_len * sign;

        let cp1_x = t_base_x2 + (t.tip_x - t_base_x2) * 0.33 + nx_perp * alt;
        let cp1_y = base_y + t_dy * 0.33 + ny_perp * alt;
        let cp2_x = t_base_x2 + (t.tip_x - t_base_x2) * 0.67 + nx_perp * alt;
        let cp2_y = base_y + t_dy * 0.67 + ny_perp * alt;
        let cp3_x = t.tip_x + (t_base_x1 - t.tip_x) * 0.33 + nx_perp * alt;
        let cp3_y = safe_tip_y - t_dy * 0.33 + ny_perp * alt;
        let cp4_x = t.tip_x + (t_base_x1 - t.tip_x) * 0.67 + nx_perp * alt;
        let cp4_y = safe_tip_y - t_dy * 0.67 + ny_perp * alt;

        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            cp1_x, cp1_y, cp2_x, cp2_y, t.tip_x, safe_tip_y
        ));
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            cp3_x, cp3_y, cp4_x, cp4_y, t_base_x1, end_y
        ));

        let left_span = (t_base_x1 - x).max(0.0);
        let left_steps = ((left_span / seg_w).round() as usize).max(1);
        for i in 0..left_steps {
            let sx = t_base_x1 - (left_span + 3.0) * (i as f64) / (left_steps as f64);
            let ex = t_base_x1 - (left_span + 3.0) * ((i + 1) as f64) / (left_steps as f64);
            let cx = (sx + ex) * 0.5;
            let valley_in = 3.5 + ((i % 2) as f64) * 1.5;
            let peak_next = if i + 1 == left_steps {
                3.0
            } else {
                h_amps[(i + 4) % h_amps.len()]
            };
            d.push_str(&format!(
                "Q {:.1} {:.1}, {:.1} {:.1} ",
                cx,
                y + h - valley_in,
                ex,
                y + h + peak_next
            ));
        }
    } else {
        for i in 0..spikes_h {
            let sx = x + w - (i as f64) * seg_w;
            let end_x = sx - seg_w;
            let ctrl_x = (sx + end_x) * 0.5;
            let peak_next = if i + 1 == spikes_h {
                3.5
            } else {
                h_amps[(i + 2) % h_amps.len()]
            };
            let end_px = if i + 1 == spikes_h { x - 3.0 } else { end_x };
            let valley_in = 3.5 + ((i % 2) as f64) * 1.5;
            d.push_str(&format!(
                "Q {:.1} {:.1}, {:.1} {:.1} ",
                ctrl_x,
                y + h - valley_in,
                end_px,
                y + h + peak_next
            ));
        }
    }

    // Borda esquerda: semi-elipses côncavas para dentro
    for i in 0..spikes_v {
        let sy = y + h - (i as f64) * seg_h;
        let end_y = sy - seg_h;
        let ctrl_y = (sy + end_y) * 0.5;
        let peak_next = if i + 1 == spikes_v {
            3.0
        } else {
            v_amps[(i + 1) % v_amps.len()]
        };
        let end_py = if i + 1 == spikes_v { y - 3.0 } else { end_y };
        let valley_in = 3.5 + ((i % 2) as f64) * 1.5;
        d.push_str(&format!(
            "Q {:.1} {:.1}, {:.1} {:.1} ",
            x + valley_in,
            ctrl_y,
            x - peak_next,
            end_py
        ));
    }

    d.push('Z');
    d
}

/// Renderiza contorno em nuvem de arcos compactos para pensamentos
pub fn render_cloud_balloon_path(x: f64, y: f64, w: f64, h: f64) -> String {
    let mut d = String::new();
    let num_arcs_x = 5;
    let num_arcs_y = 3;
    let arc_w = w / (num_arcs_x as f64);
    let arc_h = h / (num_arcs_y as f64);

    d.push_str(&format!("M {:.1} {:.1} ", x, y + arc_h * 0.5));

    // Top side arcs
    for i in 0..num_arcs_x {
        let ax1 = x + (i as f64) * arc_w;
        let ax2 = ax1 + arc_w;
        let cx = (ax1 + ax2) * 0.5;
        let cy = y - 6.0;
        d.push_str(&format!("Q {:.1} {:.1}, {:.1} {:.1} ", cx, cy, ax2, y));
    }

    // Right side arcs
    for i in 0..num_arcs_y {
        let ay1 = y + (i as f64) * arc_h;
        let ay2 = ay1 + arc_h;
        let cx = x + w + 6.0;
        let cy = (ay1 + ay2) * 0.5;
        d.push_str(&format!("Q {:.1} {:.1}, {:.1} {:.1} ", cx, cy, x + w, ay2));
    }

    // Bottom side arcs
    for i in 0..num_arcs_x {
        let ax1 = x + w - (i as f64) * arc_w;
        let ax2 = ax1 - arc_w;
        let cx = (ax1 + ax2) * 0.5;
        let cy = y + h + 6.0;
        d.push_str(&format!("Q {:.1} {:.1}, {:.1} {:.1} ", cx, cy, ax2, y + h));
    }

    // Left side arcs
    for i in 0..num_arcs_y {
        let ay1 = y + h - (i as f64) * arc_h;
        let ay2 = ay1 - arc_h;
        let cx = x - 6.0;
        let cy = (ay1 + ay2) * 0.5;
        d.push_str(&format!("Q {:.1} {:.1}, {:.1} {:.1} ", cx, cy, x, ay2));
    }

    d.push('Z');
    d
}

/// Mede balão baseado na tipografia Comic Relief em caixa alta
pub fn measure_balloon(text: &str, max_width: f64) -> (f64, f64, Vec<String>) {
    let font_size = BALLOON_FONT_SIZE;
    let line_height = BALLOON_LINE_HEIGHT;
    let text_upper = text.to_uppercase();
    let usable_width = (max_width - 24.0).max(45.0) as f32;
    let lines = typo_wrap_text(&text_upper, usable_width, font_size as f32);

    let max_line_width = lines
        .iter()
        .map(|l| (measure_text_width(l, font_size as f32) as f64) * 1.08)
        .fold(0.0_f64, f64::max);

    let bubble_width = (max_line_width + 22.0).clamp(45.0, max_width);
    let bubble_height = (lines.len() as f64 * line_height) + 13.5;
    (bubble_width, bubble_height, lines)
}

/// Retorna os limites horizontais reais `(last_lx, last_rx)` da última faixa do balão em degraus.
pub fn last_line_x_bounds(x: f64, w: f64, text: &str, max_width: f64) -> (f64, f64) {
    let font_size = BALLOON_FONT_SIZE;
    let line_height = BALLOON_LINE_HEIGHT;
    let (_, bh, lines) = measure_balloon(text, max_width);
    let line_widths: Vec<f64> = lines
        .iter()
        .map(|l| (measure_text_width(l, font_size as f32) as f64) * 1.08)
        .collect();
    if line_widths.len() <= 1 {
        return (x, x + w);
    }
    let runs = compute_stepped_runs(x, 0.0, w, bh, &line_widths, line_height);
    if runs.len() <= 1 {
        return (x, x + w);
    }
    runs.last().map(|r| (r.2, r.3)).unwrap_or((x, x + w))
}

/// Renderiza um balão completo em SVG vetorial 1-bit com tipografia Comic Relief
pub fn render_balloon_svg(
    text: &str,
    balloon_type: BalloonType,
    origin: Point,
    target: Point,
    max_width: f64,
) -> String {
    let font_size = BALLOON_FONT_SIZE;
    let line_height = BALLOON_LINE_HEIGHT;
    let (bw, bh, lines) = measure_balloon(text, max_width);

    let bx = origin.x;
    let by = origin.y;

    let tail = if balloon_type == BalloonType::Thought {
        None
    } else {
        let (tail_base_x, tail_base_w) = if target.x < bx + (bw * 0.35) {
            (bx + 14.0, 7.0)
        } else if target.x > bx + (bw * 0.65) {
            ((bx + bw - 21.0).max(bx + 14.0), 7.0)
        } else {
            let mid = bx + (bw * 0.5);
            (mid - 3.5, 7.0)
        };
        Some(BalloonTail {
            tip_x: target.x,
            tip_y: target.y,
            base_x: tail_base_x,
            base_w: tail_base_w,
        })
    };

    let mut out = String::new();

    match balloon_type {
        BalloonType::Speech => {
            let path_d = render_squircle_path(bx, by, bw, bh, 3.5, 6.0, tail);
            out.push_str(&format!(
                r##"<path d="{}" fill="#ffffff" stroke="#000000" stroke-width="2.0" stroke-linejoin="round" />"##,
                path_d
            ));
        }
        BalloonType::Shout => {
            let path_d = render_jagged_squircle_path(bx, by, bw, bh, tail);
            out.push_str(&format!(
                r##"<path d="{}" fill="#ffffff" stroke="#000000" stroke-width="3.5" stroke-linejoin="miter" />"##,
                path_d
            ));
        }
        BalloonType::Thought => {
            let path_d = render_cloud_balloon_path(bx, by, bw, bh);
            out.push_str(&format!(
                r##"<path d="{}" fill="#ffffff" stroke="#000000" stroke-width="2.0" />"##,
                path_d
            ));

            let start_x = if target.x < bx + bw * 0.35 {
                bx + 18.0
            } else if target.x > bx + bw * 0.65 {
                bx + bw - 18.0
            } else {
                bx + bw * 0.5
            };
            let start_y = by + bh + 4.0;
            let safe_target_y = target.y.max(start_y + 20.0);
            let dx = target.x - start_x;
            let dy = safe_target_y - start_y;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            // CBWoodringThink::Draw: distribui as bolhas ao longo de toda a distância até o ponto-alvo
            let n_bubbles = ((len / 18.0).ceil() as usize).clamp(3, 6);
            for idx in 0..n_bubbles {
                let t = (idx as f64) / ((n_bubbles - 1).max(1) as f64);
                let cx = start_x + dx * (0.08 + 0.88 * t);
                let cy = start_y + dy * (0.08 + 0.88 * t);
                let r = 6.2 - 3.8 * t;
                let sw = 2.0 - 0.3 * t;
                out.push_str(&format!(
                    r##"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#ffffff" stroke="#000000" stroke-width="{:.1}" />"##,
                    cx, cy, r, sw
                ));
            }
        }
        BalloonType::Whisper => {
            let path_d = render_squircle_path(bx, by, bw, bh, 3.0, 6.0, tail);
            out.push_str(&format!(
                r##"<path d="{}" fill="#ffffff" stroke="#000000" stroke-width="1.8" stroke-dasharray="4,3" stroke-linejoin="round" />"##,
                path_d
            ));
        }
    }

    // Texto no interior do balão com fonte Comic Relief
    let text_x = bx + 9.0;
    let text_y = by + 15.0;

    out.push_str(&format!(
        r##"<text x="{text_x:.1}" y="{text_y:.1}" font-family="'Comic Relief', 'Comic Sans MS', sans-serif" font-size="{font_size}" fill="#000000">"##
    ));

    for (i, line) in lines.iter().enumerate() {
        if i == 0 {
            out.push_str(&escape_xml(line));
        } else {
            out.push_str(&format!(
                r##"<tspan x="{text_x:.1}" dy="{line_height}">{}</tspan>"##,
                escape_xml(line)
            ));
        }
    }
    out.push_str("</text>");

    out
}
