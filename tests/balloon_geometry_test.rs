use ayvu::balloon::{
    render_balloon_svg, render_cloud_balloon_path, render_jagged_squircle_path,
    render_rectangular_balloon_svg_with_tail, render_squircle_path, BalloonTail, Point,
};
use ayvu::model::BalloonType;

#[test]
fn test_squircle_path_generation_and_tail_invariant() {
    let x = 50.0;
    let y = 40.0;
    let w = 200.0;
    let h = 80.0;

    // Caso 1: Sem rabicho
    let path_no_tail = render_squircle_path(x, y, w, h, 4.0, 8.0, None);
    assert!(path_no_tail.starts_with("M "));
    assert!(path_no_tail.ends_with("Z"));
    assert!(path_no_tail.contains("C "));

    // Caso 2: Com rabicho apontando para baixo (Mouth anchor em (110, 160))
    let tail = BalloonTail {
        tip_x: 110.0,
        tip_y: 160.0,
        base_x: 80.0,
        base_w: 24.0,
    };
    let path_with_tail = render_squircle_path(x, y, w, h, 4.0, 8.0, Some(tail));
    assert!(path_with_tail.starts_with("M "));
    assert!(path_with_tail.ends_with("Z"));

    // O rabicho deve conter a coordenada de ponta (110 160)
    assert!(
        path_with_tail.contains("110") && path_with_tail.contains("160"),
        "Path deve interpolar a ponta do rabicho"
    );

    // Caso 3: Invariante de proteção contra ponta para cima
    // Se passarmos tip_y menor que y+h, o motor deve forçar a ponta para fora (tip_y >= y+h+15)
    let bad_tail = BalloonTail {
        tip_x: 110.0,
        tip_y: 50.0, // menor que y+h (120)
        base_x: 80.0,
        base_w: 24.0,
    };
    let safe_path = render_squircle_path(x, y, w, h, 4.0, 8.0, Some(bad_tail));
    // Não pode conter a coordenada errada 50.0 como ponta do rabicho
    assert!(!safe_path.contains(" 50 "));
    assert!(safe_path.contains("138") || safe_path.contains("135"));
}

#[test]
fn test_jagged_squircle_path_for_shouts() {
    let x = 30.0;
    let y = 20.0;
    let w = 220.0;
    let h = 90.0;
    let tail = BalloonTail {
        tip_x: 140.0,
        tip_y: 150.0,
        base_x: 120.0,
        base_w: 26.0,
    };

    let path = render_jagged_squircle_path(x, y, w, h, Some(tail));
    assert!(path.starts_with("M "));
    assert!(path.ends_with("Z"));
    assert!(path.contains("L "));
    assert!(
        path.contains("140") && path.contains("150"),
        "Jagged deve conter a ponta do rabicho"
    );
}

#[test]
fn test_cloud_balloon_path_for_thoughts() {
    let x = 40.0;
    let y = 30.0;
    let w = 180.0;
    let h = 70.0;

    let path = render_cloud_balloon_path(x, y, w, h);
    assert!(path.starts_with("M "));
    assert!(path.ends_with("Z"));
    assert!(
        path.contains("Q "),
        "Cloud deve ser composta por arcos quadráticos suaves"
    );
}

#[test]
fn test_render_balloon_svg_uses_comic_relief_and_continuous_path() {
    let origin = Point { x: 50.0, y: 30.0 };
    let target = Point { x: 90.0, y: 130.0 };

    let svg_speech = render_balloon_svg(
        "Fala de teste no Ayvu!",
        BalloonType::Speech,
        origin,
        target,
        250.0,
    );
    assert!(
        svg_speech.contains("font-family=\"'Comic Relief'") || svg_speech.contains("Comic Relief"),
        "Balão deve renderizar texto em Comic Relief"
    );
    assert!(svg_speech.contains("<path d=\"M "));

    let svg_shout = render_balloon_svg(
        "GRITO DE ALERTA!",
        BalloonType::Shout,
        origin,
        target,
        250.0,
    );
    assert!(svg_shout.contains("stroke-width=\"3.5\""));

    let svg_thought = render_balloon_svg(
        "Pensamento reflexivo...",
        BalloonType::Thought,
        origin,
        target,
        250.0,
    );
    assert!(svg_thought.contains("<circle"));
}

#[test]
fn test_rectangular_speech_balloon_uses_single_continuous_path_without_overlays() {
    let origin = Point { x: 50.0, y: 30.0 };
    let target = Point { x: 110.0, y: 160.0 };
    let tail = Some(BalloonTail {
        tip_x: target.x,
        tip_y: target.y,
        base_x: 90.0,
        base_w: 8.0,
    });

    let svg = render_rectangular_balloon_svg_with_tail(
        "Balão retangular estilo Comic Chat!",
        BalloonType::Speech,
        origin,
        tail,
        target,
        175.0,
    );

    let path_count = svg.matches("<path ").count();
    assert_eq!(
        path_count, 1,
        "Speech balloon must use a single continuous <path> without straight-line or tail overlays (found {})",
        path_count
    );
}

#[test]
fn test_shout_balloon_has_asymmetric_jagged_spikes() {
    let path = render_jagged_squircle_path(100.0, 100.0, 180.0, 70.0, None);
    // Top edge y=100.0: asymmetric spikes should not all hit the exact same y=94.0 (amp=6.0)
    assert!(
        !path.contains("94.0 L") || path.matches("94.0").count() < 4,
        "Shout spikes should have varied asymmetric amplitudes: {}",
        path
    );
}
