use ayvu::editorial::{
    render_caption_box_svg, render_editorial_footer_svg, render_editorial_header_svg, CaptionStyle,
};

#[test]
fn test_caption_box_standard_and_inverted() {
    let text = "Segunda-feira, 7h02, entrada principal do HU/UFSC...";

    // Caso 1: Padrão (Fundo branco, cantos 90°)
    let svg_std = render_caption_box_svg(text, CaptionStyle::Standard, 12.0, 10.0, 260.0);
    assert!(
        svg_std.contains("<rect"),
        "Caption deve usar retângulo reto"
    );
    assert!(
        svg_std.contains("fill=\"#ffffff\"") || svg_std.contains("fill=\"#FFFFFF\""),
        "Padrão deve ser fundo branco"
    );
    assert!(
        svg_std.contains("fill=\"#000000\""),
        "Texto deve ser preto no padrão"
    );
    assert!(
        !svg_std.contains("rx="),
        "Caption box deve ter cantos retos de 90 graus"
    );

    // Caso 2: Invertido (Fundo preto, texto branco)
    let svg_inv = render_caption_box_svg(text, CaptionStyle::Inverted, 12.0, 10.0, 260.0);
    assert!(
        svg_inv.contains("fill=\"#000000\""),
        "Invertido deve ser fundo preto"
    );
    assert!(
        svg_inv.contains("fill=\"#ffffff\"") || svg_inv.contains("fill=\"#FFFFFF\""),
        "Texto deve ser branco no invertido"
    );
    assert!(
        !svg_inv.contains("rx="),
        "Caption box invertido também deve ter cantos retos"
    );
}

#[test]
fn test_editorial_header_clean_author_name() {
    let title = "A Chamada da Primeira Aula";
    let author = "Lumen Pink";
    let svg_header = render_editorial_header_svg(title, author, 1200.0);

    assert!(svg_header.contains(title), "Header deve conter o título");
    assert!(
        svg_header.contains(author),
        "Header deve conter o nome da autora"
    );
    assert!(
        !svg_header.contains("Roteiro:"),
        "Não deve ter prefixos artificiais como 'Roteiro:'"
    );
    assert!(
        !svg_header.contains("Arte:"),
        "Não deve ter prefixos artificiais como 'Arte:'"
    );
    assert!(
        !svg_header.contains("Motor:"),
        "Não deve ter prefixos artificiais como 'Motor:'"
    );
}

#[test]
fn test_editorial_footer_heart_and_yarn_1bit() {
    let total_w = 1200.0;
    let y = 380.0;
    let svg_footer = render_editorial_footer_svg(total_w, y);

    assert!(
        svg_footer.contains("Feito com"),
        "Footer deve conter o texto canônico 'Feito com'"
    );
    assert!(
        svg_footer.contains("no Ayvu"),
        "Footer deve conter 'no Ayvu'"
    );
    assert!(
        svg_footer.contains("https://ayvu.2lp.in"),
        "Footer deve conter o link do Ayvu"
    );

    // Deve conter os paths dos ícones de coração e novelo
    assert!(
        svg_footer.contains("<path"),
        "Footer deve conter elementos vetoriais <path> para os ícones"
    );
    // Deve conter o coração e o novelo (ambos em SVG vetorial)
    let path_count = svg_footer.matches("<path").count();
    assert!(
        path_count >= 2,
        "Deve haver ao menos 2 caminhos de ícone (coração e novelo)"
    );
}
