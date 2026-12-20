use ayvu::layout::{calculate_cohesive_panel_layout, DialogueTurn, PanelObstacles, Rect};
use ayvu::model::BalloonType;

#[test]
fn test_rect_aabb_intersection() {
    let r1 = Rect::new(10.0, 10.0, 50.0, 30.0);
    let r2 = Rect::new(40.0, 20.0, 50.0, 30.0); // Colide
    let r3 = Rect::new(70.0, 10.0, 50.0, 30.0); // Não colide

    assert!(r1.intersects(&r2));
    assert!(!r1.intersects(&r3));
}

#[test]
fn test_balloon_never_intersects_caption_box() {
    let panel_w = 380.0;
    let panel_h = 300.0;

    let caption_rect = Rect::new(12.0, 12.0, 180.0, 36.0);
    let obstacles = PanelObstacles {
        captions: vec![caption_rect],
        characters: vec![Rect::new(60.0, 120.0, 80.0, 180.0)],
    };

    let turns = vec![DialogueTurn {
        speaker: "Maresia".to_string(),
        speaker_x: 80.0,
        mouth_y: 110.0,
        text: "Partiu treino da AAAMED aqui no HU!".to_string(),
        balloon_type: BalloonType::Speech,
    }];

    let layout = calculate_cohesive_panel_layout(&turns, panel_w, panel_h, &obstacles);
    assert_eq!(layout.balloons.len(), 1);

    let b = &layout.balloons[0];
    let balloon_rect = Rect::new(b.x, b.y, b.w, b.h);

    // Invariante 1: O balão NUNCA pode se sobrepor à narração
    assert!(
        !balloon_rect.intersects(&caption_rect),
        "Balão ({:?}) colidiu com o Caption Box ({:?})!",
        balloon_rect,
        caption_rect
    );

    // Invariante 2: O balão NUNCA pode se sobrepor ao personagem
    for char_rect in &obstacles.characters {
        assert!(
            !balloon_rect.intersects(char_rect),
            "Balão ({:?}) colidiu com o personagem ({:?})!",
            balloon_rect,
            char_rect
        );
    }
}

#[test]
fn test_tail_tip_reaches_mouth_destination() {
    let panel_w = 380.0;
    let panel_h = 300.0;

    let char_top_head_y = 105.0;
    let mouth_y = 130.0;
    let speaker_x = 80.0;
    let char_rect = Rect::new(60.0, char_top_head_y, 80.0, 180.0);
    let obstacles = PanelObstacles {
        captions: vec![],
        characters: vec![char_rect],
    };

    let turns = vec![DialogueTurn {
        speaker: "Maresia".to_string(),
        speaker_x,
        mouth_y,
        text: "Fala galera!".to_string(),
        balloon_type: BalloonType::Speech,
    }];

    let layout = calculate_cohesive_panel_layout(&turns, panel_w, panel_h, &obstacles);
    let b = &layout.balloons[0];

    // Contrato do #40 (docs/balloons-comic-chat.md): no padrão Comic Chat a ponta
    // NÃO toca a âncora — para 10px antes ao longo do raio (standoff SIGGRAPH '96),
    // ~6px acima do cabelo/rosto, sem invadir a face.
    let tip_dist = ((b.tail.tip_x - speaker_x).powi(2) + (b.tail.tip_y - mouth_y).powi(2)).sqrt();
    assert!(
        (tip_dist - 10.0).abs() <= 1.5,
        "Ponta do rabicho deve parar a 10px da âncora (standoff), dist={tip_dist:.1}"
    );
    assert!(
        b.tail.tip_y < mouth_y,
        "Ponta do rabicho ({:.1}) não pode ultrapassar a âncora ({mouth_y})",
        b.tail.tip_y
    );
}

#[test]
fn test_tail_tip_stops_at_standoff_from_mouth_anchor() {
    // Variante em raio diagonal do contrato do #40: com a âncora deslocada na
    // horizontal, a distância euclidiana ponta↔âncora continua sendo o standoff
    // de 10px (é a componente vertical que muda, não a distância ao longo do raio).
    let panel_w = 380.0;
    let panel_h = 300.0;

    let mouth_y = 130.0;
    let speaker_x = 150.0;
    let char_rect = Rect::new(110.0, 105.0, 80.0, 180.0);
    let obstacles = PanelObstacles {
        captions: vec![],
        characters: vec![char_rect],
    };

    let turns = vec![DialogueTurn {
        speaker: "Maresia".to_string(),
        speaker_x,
        mouth_y,
        text: "Fala galera!".to_string(),
        balloon_type: BalloonType::Speech,
    }];

    let layout = calculate_cohesive_panel_layout(&turns, panel_w, panel_h, &obstacles);
    let b = &layout.balloons[0];

    let tip_dist = ((b.tail.tip_x - speaker_x).powi(2) + (b.tail.tip_y - mouth_y).powi(2)).sqrt();
    assert!(
        (tip_dist - 10.0).abs() <= 1.5,
        "Ponta do rabicho deve parar a 10px da âncora (standoff), dist={tip_dist:.1}"
    );
    assert!(
        b.tail.tip_y < mouth_y,
        "Ponta do rabicho ({:.1}) não pode ultrapassar a âncora ({mouth_y})",
        b.tail.tip_y
    );
}
