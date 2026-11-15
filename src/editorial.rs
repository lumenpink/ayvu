use crate::balloon::escape_xml;
use crate::typography::{measure_text_width, wrap_text};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptionStyle {
    Standard,
    Inverted,
}

/// Renderiza uma etiqueta retangular de narração ou ação (cantos retos de 90 graus)
pub fn render_caption_box_svg(
    text: &str,
    style: CaptionStyle,
    x: f64,
    y: f64,
    max_width: f64,
) -> String {
    let font_size = 12.0;
    let line_height = 16.0;
    let padding_x = 12.0;
    let padding_y = 8.0;

    let usable_width = (max_width - (padding_x * 2.0)).max(40.0) as f32;
    let lines = wrap_text(text, usable_width, font_size);

    let max_line_w = lines
        .iter()
        .map(|l| measure_text_width(l, font_size))
        .fold(0.0_f32, f32::max) as f64;

    let box_w = (max_line_w + (padding_x * 2.0)).clamp(40.0, max_width);
    let box_h = (lines.len() as f64 * line_height) + (padding_y * 2.0);

    let (bg_color, stroke_color, text_color, stroke_w) = match style {
        CaptionStyle::Standard => ("#ffffff", "#000000", "#000000", "2"),
        CaptionStyle::Inverted => ("#000000", "#000000", "#ffffff", "2"),
    };

    let mut out = String::new();

    // Retângulo com cantos 90 graus estritos (sem rx/ry)
    out.push_str(&format!(
        r##"<rect x="{x:.1}" y="{y:.1}" width="{box_w:.1}" height="{box_h:.1}" fill="{bg_color}" stroke="{stroke_color}" stroke-width="{stroke_w}" />"##
    ));

    // No modo padrão, borda interna decorativa sutil
    if style == CaptionStyle::Standard {
        out.push_str(&format!(
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="none" stroke="#000000" stroke-width="0.8" />"##,
            x + 2.5,
            y + 2.5,
            box_w - 5.0,
            box_h - 5.0
        ));
    }

    let text_x = x + padding_x;
    let text_y = y + padding_y + 11.0;

    out.push_str(&format!(
        r##"<text x="{text_x:.1}" y="{text_y:.1}" font-family="'Patrick Hand', cursive" font-size="{font_size}" font-weight="bold" fill="{text_color}">"##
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

/// Renderiza o cabeçalho editorial da prancha (título à esquerda, nome limpo da autora à direita)
pub fn render_editorial_header_svg(title: &str, author: &str, total_width: f64) -> String {
    let mut out = String::new();
    let title_x = 16.0;
    let author_x = total_width - 16.0;
    let y = 24.0;

    out.push_str("<g id=\"ayvu-editorial-header\">");
    // Título em Patrick Hand
    out.push_str(&format!(
        r##"<text x="{title_x:.1}" y="{y:.1}" font-family="'Patrick Hand', cursive" font-size="20" font-weight="bold" fill="#000000" letter-spacing="1">{}</text>"##,
        escape_xml(title)
    ));

    // Apenas o nome limpo da autora (sem prefixos artificiais)
    out.push_str(&format!(
        r##"<text x="{author_x:.1}" y="{y:.1}" text-anchor="end" font-family="'Patrick Hand', cursive" font-size="15" fill="#000000">{}</text>"##,
        escape_xml(author)
    ));

    // Linha editorial de respiro sob o cabeçalho
    out.push_str(&format!(
        r##"<line x1="16.0" y1="34.0" x2="{:.1}" y2="34.0" stroke="#000000" stroke-width="1.5" />"##,
        total_width - 16.0
    ));
    out.push_str("</g>");

    out
}

/// Renderiza o rodapé canônico Ayvu com os ícones de coração e novelo de lã 1-bit chiaroscuro
pub fn render_editorial_footer_svg(total_width: f64, y: f64) -> String {
    let mut out = String::new();
    let right_margin = 16.0;
    let text_end_x = total_width - right_margin;

    out.push_str("<g id=\"ayvu-editorial-footer\">");

    // Linha editorial superior do rodapé
    out.push_str(&format!(
        r##"<line x1="16.0" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#000000" stroke-width="1.2" />"##,
        y,
        total_width - 16.0,
        y
    ));

    let content_y = y + 18.0;

    // Ícones e textos estruturados
    // "Feito com " + [coracao] + " e " + [novelo] + " no Ayvu — https://ayvu.2lp.in"
    let link_text = "https://ayvu.2lp.in";
    let base_text_after = format!("no Ayvu — {}", link_text);

    // Medidas para posicionar ícones em linha
    let w_after = measure_text_width(&base_text_after, 12.0) as f64;
    let w_e = measure_text_width(" e ", 12.0) as f64;
    let w_feito = measure_text_width("Feito com ", 12.0) as f64;

    let pos_text_after = text_end_x - w_after;
    let pos_yarn = pos_text_after - 18.0;
    let pos_e = pos_yarn - w_e;
    let pos_heart = pos_e - 15.0;
    let pos_feito = pos_heart - w_feito;

    // Texto: "Feito com "
    out.push_str(&format!(
        r##"<text x="{pos_feito:.1}" y="{content_y:.1}" font-family="'Patrick Hand', cursive" font-size="12" fill="#000000">Feito com </text>"##
    ));

    // Ícone de Coração 1-bit
    let heart_x = pos_heart + 1.0;
    let heart_y = content_y - 10.0;
    out.push_str(&format!(
        r##"<path d="M 0 3.2 C 0 1.4 1.4 0 3.2 0 C 4.4 0 5.4 0.6 6 1.6 C 6.6 0.6 7.6 0 8.8 0 C 10.6 0 12 1.4 12 3.2 C 12 6.4 6 10.5 6 10.5 C 6 10.5 0 6.4 0 3.2 Z" fill="#000000" transform="translate({heart_x:.1}, {heart_y:.1})" />"##
    ));

    // Texto: " e "
    out.push_str(&format!(
        r##"<text x="{pos_e:.1}" y="{content_y:.1}" font-family="'Patrick Hand', cursive" font-size="12" fill="#000000"> e </text>"##
    ));

    // Ícone de Novelo de Lã 1-bit (esfera fofa com laçadas e ponta solta)
    let yarn_x = pos_yarn + 1.0;
    let yarn_y = content_y - 11.0;
    out.push_str(&format!(
        r##"<g transform="translate({yarn_x:.1}, {yarn_y:.1})">
          <circle cx="6" cy="6" r="5.5" fill="none" stroke="#000000" stroke-width="1.2" />
          <path d="M 1.5 5 C 3.5 2, 8.5 2, 10.5 5 M 2 7.5 C 4 4.5, 8 4.5, 10 7.5 M 3 9.5 C 5 7, 7 7, 9 9.5 M 5 1.5 C 4 5, 4 8, 5 10.5 M 7 1.5 C 8 5, 8 8, 7 10.5" fill="none" stroke="#000000" stroke-width="1.1" stroke-linecap="round" />
          <path d="M 10.5 7.5 C 12 8.5, 13 8, 14 9.5" fill="none" stroke="#000000" stroke-width="1.2" stroke-linecap="round" />
        </g>"##
    ));

    // Texto: "no Ayvu — https://ayvu.2lp.in"
    out.push_str(&format!(
        r##"<text x="{pos_text_after:.1}" y="{content_y:.1}" font-family="'Patrick Hand', cursive" font-size="12" fill="#000000">no Ayvu — <a href="https://ayvu.2lp.in" text-decoration="underline">https://ayvu.2lp.in</a></text>"##
    ));

    out.push_str("</g>");
    out
}
