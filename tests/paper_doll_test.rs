use ayvu::paper_doll::{
    assemble_paper_doll, flatten_svg_css, parse_css_rules, validate_canonical_anchors,
    wrap_png_as_layer, PaperDollLayers,
};

#[test]
fn test_validate_canonical_anchors_accepts_valid_svg_and_rejects_missing() {
    let valid = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1400" data-anchor-olhos="500,460" data-anchor-boca="500,565" data-anchor-ombro-esq="330,740" data-anchor-ombro-dir="670,740" data-safe-zone="260,180,740,980"></svg>"#;
    let anchors = validate_canonical_anchors(valid).expect("valid anchors should pass");
    assert_eq!(anchors.olhos, [500, 460]);
    assert_eq!(anchors.boca, [500, 565]);
    assert_eq!(anchors.ombro_esq, [330, 740]);
    assert_eq!(anchors.ombro_dir, [670, 740]);
    assert_eq!(anchors.safe_zone, [260, 180, 740, 980]);

    let missing = r#"<svg viewBox="0 0 1000 1400" data-anchor-olhos="500,460"></svg>"#;
    assert!(validate_canonical_anchors(missing).is_err());
}

#[test]
fn test_assemble_paper_doll_stacks_seven_layers_in_exact_z_order() {
    let layers = PaperDollLayers {
        cabelo_svg: r##"<svg viewBox="0 0 1000 1400"><g id="camada-cabelo-tras"><path class="cabelo" d="M0 0"/></g><g id="camada-cabelo-frente"><path class="cabelo" d="M1 1"/></g></svg>"##.to_string(),
        corpo_svg: r##"<svg viewBox="0 0 1000 1400"><g id="camada-corpo-base"><rect class="pele" width="10" height="10"/></g></svg>"##.to_string(),
        roupa_svg: r##"<svg viewBox="0 0 1000 1400"><g id="camada-roupa"><rect class="roupa-primaria" width="10" height="10"/></g></svg>"##.to_string(),
        cabeca_svg: r##"<svg viewBox="0 0 1000 1400"><g id="camada-cabeca-base"><circle class="pele" cx="500" cy="460" r="100"/></g></svg>"##.to_string(),
        expressao_svg: r##"<svg viewBox="0 0 1000 1400"><g id="camada-expressao"><ellipse class="rubor" cx="450" cy="500" rx="20" ry="10"/></g></svg>"##.to_string(),
        acessorios_svg: Some(r##"<svg viewBox="0 0 1000 1400"><g id="camada-acessorios"><circle cx="500" cy="400" r="5"/></g></svg>"##.to_string()),
    };

    let assembled = assemble_paper_doll(&layers).expect("should assemble 7 layers");
    let order = [
        "id=\"camada-cabelo-tras\"",
        "id=\"camada-corpo-base\"",
        "id=\"camada-roupa\"",
        "id=\"camada-cabeca-base\"",
        "id=\"camada-expressao\"",
        "id=\"camada-cabelo-frente\"",
        "id=\"camada-acessorios\"",
    ];

    let mut prev_pos = 0;
    for marker in order {
        let pos = assembled
            .find(marker)
            .unwrap_or_else(|| panic!("missing layer marker: {}", marker));
        assert!(
            pos >= prev_pos,
            "layer {} appeared out of order (pos {} < prev {})",
            marker,
            pos,
            prev_pos
        );
        prev_pos = pos;
    }

    assert!(validate_canonical_anchors(&assembled).is_ok());
}

#[test]
fn test_flatten_svg_css_inlines_classes_and_overrides_with_climate() {
    let base_css = r#"
        .pele { fill: #f5d5c6; stroke: #3a2a24; }
        .rubor { fill: #e88a8a; opacity: 0.6; }
    "#;
    let climate_css = r#"
        .pele { fill: #d8b5a8; }
    "#;

    let mut rules = parse_css_rules(base_css);
    let climate_rules = parse_css_rules(climate_css);
    rules.extend(climate_rules);

    let svg = r#"<svg viewBox="0 0 1000 1400"><style>.pele { fill: red; }</style><circle class="pele" cx="500" cy="460" r="50"/><ellipse class="rubor" cx="450" cy="500" rx="15" ry="8"/></svg>"#;
    let flat = flatten_svg_css(svg, &rules);

    assert!(!flat.contains("<style>"), "style tags must be stripped");
    assert!(
        flat.contains("fill=\"#d8b5a8\""),
        "climate CSS should override base fill: {}",
        flat
    );
    assert!(
        flat.contains("stroke=\"#3a2a24\""),
        "base stroke should be preserved: {}",
        flat
    );
    assert!(
        flat.contains("opacity=\"0.6\""),
        "rubor opacity should be inlined: {}",
        flat
    );

    let with_existing = r#"<svg viewBox="0 0 1000 1400"><g class="pele" stroke="none"></g></svg>"#;
    let flat_existing = flatten_svg_css(with_existing, &rules);
    assert_eq!(
        flat_existing.matches("stroke=").count(),
        1,
        "existing stroke attribute must be replaced, not duplicated: {}",
        flat_existing
    );
}

#[test]
fn test_wrap_png_as_layer_embeds_base64_image_in_canonical_group() {
    let fake_png = b"\x89PNG\r\n\x1a\n";
    let wrapped = wrap_png_as_layer("camada-cabeca-base", fake_png);
    assert!(wrapped.contains("<g id=\"camada-cabeca-base\">"));
    assert!(wrapped.contains("href=\"data:image/png;base64,iVBORw0KGgo=\""));
}
