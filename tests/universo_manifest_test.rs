use ayvu::universe::{UniverseError, UniversePackage};
use std::fs;
use tempfile::TempDir;

const SAMPLE_SKZ_MANIFEST: &str = r##"
[universo]
id = "skz"
nome = "Universo SKZ"
versao = "0.1.0"
descricao = "Universo fechado para chamadas POV, fanfics e tirinhas do elenco SKZ."

[estilo]
tema_padrao = "suave_limpo"
folha_css = "estilo/skz_suave.css"
raster_res = [1000, 1400]
pivo_olhos = [500, 460]
pivo_boca = [500, 565]

[climas.noturno]
iluminacao_css = "estilo/clima_noturno.css"
fator_ambiente = 0.72
tint_rgba = [120, 140, 210, 45]

[climas.intimista]
iluminacao_css = "estilo/clima_intimista.css"
fator_ambiente = 0.85
tint_rgba = [235, 165, 130, 55]

[regras_cena]
planos_permitidos = ["cena_toda", "falantes_apenas", "solo", "olho_no_olho", "abraco", "beijo", "colo"]
expressoes_permitidas = ["neutro", "feliz", "triste", "bravo", "surpreso", "assustado", "entediado", "ironico", "envergonhado", "apaixonado"]
ships = ["Chan_Minho", "Hyunjin_Felix"]
priorizar_dupla_em_ship = true
clima_ship_sequencial = "intimista"

[camadas_comuns]
cabeca_base_svg = "sprites/comum/cabeca_base.svg"
corpo_padrao_svg = "sprites/comum/corpo_padrao.svg"
roupa_padrao_svg = "sprites/comum/roupa_padrao.svg"
expressoes_dir = "sprites/comum/expressoes"

[personagens.felix]
nome_exibicao = "Felix"
cor_destaque = "#8db4c9"
cabelo_svg = "sprites/felix/cabelo.svg"
expressoes_disponiveis = ["neutro", "envergonhado", "apaixonado"]
voz_perfil = "vozes/felix.toml"

[cenarios.camarim]
nome_exibicao = "Camarim"
fundo_svg = "fundos/camarim.svg"
climas_permitidos = ["noturno", "intimista"]
clima_padrao = "intimista"
"##;

fn setup_universe_dir(id: &str, manifest: &str) -> (TempDir, std::path::PathBuf) {
    let dir = TempDir::new().expect("temp dir");
    let uni_dir = dir.path().join("universos").join(id);
    fs::create_dir_all(&uni_dir).expect("create universe dir");
    fs::write(uni_dir.join("manifesto.toml"), manifest).expect("write manifesto.toml");
    (dir, uni_dir)
}

#[test]
fn test_load_universe_manifest_and_metadata() {
    let (_dir, uni_dir) = setup_universe_dir("skz", SAMPLE_SKZ_MANIFEST);
    let pkg = UniversePackage::load_from_dir(&uni_dir).expect("should load skz manifest");

    assert_eq!(pkg.manifest.universo.id, "skz");
    assert_eq!(pkg.manifest.estilo.pivo_olhos, [500, 460]);
    assert_eq!(pkg.manifest.estilo.raster_res, [1000, 1400]);
    assert!(pkg.manifest.personagens.contains_key("felix"));
    assert!(pkg.manifest.cenarios.contains_key("camarim"));
}

#[test]
fn test_strict_universe_isolation_blocks_legacy_and_path_traversal() {
    let (_dir, uni_dir) = setup_universe_dir("skz", SAMPLE_SKZ_MANIFEST);
    let pkg = UniversePackage::load_from_dir(&uni_dir).expect("should load skz manifest");

    // Legacy UFSC character must not leak into closed universe
    let err = pkg.get_character("billi").unwrap_err();
    assert!(matches!(err, UniverseError::CharacterNotFound { .. }));

    // Path traversal outside universe root must be rejected
    let traversal = pkg.resolve_asset_path("../ufsc/sprites/billi.svg");
    assert!(matches!(traversal, Err(UniverseError::PathEscape { .. })));
}

#[test]
fn test_deterministic_fallbacks_with_warnings() {
    let (_dir, uni_dir) = setup_universe_dir("skz", SAMPLE_SKZ_MANIFEST);
    let pkg = UniversePackage::load_from_dir(&uni_dir).expect("should load skz manifest");

    let (expr, warn_expr) = pkg.resolve_expression("felix", "raiva_extrema").unwrap();
    assert_eq!(expr, "neutro");
    assert!(warn_expr.is_some());

    let (plano, warn_plano) = pkg.resolve_plano("plano_inexistente");
    assert_eq!(plano, "falantes_apenas");
    assert!(warn_plano.is_some());

    let (clima, warn_clima) = pkg.resolve_scenario_climate("camarim", "frio").unwrap();
    assert_eq!(clima, "intimista");
    assert!(warn_clima.is_some());
}
