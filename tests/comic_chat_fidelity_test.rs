use ayvu::balloon::{render_jagged_squircle_path, BalloonTail};
use ayvu::layout::{calculate_cohesive_panel_layout, DialogueTurn, PanelObstacles};
use ayvu::model::BalloonType;
use ayvu::parser::parse_markdown_script;
use ayvu::renderer::render_markdown_strip_to_svg;
use ayvu::typography::font_face_css;

#[test]
fn test_comic_relief_font_and_all_caps() {
    let css = font_face_css();
    assert!(
        css.contains("Comic Relief"),
        "A regra @font-face deve embutir a fonte aberta Comic Relief"
    );

    let script = r#"---
titulo: Teste Caixa Alta
autor: Lumen Pink
rodape: false
---

## Quadro 1 [cenario: hu_fachada, plano: establishing]
Maresia: Olá mundo!
"#;
    let strip = parse_markdown_script(script).expect("Script válido");
    let svg = render_markdown_strip_to_svg(&strip);

    // No padrão Comic Chat e quadrinhos clássicos (Maurício de Sousa), o diálogo é em CAIXA ALTA
    assert!(
        svg.contains("OLÁ MUNDO!"),
        "O texto do balão deve ser renderizado em CAIXA ALTA"
    );
    assert!(
        !svg.contains("Olá mundo!"),
        "O texto original em minúsculas não deve permanecer no SVG"
    );
}

#[test]
fn test_balloon_max_width_is_compact() {
    let turns = vec![DialogueTurn {
        speaker: "Maresia".to_string(),
        speaker_x: 80.0,
        mouth_y: 200.0,
        text: "Uma frase razoavelmente longa que no Comic Chat quebra em várias linhas curtas"
            .to_string(),
        balloon_type: BalloonType::Speech,
    }];
    let obstacles = PanelObstacles {
        captions: vec![],
        characters: vec![],
    };

    let layout = calculate_cohesive_panel_layout(&turns, 380.0, 300.0, &obstacles);
    let b = &layout.balloons[0];

    // No Comic Chat, balões são compactos (máx ~175px para painel de 380px)
    assert!(
        b.w <= 185.0,
        "A largura do balão ({:.1}px) deve ser compacta (<= 185px) para não virar uma faixa",
        b.w
    );
}

#[test]
fn test_slender_tail_base_width() {
    let turns = vec![DialogueTurn {
        speaker: "Maresia".to_string(),
        speaker_x: 80.0,
        mouth_y: 220.0,
        text: "Oi!".to_string(),
        balloon_type: BalloonType::Speech,
    }];
    let obstacles = PanelObstacles {
        captions: vec![],
        characters: vec![],
    };

    let layout = calculate_cohesive_panel_layout(&turns, 380.0, 300.0, &obstacles);
    let b = &layout.balloons[0];

    // No Comic Chat, a base do triângulo é estreita (7px a 9px, não 22px)
    assert!(
        b.tail.base_w <= 10.0,
        "A base do rabicho ({:.1}px) deve ser fina/estreita (<= 10px)",
        b.tail.base_w
    );
}

#[test]
fn test_shout_balloon_tail_respects_base_x_no_diagonal_slash() {
    let tail = BalloonTail {
        tip_x: 450.0,
        tip_y: 200.0,
        base_x: 430.0,
        base_w: 8.0,
    };
    let path = render_jagged_squircle_path(420.0, 60.0, 160.0, 60.0, Some(tail));

    // A base do rabicho em render_jagged_squircle_path deve partir perto de base_x (430.0),
    // e NUNCA do centro ou do lado oposto
    assert!(
        path.contains("430.0") || path.contains("434.0") || path.contains("438.0"),
        "O balão de grito deve ancorar a cauda em t.base_x para evitar corte diagonal"
    );
}

#[test]
fn test_closeup_tail_tip_reaches_mouth() {
    let script = r#"---
titulo: Teste Boca Closeup
autor: Lumen Pink
rodape: false
---

## Quadro 1 [cenario: hu_fachada, plano: closeup]
Billi (scared): GRITO BEM PERTO DA BOCA!
"#;
    let strip = parse_markdown_script(script).expect("Script válido");
    let svg = render_markdown_strip_to_svg(&strip);

    // No Closeup, a boca do Billi fica em torno de y=200..215 (absoluto no SVG).
    // O rabicho deve afunilar até bem próximo da boca (y >= 195.0), não parando no alto.
    let mut found_deep_tail = false;
    for token in svg.split_whitespace() {
        if let Ok(y_val) = token.trim_end_matches(',').parse::<f64>() {
            if (190.0..=215.0).contains(&y_val) {
                found_deep_tail = true;
                break;
            }
        }
    }
    assert!(
        found_deep_tail,
        "A cauda do balão no Closeup deve descer até próximo da boca (y >= 190)"
    );
}
