use crate::model::BalloonType;
use crate::typography::{measure_text_width, wrap_text as typo_wrap_text};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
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

/// Renderiza o contorno retangular orgânico de nanquim manual (Comic Chat / Jim Woodring style)
/// com micro-ondulações perceptíveis Bézier e rabicho triangular integrado.
pub fn render_organic_ink_rect_path(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    tail: Option<BalloonTail>,
) -> String {
    let mut d = String::new();
    let r = 2.5; // Levíssimo chanfro nos cantos característico do nanquim manual

    // Ponto inicial no topo esquerdo após o chanfro
    d.push_str(&format!("M {:.1} {:.1} ", x + r, y));

    // Aresta Superior (3 segmentos com ondulação perceptível de nanquim manual)
    let dx = (w - 2.0 * r) / 3.0;
    // Segmento 1: arco subindo até y - 1.8px
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + r + dx * 0.35,
        y - 1.8,
        x + r + dx * 0.70,
        y - 1.5,
        x + r + dx,
        y - 0.4
    ));
    // Segmento 2: ondulação descendo suavemente até y + 1.6px
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + r + dx + dx * 0.35,
        y + 1.4,
        x + r + dx + dx * 0.70,
        y + 1.8,
        x + r + 2.0 * dx,
        y + 0.3
    ));
    // Segmento 3: retorno com toque de bico de pena
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + r + 2.0 * dx + dx * 0.35,
        y - 1.5,
        x + r + 2.0 * dx + dx * 0.70,
        y - 0.8,
        x + w - r,
        y
    ));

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

    // Aresta Direita (2 segmentos com ondulação lateral de +-1.6px)
    let dy = (h - 2.0 * r) / 2.0;
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + w + 1.8,
        y + r + dy * 0.40,
        x + w + 1.5,
        y + r + dy * 0.80,
        x + w - 0.4,
        y + r + dy
    ));
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + w - 1.6,
        y + r + dy + dy * 0.40,
        x + w + 0.6,
        y + r + dy + dy * 0.80,
        x + w,
        y + h - r
    ));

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
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            (x + w - r + t_base_x2) * 0.5,
            y + h + 1.4,
            (x + w - r + t_base_x2) * 0.5,
            y + h - 1.2,
            t_base_x2,
            y + h
        ));

        let base_cx = (t_base_x1 + t_base_x2) * 0.5;
        let base_y = y + h;
        let t_dx = t.tip_x - base_cx;
        let t_dy = (safe_tip_y - base_y).max(10.0);
        let bow = if t_dx.abs() < 15.0 {
            if base_cx > 190.0 {
                -6.0
            } else {
                6.0
            }
        } else {
            0.0
        };

        let cp1_x = t_base_x2 + t_dx * 0.10 + bow;
        let cp1_y = base_y + t_dy * 0.45;
        let cp2_x = t.tip_x - t_dx * 0.25 + bow * 0.7;
        let cp2_y = safe_tip_y - t_dy * 0.25;

        let cp3_x = t.tip_x - t_dx * 0.20 + bow * 0.7;
        let cp3_y = safe_tip_y - t_dy * 0.30;
        let cp4_x = t_base_x1 + t_dx * 0.15 + bow;
        let cp4_y = base_y + t_dy * 0.45;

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
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            (t_base_x1 + x + r) * 0.5,
            y + h - 1.4,
            (t_base_x1 + x + r) * 0.5,
            y + h + 1.2,
            x + r,
            y + h
        ));
    } else {
        // Aresta inferior sem rabicho (3 segmentos ondulados)
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            x + r + 2.0 * dx + dx * 0.65,
            y + h + 1.6,
            x + r + 2.0 * dx + dx * 0.30,
            y + h - 1.2,
            x + r + 2.0 * dx,
            y + h + 0.3
        ));
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            x + r + dx + dx * 0.65,
            y + h - 1.5,
            x + r + dx + dx * 0.30,
            y + h + 1.4,
            x + r + dx,
            y + h - 0.4
        ));
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            x + r + dx * 0.65,
            y + h + 1.5,
            x + r + dx * 0.30,
            y + h - 0.8,
            x + r,
            y + h
        ));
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

    // Aresta Esquerda (2 segmentos ondulados)
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x - 1.6,
        y + r + dy + dy * 0.60,
        x + 0.8,
        y + r + dy + dy * 0.20,
        x - 0.3,
        y + r + dy
    ));
    d.push_str(&format!(
        "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
        x + 1.4,
        y + r + dy * 0.60,
        x - 1.5,
        y + r + dy * 0.20,
        x,
        y + r
    ));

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

pub const BALLOON_FONT_SIZE: f64 = 11.5;
pub const BALLOON_LINE_HEIGHT: f64 = 15.0;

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

    let bx = origin.x;
    let by = origin.y;

    let mut out = String::new();

    match balloon_type {
        BalloonType::Speech => {
            let path_d = render_organic_ink_rect_path(bx, by, bw, bh, tail);
            // Traço base suave nas arestas horizontais (1.6px) com preenchimento branco opaco
            out.push_str(&format!(
                r##"<path d="{}" fill="#ffffff" stroke="#000000" stroke-width="1.6" stroke-linejoin="round" />"##,
                path_d
            ));

            // Reforço caligráfico de bico de pena nas descidas verticais (2.5px)
            out.push_str(&format!(
                r##"<path d="M {:.1} {:.1} L {:.1} {:.1}" fill="none" stroke="#000000" stroke-width="2.5" stroke-linecap="round" />"##,
                bx + bw, by + 4.0, bx + bw, by + bh - 4.0
            ));
            out.push_str(&format!(
                r##"<path d="M {:.1} {:.1} L {:.1} {:.1}" fill="none" stroke="#000000" stroke-width="2.5" stroke-linecap="round" />"##,
                bx, by + 4.0, bx, by + bh - 4.0
            ));

            // Reforço de pressão na raiz do rabicho (2.2px afunilando em curva Bézier)
            if let Some(t) = tail {
                let t_base_x1 = t
                    .base_x
                    .clamp(bx + 4.0, (bx + bw - 4.0 - t.base_w).max(bx + 4.0));
                let t_base_x2 = (t_base_x1 + t.base_w).min(bx + bw - 4.0);
                let safe_tip_y = t.tip_y.max(by + bh + 14.0);
                let base_cx = (t_base_x1 + t_base_x2) * 0.5;
                let base_y = by + bh;
                let t_dx = t.tip_x - base_cx;
                let t_dy = (safe_tip_y - base_y).max(10.0);
                let bow = if t_dx.abs() < 15.0 {
                    if base_cx > 190.0 {
                        -6.0
                    } else {
                        6.0
                    }
                } else {
                    0.0
                };
                let cp1_x = t_base_x2 + t_dx * 0.10 + bow;
                let cp1_y = base_y + t_dy * 0.45;
                let cp2_x = t.tip_x - t_dx * 0.25 + bow * 0.7;
                let cp2_y = safe_tip_y - t_dy * 0.25;
                let cp3_x = t.tip_x - t_dx * 0.20 + bow * 0.7;
                let cp3_y = safe_tip_y - t_dy * 0.30;
                let cp4_x = t_base_x1 + t_dx * 0.15 + bow;
                let cp4_y = base_y + t_dy * 0.45;

                out.push_str(&format!(
                    r##"<path d="M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}" fill="none" stroke="#000000" stroke-width="2.2" stroke-linejoin="round" />"##,
                    t_base_x2, base_y,
                    cp1_x, cp1_y, cp2_x, cp2_y, t.tip_x, safe_tip_y,
                    cp3_x, cp3_y, cp4_x, cp4_y, t_base_x1, base_y
                ));
            }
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
            let nx = dx / len;
            let ny = dy / len;

            let r1 = 6.5;
            let c1_x = start_x + nx * 4.0;
            let c1_y = start_y + ny * 4.0;

            let r2 = 4.2;
            let c2_x = c1_x + nx * (r1 + r2 + 3.5);
            let c2_y = c1_y + ny * (r1 + r2 + 3.5);

            let r3 = 2.4;
            let c3_x = c2_x + nx * (r2 + r3 + 3.0);
            let c3_y = c2_y + ny * (r2 + r3 + 3.0);

            out.push_str(&format!(
                r##"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#ffffff" stroke="#000000" stroke-width="2" />"##,
                c1_x, c1_y, r1
            ));
            out.push_str(&format!(
                r##"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#ffffff" stroke="#000000" stroke-width="2" />"##,
                c2_x, c2_y, r2
            ));
            out.push_str(&format!(
                r##"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#ffffff" stroke="#000000" stroke-width="1.8" />"##,
                c3_x, c3_y, r3
            ));
        }
        BalloonType::Whisper => {
            let path_d = render_organic_ink_rect_path(bx, by, bw, bh, tail);
            out.push_str(&format!(
                r##"<path d="{}" fill="#ffffff" stroke="#000000" stroke-width="1.8" stroke-dasharray="4,3" stroke-linejoin="round" />"##,
                path_d
            ));
        }
    }

    let text_start_y = by + 15.0;
    out.push_str(&format!(
        r##"<text x="{:.1}" y="{:.1}" font-family="'Comic Relief', 'Comic Sans MS', sans-serif" font-size="{font_size}" fill="#000000">"##,
        bx + 10.0,
        text_start_y
    ));

    for (i, line) in lines.iter().enumerate() {
        if i == 0 {
            out.push_str(&escape_xml(line));
        } else {
            out.push_str(&format!(
                r##"<tspan x="{:.1}" dy="{line_height}">{}</tspan>"##,
                bx + 10.0,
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
    let spikes_h = 6;
    let spikes_v = 4;
    let amp = 6.0;

    d.push_str(&format!("M {:.1} {:.1} ", x, y + amp));

    // Top edge
    let seg_w = w / (spikes_h as f64);
    for i in 0..spikes_h {
        let sx = x + (i as f64) * seg_w;
        let mid_x = sx + seg_w * 0.5;
        let end_x = sx + seg_w;
        d.push_str(&format!("L {:.1} {:.1} ", mid_x, y - amp));
        d.push_str(&format!("L {:.1} {:.1} ", end_x, y + amp));
    }

    // Right edge
    let seg_h = h / (spikes_v as f64);
    for i in 0..spikes_v {
        let sy = y + amp + (i as f64) * seg_h;
        let mid_y = sy + seg_h * 0.5;
        let end_y = sy + seg_h;
        d.push_str(&format!("L {:.1} {:.1} ", x + w + amp, mid_y));
        d.push_str(&format!("L {:.1} {:.1} ", x + w - amp, end_y));
    }

    // Bottom edge with tail
    let end_y = y + h - amp;
    if let Some(t) = tail {
        let safe_tip_y = t.tip_y.max(y + h + 18.0);
        let t_base_x1 = t
            .base_x
            .clamp(x + amp, (x + w - amp - t.base_w).max(x + amp));
        let t_base_x2 = (t_base_x1 + t.base_w).min(x + w - amp);

        // Aresta inferior vai da direita (x + w) até a esquerda (x)
        d.push_str(&format!(
            "L {:.1} {:.1} ",
            (x + w + t_base_x2) * 0.5,
            y + h + amp
        ));
        d.push_str(&format!("L {:.1} {:.1} ", t_base_x2, end_y));

        let base_cx = (t_base_x1 + t_base_x2) * 0.5;
        let base_y = end_y;
        let t_dx = t.tip_x - base_cx;
        let t_dy = (safe_tip_y - base_y).max(10.0);
        let bow = if t_dx.abs() < 15.0 {
            if base_cx > 190.0 {
                -6.0
            } else {
                6.0
            }
        } else {
            0.0
        };
        let cp1_x = t_base_x2 + t_dx * 0.10 + bow;
        let cp1_y = base_y + t_dy * 0.45;
        let cp2_x = t.tip_x - t_dx * 0.25 + bow * 0.7;
        let cp2_y = safe_tip_y - t_dy * 0.25;
        let cp3_x = t.tip_x - t_dx * 0.20 + bow * 0.7;
        let cp3_y = safe_tip_y - t_dy * 0.30;
        let cp4_x = t_base_x1 + t_dx * 0.15 + bow;
        let cp4_y = base_y + t_dy * 0.45;

        // Rabicho curvo suave descendo até a boca e voltando para a base
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            cp1_x, cp1_y, cp2_x, cp2_y, t.tip_x, safe_tip_y
        ));
        d.push_str(&format!(
            "C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1} ",
            cp3_x, cp3_y, cp4_x, cp4_y, t_base_x1, end_y
        ));
        d.push_str(&format!(
            "L {:.1} {:.1} ",
            (t_base_x1 + x) * 0.5,
            y + h + amp
        ));
        d.push_str(&format!("L {:.1} {:.1} ", x + amp, end_y));
    } else {
        for i in 0..spikes_h {
            let sx = x + w - (i as f64) * seg_w;
            let mid_x = sx - seg_w * 0.5;
            let end_x = sx - seg_w;
            d.push_str(&format!("L {:.1} {:.1} ", mid_x, y + h + amp));
            d.push_str(&format!("L {:.1} {:.1} ", end_x, y + h - amp));
        }
    }

    // Left edge
    for i in 0..spikes_v {
        let sy = y + h - amp - (i as f64) * seg_h;
        let mid_y = sy - seg_h * 0.5;
        let end_y = sy - seg_h;
        d.push_str(&format!("L {:.1} {:.1} ", x - amp, mid_y));
        d.push_str(&format!("L {:.1} {:.1} ", x + amp, end_y));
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
    let usable_width = (max_width - 18.0).max(45.0) as f32;
    let lines = typo_wrap_text(&text_upper, usable_width, font_size as f32);

    let max_line_width = lines
        .iter()
        .map(|l| measure_text_width(l, font_size as f32))
        .fold(0.0_f32, f32::max) as f64;

    let bubble_width = (max_line_width + 18.0).clamp(45.0, max_width);
    let bubble_height = (lines.len() as f64 * line_height) + 12.0;
    (bubble_width, bubble_height, lines)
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
            let nx = dx / len;
            let ny = dy / len;

            let r1 = 6.5;
            let c1_x = start_x + nx * 4.0;
            let c1_y = start_y + ny * 4.0;

            let r2 = 4.2;
            let c2_x = c1_x + nx * (r1 + r2 + 3.5);
            let c2_y = c1_y + ny * (r1 + r2 + 3.5);

            let r3 = 2.4;
            let c3_x = c2_x + nx * (r2 + r3 + 3.0);
            let c3_y = c2_y + ny * (r2 + r3 + 3.0);

            out.push_str(&format!(
                r##"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#ffffff" stroke="#000000" stroke-width="2" />"##,
                c1_x, c1_y, r1
            ));
            out.push_str(&format!(
                r##"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#ffffff" stroke="#000000" stroke-width="2" />"##,
                c2_x, c2_y, r2
            ));
            out.push_str(&format!(
                r##"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#ffffff" stroke="#000000" stroke-width="1.8" />"##,
                c3_x, c3_y, r3
            ));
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
