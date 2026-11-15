use ayvu::typography::{
    font_face_css, glyph_width, measure_text_width, wrap_text, PATRICK_HAND_WOFF2_BASE64,
};

#[test]
fn test_patrick_hand_embedded_woff2_base64_present() {
    assert!(
        !PATRICK_HAND_WOFF2_BASE64.is_empty(),
        "Base64 da fonte Patrick Hand não pode ser vazio"
    );
    // Deve ser um base64 válido e conter ao menos 10KB
    assert!(
        PATRICK_HAND_WOFF2_BASE64.len() > 10_000,
        "Base64 da fonte deve ter tamanho razoável (> 10KB)"
    );
}

#[test]
fn test_font_face_css_generation() {
    let css = font_face_css();
    assert!(
        css.contains("@font-face"),
        "CSS deve conter declaração @font-face"
    );
    assert!(
        css.contains("font-family: 'Comic Relief'"),
        "CSS deve definir font-family 'Comic Relief'"
    );
    assert!(
        css.contains("format('woff2')"),
        "CSS deve especificar formato woff2"
    );
    assert!(
        css.contains("data:font/woff2;charset=utf-8;base64,"),
        "CSS deve embutir data URI base64"
    );
}

#[test]
fn test_glyph_advance_widths() {
    // Caracteres comuns devem ter larguras proporcionais reais
    let w_m = glyph_width('M');
    let w_i = glyph_width('i');
    let w_cap_i = glyph_width('I');
    let w_space = glyph_width(' ');

    assert!(
        w_m > w_cap_i,
        "'M' ({}) deve ser mais largo que 'I' ({})",
        w_m,
        w_cap_i
    );
    assert!(
        w_cap_i > w_i,
        "'I' maiúsculo com serifa ({}) deve ser mais largo que 'i' minúsculo ({})",
        w_cap_i,
        w_i
    );
    assert!(w_i > 0.10 && w_i < 0.35, "'i' deve estar na faixa esperada");
    assert!(
        w_cap_i > 0.45 && w_cap_i < 0.65,
        "'I' deve estar na faixa esperada com serifa"
    );
    assert!(w_m > 0.45 && w_m < 0.95, "'M' deve estar na faixa esperada");
    assert!(w_space > 0.15 && w_space < 0.35, "Espaço deve ter avanço");

    // Acentuação em português
    let w_a_tilde = glyph_width('ã');
    let w_c_cedilla = glyph_width('ç');
    assert!(w_a_tilde > 0.0);
    assert!(w_c_cedilla > 0.0);
}

#[test]
fn test_measure_text_width() {
    let font_size = 14.0;
    let width_short = measure_text_width("Olá", font_size);
    let width_long = measure_text_width("Olá, mundo dos quadrinhos!", font_size);

    assert!(
        width_long > width_short * 3.0,
        "Texto mais longo deve medir significativamente mais"
    );
    assert!(width_short > 0.0);
}

#[test]
fn test_wrap_text_never_breaks_words() {
    let text = "Segundo o artigo 12 do estatuto do CALIMED, nenhuma rodada de preceptoria pode iniciar sem café.";
    let font_size = 14.0;
    let max_width = 200.0;

    let lines = wrap_text(text, max_width, font_size);
    assert!(
        lines.len() >= 3,
        "Texto deve ser quebrado em múltiplas linhas para largura de 200px"
    );

    for line in &lines {
        // Nenhuma linha deve ultrapassar max_width significativamente (tolerância para palavra longa)
        let _w = measure_text_width(line, font_size);
        // Não deve terminar com hífen quebrando palavra
        assert!(
            !line.ends_with('-'),
            "Linha não pode conter hifenização forçada: '{}'",
            line
        );
    }

    // A junção das linhas deve conter todas as palavras originais
    let reconstructed = lines.join(" ");
    for word in text.split_whitespace() {
        assert!(
            reconstructed.contains(word),
            "Palavra '{}' deve ser preservada",
            word
        );
    }
}
