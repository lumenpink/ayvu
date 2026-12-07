use ayvu::server::run_server_on_random_port;
use serde_json::Value;
use std::fs;
use tempfile::TempDir;

fn create_test_universe() -> (TempDir, std::path::PathBuf) {
    let dir = TempDir::new().expect("temp dir");
    let root = dir.path().join("universos").join("skz");
    fs::create_dir_all(root.join("estilo")).unwrap();
    fs::create_dir_all(root.join("sprites/comum/expressoes")).unwrap();
    fs::create_dir_all(root.join("sprites/hyunjin")).unwrap();
    fs::create_dir_all(root.join("sprites/felix")).unwrap();

    let manifest = r##"
[universo]
id = "skz"
nome = "Universo SKZ"
versao = "0.1.0"

[estilo]
tema_padrao = "suave_limpo"
folha_css = "estilo/skz_suave.css"
raster_res = [1000, 1400]
pivo_olhos = [500, 460]
pivo_boca = [500, 565]

[climas.intimista]
iluminacao_css = "estilo/clima_intimista.css"
fator_ambiente = 0.85
tint_rgba = [235, 165, 130, 55]

[regras_cena]
planos_permitidos = ["cena_toda", "falantes_apenas", "solo", "olho_no_olho", "abraco", "beijo", "colo"]
expressoes_permitidas = ["neutro", "envergonhado", "apaixonado"]
ships = ["Hyunjin_Felix"]
priorizar_dupla_em_ship = true
clima_ship_sequencial = "intimista"

[camadas_comuns]
cabeca_base_svg = "sprites/comum/cabeca_base.svg"
corpo_padrao_svg = "sprites/comum/corpo_padrao.svg"
roupa_padrao_svg = "sprites/comum/roupa_padrao.svg"
expressoes_dir = "sprites/comum/expressoes"

[personagens.hyunjin]
nome_exibicao = "Hyunjin"
cor_destaque = "#c98a78"
cabelo_svg = "sprites/hyunjin/cabelo.svg"
expressoes_disponiveis = ["neutro", "envergonhado"]

[personagens.felix]
nome_exibicao = "Felix"
cor_destaque = "#8db4c9"
cabelo_svg = "sprites/felix/cabelo.svg"
expressoes_disponiveis = ["neutro", "envergonhado"]
"##;
    fs::write(root.join("manifesto.toml"), manifest).unwrap();
    fs::write(
        root.join("estilo/skz_suave.css"),
        ".pele { fill: #f5d5c6; } .rubor { fill: #e88a8a; opacity: 0.6; }",
    )
    .unwrap();
    fs::write(
        root.join("estilo/clima_intimista.css"),
        ".pele { fill: #f0c4b4; }",
    )
    .unwrap();

    fs::write(
        root.join("sprites/comum/cabeca_base.svg"),
        r#"<svg viewBox="0 0 1000 1400"><g id="camada-cabeca-base"><circle class="pele" cx="500" cy="460" r="100"/></g></svg>"#,
    )
    .unwrap();
    fs::write(
        root.join("sprites/comum/corpo_padrao.svg"),
        r#"<svg viewBox="0 0 1000 1400"><g id="camada-corpo-base"><rect class="pele" width="10" height="10"/></g></svg>"#,
    )
    .unwrap();
    fs::write(
        root.join("sprites/comum/roupa_padrao.svg"),
        r#"<svg viewBox="0 0 1000 1400"><g id="camada-roupa"><rect width="10" height="10"/></g></svg>"#,
    )
    .unwrap();
    fs::write(
        root.join("sprites/comum/expressoes/neutro.svg"),
        r#"<svg viewBox="0 0 1000 1400"><g id="camada-expressao"></g></svg>"#,
    )
    .unwrap();
    fs::write(
        root.join("sprites/comum/expressoes/envergonhado.svg"),
        r#"<svg viewBox="0 0 1000 1400"><g id="camada-expressao"><ellipse class="rubor" cx="450" cy="500" rx="20" ry="10"/></g></svg>"#,
    )
    .unwrap();
    fs::write(
        root.join("sprites/hyunjin/cabelo.svg"),
        r#"<svg viewBox="0 0 1000 1400"><g id="camada-cabelo-tras"></g><g id="camada-cabelo-frente"></g></svg>"#,
    )
    .unwrap();
    fs::write(
        root.join("sprites/felix/cabelo.svg"),
        r#"<svg viewBox="0 0 1000 1400"><g id="camada-cabelo-tras"></g><g id="camada-cabelo-frente"></g></svg>"#,
    )
    .unwrap();

    (dir, root)
}

#[test]
fn test_post_compose_returns_flattened_svgs_and_anchor_coordinates() {
    let (_dir, root) = create_test_universe();
    let handle = run_server_on_random_port().expect("server should start");
    let url = format!("http://127.0.0.1:{}/compose", handle.port());

    let payload = serde_json::json!({
        "universe_dir": root.to_string_lossy(),
        "primary_char": "hyunjin",
        "secondary_char": "felix",
        "expressao": "envergonhado",
        "plano": "olho_no_olho",
        "clima": "intimista",
        "viewport": [1920, 1080]
    });

    let resp = ureq::post(&url)
        .set("Content-Type", "application/json")
        .send_string(&payload.to_string())
        .expect("POST /compose should succeed");

    assert_eq!(resp.status(), 200);
    let body: Value = serde_json::from_str(&resp.into_string().unwrap()).unwrap();
    assert_eq!(body["universe"], "skz");
    assert_eq!(body["plano"], "olho_no_olho");
    assert_eq!(body["placements"].as_array().unwrap().len(), 2);

    let hyunjin_svg = body["svgs"]["hyunjin"].as_str().unwrap();
    assert!(hyunjin_svg.contains("fill=\"#f0c4b4\""));
    assert!(hyunjin_svg.contains("opacity=\"0.6\""));

    handle.stop();
}
