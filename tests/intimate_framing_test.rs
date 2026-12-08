use ayvu::intimate_framing::{apply_ship_heuristic, compose_frame_placements, FramingPlan};
use ayvu::model::Emotion;

#[test]
fn test_extended_emotions_envergonhado_and_apaixonado() {
    assert_eq!(
        Emotion::from_str_loose("envergonhado"),
        Emotion::Embarrassed
    );
    assert_eq!(Emotion::from_str_loose("embarrassed"), Emotion::Embarrassed);
    assert_eq!(Emotion::Embarrassed.as_str(), "embarrassed");

    assert_eq!(Emotion::from_str_loose("apaixonado"), Emotion::InLove);
    assert_eq!(Emotion::from_str_loose("in_love"), Emotion::InLove);
    assert_eq!(Emotion::InLove.as_str(), "in_love");
}

#[test]
fn test_four_intimate_framing_templates_geometry() {
    let olho = compose_frame_placements(
        FramingPlan::OlhoNoOlho,
        "hyunjin",
        Some("felix"),
        1920.0,
        1080.0,
    );
    assert_eq!(olho.placements.len(), 2);
    assert!(
        (olho.placements[0].anchor_olhos_y - olho.placements[1].anchor_olhos_y).abs() < 1.0,
        "olho_no_olho must align eyes horizontally"
    );
    assert!(!olho.suppress_center_balloons);

    let abraco = compose_frame_placements(
        FramingPlan::Abraco,
        "hyunjin",
        Some("felix"),
        1920.0,
        1080.0,
    );
    assert_eq!(abraco.placements.len(), 2);
    let dist_x = (abraco.placements[1].anchor_olhos_x - abraco.placements[0].anchor_olhos_x).abs();
    assert!(
        dist_x < 450.0,
        "abraco must bring characters close together"
    );

    let beijo =
        compose_frame_placements(FramingPlan::Beijo, "hyunjin", Some("felix"), 1920.0, 1080.0);
    assert!(beijo.vignette, "beijo must enable soft vignette");
    assert!(
        beijo.suppress_center_balloons,
        "beijo must suppress center balloons"
    );

    let colo =
        compose_frame_placements(FramingPlan::Colo, "hyunjin", Some("felix"), 1920.0, 1080.0);
    assert!(
        colo.placements[1].anchor_olhos_y < colo.placements[0].anchor_olhos_y,
        "colo must stack second character higher than base character"
    );
}

#[test]
fn test_ship_heuristic_triggers_on_sequential_pair() {
    let ships = vec!["Chan_Minho".to_string(), "Hyunjin_Felix".to_string()];

    let hit = apply_ship_heuristic(&ships, true, Some("intimista"), Some("felix"), "hyunjin");
    let suggestion = hit.expect("sequential ship speakers must trigger suggestion");
    assert_eq!(suggestion.plano, FramingPlan::FalantesApenas);
    assert_eq!(suggestion.clima.as_deref(), Some("intimista"));

    let miss = apply_ship_heuristic(&ships, true, Some("intimista"), Some("chan"), "felix");
    assert!(miss.is_none(), "non-ship pair must not trigger suggestion");
}
