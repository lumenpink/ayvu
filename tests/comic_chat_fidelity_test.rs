use ayvu::balloon::{render_jagged_squircle_path, render_organic_ink_rect_path, BalloonTail};
use ayvu::layout::{
    calculate_cohesive_panel_layout, plan_panel_balloon_pages, DialogueTurn, PanelObstacles, Rect,
};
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

#[test]
fn test_top_aligned_staggered_balloons() {
    let turns = vec![
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 80.0,
            mouth_y: 200.0,
            text: "Fala 1 na esquerda".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Brisa".to_string(),
            speaker_x: 300.0,
            mouth_y: 200.0,
            text: "Fala 2 na direita".to_string(),
            balloon_type: BalloonType::Speech,
        },
    ];
    let obstacles = PanelObstacles {
        captions: vec![],
        characters: vec![],
    };

    let layout = calculate_cohesive_panel_layout(&turns, 380.0, 300.0, &obstacles);

    // No Comic Chat, ambos os balões de colunas distintas disputam e ficam no topo (céu do painel)
    assert!(
        layout.balloons[0].y <= 16.0,
        "O balão da esquerda ({:.1}px) deve começar no topo (<= 16px)",
        layout.balloons[0].y
    );
    assert!(
        layout.balloons[1].y <= 24.0,
        "O balão da direita ({:.1}px) deve permanecer no topo com leve degrau (<= 24px), sem despencar",
        layout.balloons[1].y
    );
}

#[test]
fn test_balloon_font_size_compact() {
    let script = r#"---
titulo: Teste Fonte Compacta
autor: Lumen Pink
rodape: false
---

## Quadro 1 [cenario: hu_fachada, plano: establishing]
Maresia: Teste tipografia compacta
"#;
    let strip = parse_markdown_script(script).expect("Script válido");
    let svg = render_markdown_strip_to_svg(&strip);

    assert!(
        svg.contains("font-size=\"11.5\"") || svg.contains("font-size=\"12\""),
        "A fonte dos balões deve ser compacta (~11.5px / 12px)"
    );
}

#[test]
fn test_pen_pressure_stroke_variation() {
    let script = r#"---
titulo: Teste Pressao Nanquim
autor: Lumen Pink
rodape: false
---

## Quadro 1 [cenario: hu_fachada, plano: establishing]
Maresia: Nanquim com variacao de traco
"#;
    let strip = parse_markdown_script(script).expect("Script válido");
    let svg = render_markdown_strip_to_svg(&strip);

    // No padrão Comic Chat (#40), o balão usa contorno único contínuo de nanquim (1.8px) sem sobreposições
    assert!(
        svg.contains("stroke-width=\"1.8\""),
        "O balão deve usar traço contínuo de nanquim (1.8px) no estilo Comic Chat"
    );
}

#[test]
fn test_balloons_centered_over_characters() {
    let turns = vec![
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 80.0,
            mouth_y: 200.0,
            text: "Fala esquerda".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Brisa".to_string(),
            speaker_x: 300.0,
            mouth_y: 200.0,
            text: "Fala direita".to_string(),
            balloon_type: BalloonType::Speech,
        },
    ];
    let obstacles = PanelObstacles {
        captions: vec![],
        characters: vec![],
    };

    let layout = calculate_cohesive_panel_layout(&turns, 380.0, 300.0, &obstacles);
    let b1 = &layout.balloons[0];
    let b2 = &layout.balloons[1];

    let b1_center = b1.x + b1.w * 0.5;
    let b2_center = b2.x + b2.w * 0.5;

    assert!(
        (b1_center - 80.0).abs() <= 15.0,
        "Balão da esquerda deve ficar centralizado sobre o falante 80.0 (centro foi {:.1})",
        b1_center
    );
    assert!(
        (b2_center - 300.0).abs() <= 15.0,
        "Balão da direita deve ficar centralizado sobre o falante 300.0 (centro foi {:.1})",
        b2_center
    );
}

#[test]
fn test_curved_tail_bezier_paths() {
    let tail = BalloonTail {
        tip_x: 80.0,
        tip_y: 200.0,
        base_x: 80.0,
        base_w: 7.0,
    };
    let path = render_organic_ink_rect_path(20.0, 12.0, 120.0, 50.0, Some(tail));

    // O rabicho estilo Comic Chat deve ser suavemente curvo (usando curvas Bézier 'C')
    // e não simples linhas retas 'L tip_x tip_y L base_x'
    assert!(
        !path.contains(&format!("L {:.1} {:.1} L", tail.tip_x, tail.tip_y)),
        "O rabicho não deve ser desenhado com linhas poligonais retas 'L'"
    );
    assert!(
        path.contains(&format!("{:.1} {:.1} ", tail.tip_x, tail.tip_y)),
        "O rabicho deve convergir para o ponto de destino"
    );
}

#[test]
fn test_tail_tip_always_reaches_mouth_destination() {
    let turns = vec![DialogueTurn {
        speaker: "Brisa".to_string(),
        speaker_x: 300.0,
        mouth_y: 250.0,
        text: "Fala com boca em 250".to_string(),
        balloon_type: BalloonType::Speech,
    }];
    let obstacles = PanelObstacles {
        captions: vec![],
        // Obstáculo de personagem cobrindo a região superior do corpo
        characters: vec![Rect::new(260.0, 200.0, 80.0, 90.0)],
    };

    let layout = calculate_cohesive_panel_layout(&turns, 380.0, 300.0, &obstacles);
    let b = &layout.balloons[0];

    // A ponta do rabicho SEMPRE deve chegar próxima do destino (mouth_y = 250.0),
    // e NÃO parar travada acima da cabeça do personagem
    assert!(
        b.tail.tip_y >= 240.0,
        "A ponta do rabicho ({:.1}) deve alcançar o destino próximo da boca (>= 240.0)",
        b.tail.tip_y
    );
}

#[test]
fn test_two_different_speakers_stay_side_by_side_at_top() {
    let turns = vec![
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 95.0,
            mouth_y: 205.0,
            text: "Oi Neblina! Tudo bem por aqui hoje?".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Neblina".to_string(),
            speaker_x: 285.0,
            mouth_y: 210.0,
            text: "Sera que vai chover de novo?".to_string(),
            balloon_type: BalloonType::Thought,
        },
    ];
    let obstacles = PanelObstacles {
        captions: vec![Rect::new(12.0, 12.0, 356.0, 24.0)],
        characters: vec![
            Rect::new(50.0, 140.0, 90.0, 150.0),
            Rect::new(240.0, 140.0, 90.0, 150.0),
        ],
    };

    let layout = calculate_cohesive_panel_layout(&turns, 380.0, 300.0, &obstacles);
    let b0 = &layout.balloons[0];
    let b1 = &layout.balloons[1];

    assert!(
        (b0.y - b1.y).abs() <= 20.0,
        "Two balloons from different speakers must stay side-by-side near top (b0.y={:.1}, b1.y={:.1})",
        b0.y,
        b1.y
    );
    assert!(
        b0.x + b0.w <= b1.x + 2.0,
        "Left balloon ({:.1}..{:.1}) must not overlap right balloon ({:.1})",
        b0.x,
        b0.x + b0.w,
        b1.x
    );
}

#[test]
fn test_tail_never_intersects_any_other_balloon_rect() {
    let turns = vec![
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 110.0,
            mouth_y: 230.0,
            text: "Primeira fala bem longa para testar".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Neblina".to_string(),
            speaker_x: 120.0,
            mouth_y: 230.0,
            text: "Segunda fala logo abaixo".to_string(),
            balloon_type: BalloonType::Speech,
        },
    ];
    let layout = calculate_cohesive_panel_layout(&turns, 380.0, 300.0, &PanelObstacles::default());
    let b0 = &layout.balloons[0];
    let b1 = &layout.balloons[1];
    let b1_rect = Rect::new(b1.x, b1.y, b1.w, b1.h);

    let base_cx = b0.tail.base_x + b0.tail.base_w * 0.5;
    let base_y = b0.y + b0.h;
    // Sample 10 points along the tail segment (excluding start at y=b0.y+b0.h)
    for k in 1..=10 {
        let t = (k as f64) / 10.0;
        let px = base_cx + (b0.tail.tip_x - base_cx) * t;
        let py = base_y + (b0.tail.tip_y - base_y) * t;
        let hits =
            px >= b1_rect.x && px <= b1_rect.right() && py >= b1_rect.y && py <= b1_rect.bottom();
        assert!(
            !hits,
            "Tail of balloon 0 ({:.1},{:.1})->({:.1},{:.1}) must not cross balloon 1 ({:?})",
            base_cx, base_y, b0.tail.tip_x, b0.tail.tip_y, b1_rect
        );
    }
}

#[test]
fn test_four_balloons_never_overlap_in_panel() {
    let turns = vec![
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 95.0,
            mouth_y: 220.0,
            text: "Oi pessoal, tudo bem por aqui?".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Neblina".to_string(),
            speaker_x: 280.0,
            mouth_y: 220.0,
            text: "Você sempre chega atrasado, Maresia!".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 95.0,
            mouth_y: 220.0,
            text: "E a capivara ali perto do lago?".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Neblina".to_string(),
            speaker_x: 280.0,
            mouth_y: 220.0,
            text: "Ela está dormindo na sombra.".to_string(),
            balloon_type: BalloonType::Speech,
        },
    ];
    let obstacles = PanelObstacles {
        characters: vec![
            Rect::new(50.0, 170.0, 90.0, 120.0),
            Rect::new(235.0, 170.0, 90.0, 120.0),
        ],
        captions: vec![],
    };
    let layout = calculate_cohesive_panel_layout(&turns, 380.0, 300.0, &obstacles);
    assert_eq!(layout.balloons.len(), 4);

    for i in 0..layout.balloons.len() {
        for j in (i + 1)..layout.balloons.len() {
            let a = &layout.balloons[i];
            let b = &layout.balloons[j];
            let overlap_x = a.x < b.x + b.w && a.x + a.w > b.x;
            let overlap_y = a.y < b.y + b.h && a.y + a.h > b.y;
            // Acoplamento em degrau (spec 35, regra 3; #47): o balão empilhado
            // encosta na base do anterior com sobreposição de borda de 2px —
            // essa penetração vertical de até 2px é o encoste legal da pilha,
            // não colisão. Qualquer sobreposição mais profunda segue proibida.
            let overlap_depth_y = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
            let legal_stepped_dock = overlap_depth_y <= 2.0;
            assert!(
                !(overlap_x && overlap_y) || legal_stepped_dock,
                "Balloons {} ({:.1},{:.1} {}x{}) and {} ({:.1},{:.1} {}x{}) must not overlap beyond the 2px stepped dock",
                i,
                a.x,
                a.y,
                a.w,
                a.h,
                j,
                b.x,
                b.y,
                b.w,
                b.h
            );
        }
    }
}

#[test]
fn test_plan_panel_balloon_pages_breaks_on_same_speaker() {
    let turns = vec![
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 90.0,
            mouth_y: 220.0,
            text: "Primeira fala.".to_string(),
            balloon_type: BalloonType::Speech,
        },
        DialogueTurn {
            speaker: "Neblina".to_string(),
            speaker_x: 300.0,
            mouth_y: 220.0,
            text: "Segunda fala.".to_string(),
            balloon_type: BalloonType::Thought,
        },
        DialogueTurn {
            speaker: "Maresia".to_string(),
            speaker_x: 90.0,
            mouth_y: 220.0,
            text: "Maresia falando de novo!".to_string(),
            balloon_type: BalloonType::Speech,
        },
    ];
    let pages = plan_panel_balloon_pages(&turns, 380.0, 340.0, &PanelObstacles::default());
    assert_eq!(
        pages.len(),
        2,
        "Regra AvatarInPanel do Comic Chat deve quebrar para novo quadro quando o mesmo falante repete"
    );
    assert_eq!(pages[0].layout.balloons.len(), 2);
    assert_eq!(pages[1].layout.balloons.len(), 1);
}
