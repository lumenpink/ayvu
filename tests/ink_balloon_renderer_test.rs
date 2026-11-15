use ayvu::balloon::{render_organic_ink_rect_path, BalloonTail};
use ayvu::layout::{calculate_cohesive_panel_layout, DialogueTurn, PanelObstacles, Rect};
use ayvu::model::BalloonType;

#[test]
fn test_organic_ink_rect_path_generation() {
    let x = 20.0;
    let y = 30.0;
    let w = 200.0;
    let h = 80.0;

    // Gera um contorno orgânico de nanquim para o corpo retangular
    let path_d = render_organic_ink_rect_path(x, y, w, h, None);

    assert!(path_d.starts_with("M "));
    assert!(path_d.ends_with("Z"));
    // Deve conter curvas Bézier suaves ('C' ou 'S') que quebram a rigidez de um retângulo mecânico
    assert!(
        path_d.contains('C') || path_d.contains('Q'),
        "Traço de nanquim deve conter pontos de controle orgânicos"
    );
}

#[test]
fn test_organic_ink_rect_with_tail() {
    let x = 20.0;
    let y = 30.0;
    let w = 200.0;
    let h = 80.0;
    let tail = BalloonTail {
        tip_x: 80.0,
        tip_y: 150.0,
        base_x: 60.0,
        base_w: 20.0,
    };

    let path_d = render_organic_ink_rect_path(x, y, w, h, Some(tail));
    assert!(path_d.starts_with("M "));
    assert!(path_d.ends_with("Z"));
    // A ponta do rabicho deve estar no path
    assert!(path_d.contains("80") && path_d.contains("150"));
}

#[test]
fn test_shared_border_balloon_docking() {
    let panel_w = 380.0;
    let panel_h = 300.0;

    let turns = vec![
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 80.0,
            mouth_y: 180.0,
            text: "Primeira parte da fala do Maresia.".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 80.0,
            mouth_y: 180.0,
            text: "Segunda parte que compartilha a borda!".to_string(),
            balloon_type: BalloonType::Speech,
        },
    ];

    let obstacles = PanelObstacles::default();
    let layout = calculate_cohesive_panel_layout(&turns, panel_w, panel_h, &obstacles);

    assert_eq!(layout.balloons.len(), 2);
    let b1 = &layout.balloons[0];
    let b2 = &layout.balloons[1];

    // Quando o mesmo falante continua falando em sequência no mesmo bloco,
    // os balões compartilham a borda vertical (sem vão vazio)
    assert!(
        (b2.y - (b1.y + b1.h)).abs() <= 2.0,
        "Balões contíguos do mesmo falante devem encostar perfeitamente (b1.bottom: {:.1}, b2.y: {:.1})",
        b1.y + b1.h,
        b2.y
    );
}

#[test]
fn test_flush_top_caption_clears_dialogue_area() {
    let panel_w = 380.0;
    let panel_h = 300.0;
    let caption_h = 38.0;

    // Narração colada no topo do quadro (flush top)
    let flush_caption = Rect::new(0.0, 0.0, panel_w, caption_h);
    let obstacles = PanelObstacles {
        captions: vec![flush_caption],
        characters: vec![],
    };

    let turns = vec![DialogueTurn {
        speaker: "Maresia".to_string(),
        speaker_x: 80.0,
        mouth_y: 180.0,
        text: "Fala após a narração.".to_string(),
        balloon_type: BalloonType::Speech,
    }];

    let layout = calculate_cohesive_panel_layout(&turns, panel_w, panel_h, &obstacles);
    let b = &layout.balloons[0];

    // O balão de diálogo DEVE começar estritamente abaixo da narração
    assert!(
        b.y >= caption_h + 4.0,
        "Balão de diálogo ({:.1}) deve iniciar abaixo da narração integrada ({:.1})",
        b.y,
        caption_h
    );
}
