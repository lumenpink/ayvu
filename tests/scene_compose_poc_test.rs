use ayvu::server::run_server_on_random_port;
use serde_json::Value;

#[test]
fn test_skz_poc_compose_returns_full_scene_svg_with_climate_and_vignette() {
    let handle = run_server_on_random_port().expect("server should start");
    let url = format!("http://127.0.0.1:{}/compose", handle.port());

    let payload = serde_json::json!({
        "universe_dir": "universos/skz",
        "cenario": "camarim",
        "primary_char": "hyunjin",
        "secondary_char": "felix",
        "expressao": "apaixonado",
        "plano": "beijo",
        "clima": "intimista",
        "viewport": [1920, 1080]
    });

    let resp = ureq::post(&url)
        .set("Content-Type", "application/json")
        .send_string(&payload.to_string())
        .expect("POST /compose should succeed with universos/skz");

    assert_eq!(resp.status(), 200);
    let body: Value = serde_json::from_str(&resp.into_string().unwrap()).unwrap();
    let scene_svg = body["scene_svg"]
        .as_str()
        .expect("POST /compose must return scene_svg");

    assert!(
        scene_svg.contains("viewBox=\"0 0 1920 1080\""),
        "scene_svg must use 1920x1080 viewBox"
    );
    assert!(
        scene_svg.contains("id=\"cenario-camarim\""),
        "scene_svg must include scenario backdrop"
    );
    assert!(
        scene_svg.contains("id=\"personagem-hyunjin\"")
            && scene_svg.contains("id=\"personagem-felix\""),
        "scene_svg must include both positioned characters"
    );
    assert!(
        scene_svg.contains("id=\"clima-overlay\""),
        "scene_svg must include climate tint overlay"
    );
    assert!(
        scene_svg.contains("id=\"beijo-vignette\""),
        "scene_svg must include vignette when plano is beijo"
    );

    handle.stop();
}
