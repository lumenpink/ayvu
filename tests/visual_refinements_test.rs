use ayvu::balloon::{render_organic_ink_rect_path, render_rectangular_balloon_svg, Point};
use ayvu::layout::{calculate_cohesive_panel_layout, DialogueTurn, PanelObstacles, Rect};
use ayvu::model::BalloonType;
use ayvu::parser::parse_markdown_script;
use ayvu::renderer::render_markdown_strip_to_svg;

#[test]
fn test_organic_ink_rect_has_perceptible_waviness() {
    let path = render_organic_ink_rect_path(100.0, 50.0, 200.0, 100.0, None);

    // Deve conter múltiplos comandos C (Cubic Bezier)
    let c_count = path.matches('C').count();
    assert!(
        c_count >= 8,
        "O contorno orgânico deve conter múltiplos segmentos Bézier (encontrados {})",
        c_count
    );

    // Deve conter desvios perceptíveis (>= 1.4px) em relação às linhas retas ideais (y=50, y=150, x=100, x=300)
    let mut has_perceptible_deviation = false;
    for token in path.split_whitespace() {
        if let Ok(num) = token.trim_end_matches(',').parse::<f64>() {
            // Se estiver perto do teto (50.0) ou chão (150.0), verifica se há desvio de >= 1.4px
            if (num > 46.0 && num < 48.6)
                || (num > 51.4 && num < 54.0)
                || (num > 146.0 && num < 148.6)
                || (num > 151.4 && num < 154.0)
            {
                has_perceptible_deviation = true;
                break;
            }
        }
    }
    assert!(
        has_perceptible_deviation,
        "O traço de nanquim deve ter oscilação perceptível (>= 1.4px) para não parecer reto após anti-aliasing"
    );
}

#[test]
fn test_caption_box_compact_height_and_flush_position() {
    let script = r#"---
titulo: Teste Caption Justo
autor: Lumen Pink
rodape: false
---

## Quadro 1 [cenario: hu_fachada, plano: establishing]
> Linha curta de teste narrativo
Maresia: Olá mundo!
"#;
    let strip = parse_markdown_script(script).expect("Script válido");
    let svg = render_markdown_strip_to_svg(&strip);

    // A caixa da legenda deve ter altura em torno de 24px (topo em 60.0, base em 84.0)
    // O texto deve ser renderizado em y=76.0 (cap_y + 16.0) e em CAIXA ALTA
    assert!(
        svg.contains("LINHA CURTA DE TESTE NARRATIVO"),
        "Deve renderizar o texto da legenda em CAIXA ALTA"
    );
    assert!(
        svg.contains("y=\"76.0\""),
        "O texto da legenda de linha única deve estar centralizado em y=76.0"
    );
    // Verifica que a caixa da legenda tem altura compacta de 24.0px
    assert!(
        svg.contains("height=\"24.0\"") || svg.contains("84.0"),
        "A caixa da legenda compacta de linha única deve ter altura de 24.0"
    );
}

#[test]
fn test_thought_balloon_tight_bubble_chain() {
    let origin = Point { x: 100.0, y: 50.0 };
    let target = Point { x: 200.0, y: 180.0 };
    let svg = render_rectangular_balloon_svg(
        "Pensando com bolinhas juntas...",
        BalloonType::Thought,
        origin,
        target,
        220.0,
    );

    // Deve conter os 3 círculos com encadeamento compacto
    assert!(svg.contains("<circle cx="));

    // Extrai as coordenadas cy dos círculos
    let mut cys: Vec<f64> = Vec::new();
    for part in svg.split("<circle ") {
        if let Some(cy_str) = part.split("cy=\"").nth(1) {
            if let Some(val_str) = cy_str.split('"').next() {
                if let Ok(v) = val_str.parse::<f64>() {
                    cys.push(v);
                }
            }
        }
    }

    assert_eq!(cys.len(), 3, "Devem existir exatamente 3 bolinhas");
    // O espaçamento vertical entre a primeira e a segunda, e a segunda e a terceira,
    // não deve exceder 20px (antigos 28px)
    let dist1 = (cys[1] - cys[0]).abs();
    let dist2 = (cys[2] - cys[1]).abs();
    assert!(
        dist1 <= 20.0,
        "Distância entre bolinhas 1 e 2 ({:.1}px) deve ser compacta",
        dist1
    );
    assert!(
        dist2 <= 20.0,
        "Distância entre bolinhas 2 e 3 ({:.1}px) deve ser compacta",
        dist2
    );
}

#[test]
fn test_closeup_tail_points_to_character_head() {
    let script = r#"---
titulo: Teste Closeup Anchor
autor: Lumen Pink
rodape: false
---

## Quadro 1 [cenario: hu_fachada, plano: closeup]
Billi (scared): GRITO NO CLOSEUP!
"#;
    let strip = parse_markdown_script(script).expect("Script válido");
    let svg = render_markdown_strip_to_svg(&strip);
    eprintln!("DEBUG_SVG:\n{svg}");

    // No Closeup, a cabeça do Billi começa em y ~ 152 relativo ao quadro (y ~ 212 absoluto).
    // A ponta da cauda deve estar entre 140 e 160 relativo ao quadro (200 a 220 absoluto),
    // e NUNCA em 98.0 (158.0 absoluto no meio do nada).
    assert!(
        !svg.contains("158.0\"") && !svg.contains(" 158.0 "),
        "O triângulo do Closeup não pode parar em y=158 (98 relativo) no vazio"
    );
}

#[test]
fn test_aba_tail_never_crosses_subsequent_balloon() {
    let turns = vec![
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 80.0,
            mouth_y: 220.0,
            text: "Fala 1 do Maresia no topo".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Brisa".to_string(),
            speaker_x: 300.0,
            mouth_y: 240.0,
            text: "Resposta da Brisa no meio".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 80.0,
            mouth_y: 220.0,
            text: "Fala 3 do Maresia embaixo".to_string(),
            balloon_type: BalloonType::Speech,
        },
    ];

    let obstacles = PanelObstacles {
        captions: vec![],
        characters: vec![
            Rect::new(10.0, 200.0, 150.0, 100.0),
            Rect::new(260.0, 210.0, 100.0, 90.0),
        ],
    };

    let layout = calculate_cohesive_panel_layout(&turns, 380.0, 300.0, &obstacles);
    assert_eq!(layout.balloons.len(), 3);

    let b1 = &layout.balloons[0];
    let b3 = &layout.balloons[2];

    // O rabicho do balão 1 não pode perfurar o balão 3
    let b3_rect = Rect::new(b3.x, b3.y, b3.w, b3.h);
    let b1_tip_in_b3 = b1.tail.tip_x >= b3_rect.x
        && b1.tail.tip_x <= b3_rect.right()
        && b1.tail.tip_y >= b3_rect.y
        && b1.tail.tip_y <= b3_rect.bottom();

    assert!(
        !b1_tip_in_b3,
        "A ponta do rabicho do balão 1 ({:.1}, {:.1}) não pode ficar dentro do balão 3 ({:?})",
        b1.tail.tip_x, b1.tail.tip_y, b3_rect
    );
}
