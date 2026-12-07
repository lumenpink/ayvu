use ayvu::server::run_server_on_random_port;
use std::fs;
use std::path::Path;

#[test]
fn test_cargo_toml_has_no_wasm_configuration() {
    let cargo_toml = fs::read_to_string("Cargo.toml").expect("Cargo.toml should exist");
    assert!(
        !cargo_toml.contains("cdylib"),
        "Cargo.toml must not configure cdylib for WASM"
    );
    assert!(
        !cargo_toml.contains("wasm-bindgen"),
        "Cargo.toml must not include wasm-bindgen dependency"
    );
    assert!(
        !cargo_toml.contains("wasm-pack"),
        "Cargo.toml must not include wasm-pack metadata"
    );
}

#[test]
fn test_wasm_module_and_pkg_artifacts_removed() {
    assert!(
        !Path::new("src/wasm.rs").exists(),
        "src/wasm.rs must be removed"
    );
    assert!(
        !Path::new("site/pkg").exists(),
        "site/pkg directory must be removed"
    );
}

#[test]
fn test_server_does_not_serve_pkg_wasm_routes() {
    let handle = run_server_on_random_port().expect("server should start");
    let port = handle.port();
    let url = format!("http://127.0.0.1:{}/pkg/ayvu.js", port);
    let result = ureq::get(&url).call();
    handle.stop();

    match result {
        Err(ureq::Error::Status(404, _)) => {}
        other => panic!("Expected 404 Not Found for /pkg/ayvu.js, got: {:?}", other),
    }
}
