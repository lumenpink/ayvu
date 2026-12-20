use ayvu::layout::{calculate_stepped_docking, DialogueTurn, SceneContinuityTracker};
use ayvu::model::BalloonType;

#[test]
fn test_stepped_docking_two_speakers_left_to_right() {
    let panel_w = 380.0;
    let panel_h = 300.0;

    let turns = vec![
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 95.0,
            mouth_y: 160.0,
            text: "Você viu o edital do internato?!".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Brisa".to_string(),
            speaker_x: 285.0,
            mouth_y: 190.0,
            text: "Relaxa! A Villarrenal vai dominar a pediatria com folga.".to_string(),
            balloon_type: BalloonType::Speech,
        },
    ];

    let layout = calculate_stepped_docking(&turns, panel_w, panel_h, None);
    assert_eq!(layout.balloons.len(), 2);

    let b1 = &layout.balloons[0];
    let b2 = &layout.balloons[1];

    // O primeiro balão nasce no topo-esquerda próximo do primeiro falante (Maresia na esquerda)
    assert!(b1.y <= 20.0, "Primeiro balão deve nascer ancorado no topo");
    assert!(
        b1.x < panel_w * 0.4,
        "Primeiro balão deve nascer no lado esquerdo"
    );

    // No Comic Chat, o segundo balão (Brisa na direita) disputa e fica no topo com leve degrau Z
    assert!(
        b2.y <= 24.0,
        "Segundo balão deve nascer no topo com leve degrau Z (<= 24.0), foi {:.1}",
        b2.y
    );
    // E se desloca para o lado direito em direção à Brisa
    assert!(
        b2.x > b1.x,
        "Segundo balão deve se deslocar horizontalmente para a direita"
    );

    // Rabichos devem apontar estritamente para fora e para baixo
    assert!(
        b1.tail.tip_y >= b1.y + b1.h + 15.0,
        "Rabicho de b1 deve ser descendente"
    );
    assert!(
        b2.tail.tip_y >= b2.y + b2.h + 15.0,
        "Rabicho de b2 deve ser descendente"
    );
}

#[test]
fn test_stepped_docking_general_between_speakers() {
    // Spec 35, seção 3, regra 3 (#47): o acoplamento em degrau é GERAL.
    // Quando o segundo balão (de outro falante) empilha abaixo do primeiro,
    // ele encosta na base do anterior com sobreposição de borda de 2px,
    // deslocado horizontalmente em direção ao eixo X do segundo falante —
    // não fica o vão uniforme de 9px.
    let panel_w = 380.0;
    let panel_h = 300.0;

    let turns = vec![
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 60.0,
            mouth_y: 180.0,
            text: "Primeira fala bem larga de quem está à esquerda do quadro todo.".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Neblina".to_string(),
            speaker_x: 170.0,
            mouth_y: 190.0,
            text: "Segunda fala também larga, de outra falante, que empilha abaixo.".to_string(),
            balloon_type: BalloonType::Speech,
        },
    ];

    let layout = calculate_stepped_docking(&turns, panel_w, panel_h, None);
    assert_eq!(layout.balloons.len(), 2);

    let b1 = &layout.balloons[0];
    let b2 = &layout.balloons[1];

    // O segundo balão empilha abaixo do primeiro (não cabe na mesma linha)
    assert!(
        b2.y > b1.y,
        "Segundo balão deve empilhar abaixo do primeiro (b1.y: {:.1}, b2.y: {:.1})",
        b1.y,
        b2.y
    );
    // Acoplamento em degrau: encosta na base do anterior com sobreposição de até 2px
    assert!(
        b2.y <= b1.y + b1.h + 0.5 && b2.y >= b1.y + b1.h - 2.5,
        "Balão empilhado deve acoplar na base do anterior (b1.bottom: {:.1}, b2.y: {:.1})",
        b1.y + b1.h,
        b2.y
    );
    // Deslocado horizontalmente em direção ao eixo X da segunda falante
    assert!(
        b2.x > b1.x,
        "Balão acoplado deve se deslocar em direção à segunda falante (b1.x: {:.1}, b2.x: {:.1})",
        b1.x,
        b2.x
    );
}

#[test]
fn test_stepped_docking_three_turns_a_b_a() {
    let panel_w = 380.0;
    let panel_h = 300.0;

    let turns = vec![
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 95.0,
            mouth_y: 160.0,
            text: "Primeira fala".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Brisa".to_string(),
            speaker_x: 285.0,
            mouth_y: 190.0,
            text: "Resposta rápida".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 95.0,
            mouth_y: 160.0,
            text: "Tréplica no mesmo quadro!".to_string(),
            balloon_type: BalloonType::Speech,
        },
    ];

    let layout = calculate_stepped_docking(&turns, panel_w, panel_h, None);
    assert_eq!(layout.balloons.len(), 3);

    let b1 = &layout.balloons[0];
    let b2 = &layout.balloons[1];
    let b3 = &layout.balloons[2];

    // B1 no topo esquerda (Maresia 1)
    assert!(b1.y <= 16.0);
    // B2 no topo direita com leve degrau (Brisa)
    assert!(b2.y <= 24.0);
    // B3 na coluna esquerda abaixo de B1 (Maresia 2)
    assert!(
        b3.y >= b1.y + b1.h - 6.0,
        "Terceiro balão (Maresia 2) deve ficar abaixo do primeiro (Maresia 1)"
    );
}

#[test]
fn test_group_establishing_speaker_alignment() {
    // Em cena com 5 personagens (establishing), o balão deve ficar na coluna do falante
    let panel_w = 380.0;
    let panel_h = 300.0;

    let turns = vec![DialogueTurn {
        speaker: "Maresia".to_string(),
        speaker_x: 75.0, // maresia na extrema esquerda
        mouth_y: 150.0,
        text: "Partiu treino da AAAMED aqui no HU!".to_string(),
        balloon_type: BalloonType::Speech,
    }];

    let layout = calculate_stepped_docking(&turns, panel_w, panel_h, None);
    let b1 = &layout.balloons[0];

    // O balão não pode ficar no canto direito oposto
    assert!(
        b1.x <= 100.0,
        "Balão do Maresia no plano de grupo deve estar alinhado sobre ele na esquerda"
    );
    // Distância horizontal do centro do balão ao ator deve ser pequena
    let b1_center = b1.x + b1.w * 0.5;
    assert!(
        (b1_center - 75.0).abs() < 120.0,
        "Distância entre centro do balão e o falante deve ser reduzida para clareza"
    );
}

#[test]
fn test_scene_continuity_lock_preserves_slots() {
    let mut tracker = SceneContinuityTracker::new();

    // Quadro 1: Cenário HU, Maresia e Brisa
    let panel1_cast = vec!["Maresia".to_string(), "Brisa".to_string()];
    let slots1 = tracker.assign_slots("hu_fachada", &panel1_cast);

    assert_eq!(slots1.get("Maresia"), Some(&"left".to_string()));
    assert_eq!(slots1.get("Brisa"), Some(&"right".to_string()));

    // Quadro 2: Mesmo cenário, mesmos personagens (continuidade travada)
    let slots2 = tracker.assign_slots("hu_fachada", &panel1_cast);
    assert_eq!(
        slots1, slots2,
        "Continuidade espacial de slots deve ser preservada entre quadros consecutivos"
    );

    // Quadro 3: Mudança de cenário ou novo elenco destrava e reconfigura
    let panel3_cast = vec!["Neblina".to_string(), "Billi".to_string()];
    let slots3 = tracker.assign_slots("centro_cirurgico", &panel3_cast);
    assert_eq!(slots3.get("Neblina"), Some(&"left".to_string()));
}

#[test]
fn test_establishing_balloon_tail_facial_safety_margin() {
    let panel_w = 380.0;
    let panel_h = 300.0;
    let head_top_y = 103.0; // Topo da cabeça do Maresia no plano Establishing

    let turns = vec![DialogueTurn {
        speaker: "Maresia".to_string(),
        speaker_x: 80.0,
        mouth_y: 92.0, // Âncora de aproximação segura antes do topo da cabeça
        text: "Partiu treino da AAAMED aqui no HU, ou a galera já tá com medo?".to_string(),
        balloon_type: BalloonType::Speech,
    }];

    // Sem caption bloqueando a esquerda
    let layout = calculate_stepped_docking(&turns, panel_w, panel_h, None);
    assert_eq!(layout.balloons.len(), 1);

    let b = &layout.balloons[0];

    // 1. O balão deve quebrar em linhas compactas (h <= 75.0, 3 linhas compactas Comic Relief)
    assert!(
        b.h <= 75.0,
        "Balão deve ter no máximo 3 linhas compactas (h <= 75.0, foi {:.1})",
        b.h
    );

    // 2. A base do balão deve ficar bem acima da cabeça do Maresia
    assert!(
        b.y + b.h < head_top_y - 15.0,
        "Base do balão ({:.1}) deve deixar folga limpa para a cabeça ({head_top_y})",
        b.y + b.h
    );

    // 3. Margem estrita de segurança do rabicho:
    // A ponta nunca deve penetrar a cabeça ou o rosto, parando antes da silhueta.
    assert!(
        b.tail.tip_y < head_top_y,
        "Ponta do rabicho ({:.1}) deve parar antes do topo da cabeça ({:.1})",
        b.tail.tip_y,
        head_top_y
    );
    assert!(
        b.tail.tip_y >= b.y + b.h + 14.0,
        "Rabicho deve ser descendente e ter comprimento mínimo visível"
    );
}
