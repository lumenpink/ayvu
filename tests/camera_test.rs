use ayvu::camera::{BackdropManifest, CameraPlan, ViewBox};

#[test]
fn test_parse_camera_plan_from_string() {
    assert_eq!(
        CameraPlan::from_identifier("establishing"),
        Some(CameraPlan::Establishing)
    );
    assert_eq!(
        CameraPlan::from_identifier("two_shot"),
        Some(CameraPlan::TwoShot)
    );
    assert_eq!(
        CameraPlan::from_identifier("solo_medium"),
        Some(CameraPlan::SoloMedium)
    );
    assert_eq!(
        CameraPlan::from_identifier("closeup"),
        Some(CameraPlan::Closeup)
    );
    assert_eq!(CameraPlan::from_identifier("desconhecido"), None);
}

#[test]
fn test_load_and_deserialize_hu_fachada_manifest() {
    let manifest_json = include_str!("../assets/backdrops/hu_fachada.json");
    let manifest: BackdropManifest =
        serde_json::from_str(manifest_json).expect("hu_fachada.json deve ser desserializado");

    assert_eq!(manifest.id, "hu_fachada");
    assert_eq!(manifest.dimensions.width, 800);
    assert_eq!(manifest.dimensions.height, 447);
    assert!((manifest.ground_y - 424.0).abs() < 1.0);

    // 4 Câmeras canônicas obrigatórias
    let vb_est = manifest.get_camera_viewbox(CameraPlan::Establishing);
    assert_eq!(
        vb_est,
        ViewBox {
            x: 0.0,
            y: 0.0,
            width: 800.0,
            height: 447.0
        }
    );

    let vb_two = manifest.get_camera_viewbox(CameraPlan::TwoShot);
    assert!(vb_two.width < 800.0 && vb_two.width > 500.0);

    let vb_solo = manifest.get_camera_viewbox(CameraPlan::SoloMedium);
    assert!(vb_solo.width < vb_two.width);

    let vb_close = manifest.get_camera_viewbox(CameraPlan::Closeup);
    assert!(vb_close.width < vb_solo.width);
    assert!(
        vb_close.y < 50.0,
        "Close-up deve apontar para o topo limpo (céu)"
    );

    // Slots horizontais
    let left = manifest.slots.left;
    let center = manifest.slots.center;
    let right = manifest.slots.right;

    assert!(
        left.x < center.x && center.x < right.x,
        "Slots devem estar ordenados da esquerda para a direita"
    );
}

#[test]
fn test_viewbox_crop_svg_transform() {
    let raw_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 447" width="800" height="447"><rect width="800" height="447" fill="#fff"/></svg>"##;

    let manifest_json = include_str!("../assets/backdrops/hu_fachada.json");
    let manifest: BackdropManifest = serde_json::from_str(manifest_json).unwrap();

    let cropped_svg = manifest.render_cropped_backdrop(raw_svg, CameraPlan::TwoShot, 370.0, 340.0);
    assert!(
        cropped_svg.contains("viewBox=\"0 0 370 340\"")
            || cropped_svg.contains("viewBox=\"0 0 370.0 340.0\""),
        "SVG recortado deve ter viewBox nas dimensões alvo"
    );
}
