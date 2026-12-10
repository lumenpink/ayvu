use std::path::Path;

use ayvu::parser::parse_markdown_script;
use ayvu::renderer::render_markdown_strip_to_svg_in_universe;
use ayvu::universe::UniversePackage;

#[test]
fn test_ufsc_universe_renders_via_universe_package() {
    let pkg = UniversePackage::load_from_dir(Path::new("universos/ufsc"))
        .expect("Deve carregar universos/ufsc/manifesto.toml");
    assert_eq!(pkg.manifest.universo.id, "ufsc");
    assert!(pkg.resolve_character_svg("aly").unwrap().is_some());

    let script = r#"---
titulo: Teste Universo UFSC
autor: Lumen Pink
rodape: false
---

## Quadro 1 [cenario: hu_fachada, plano: establishing]
Arti: Oi pessoal!
Billi (whisper): Fala baixo!
"#;
    let strip = parse_markdown_script(script).expect("Script válido");
    let svg = render_markdown_strip_to_svg_in_universe(&strip, Some(&pkg));
    assert!(svg.contains("OI PESSOAL!"));
    assert!(svg.contains("FALA BAIXO!"));
    assert!(
        !svg.contains("universe-char-outline"),
        "UFSC nao define borda_personagem_px"
    );
}

#[test]
fn test_woodring_universe_loads_vectorized_sprites_and_isolates_roster() {
    let pkg = UniversePackage::load_from_dir(Path::new("universos/woodring"))
        .expect("Deve carregar universos/woodring/manifesto.toml");
    assert_eq!(pkg.manifest.universo.id, "woodring");
    assert!(pkg.resolve_character_svg("tux").unwrap().is_some());
    assert!(pkg.resolve_character_svg("maresia").is_err());

    let script = r#"---
titulo: Teste Universo Woodring
autor: Lumen Pink
rodape: false
---

## Quadro 1 [cenario: field, plano: establishing]
Tux (happy): Bem-vindos de volta a 1996!
Glenda (thought): Tudo em SVG vetorial agora...
"#;
    let strip = parse_markdown_script(script).expect("Script válido");
    let svg = render_markdown_strip_to_svg_in_universe(&strip, Some(&pkg));
    assert!(svg.contains("BEM-VINDOS") && svg.contains("1996!"));
    assert!(svg.contains("<ellipse"));
    assert!(
        svg.contains(r#"<filter id="universe-char-outline""#),
        "Woodring define borda_personagem_px no manifesto"
    );
    assert!(svg.contains(r#"filter="url(#universe-char-outline)""#));
}
