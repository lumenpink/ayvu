use crate::character::CharacterRegistry;
use crate::intimate_framing::{compose_frame_placements, CharacterPlacement, FramingPlan};
use crate::model::StripLayout;
use crate::paper_doll::{
    assemble_paper_doll, flatten_svg_css, parse_css_rules, CssRuleList, PaperDollLayers,
};
use crate::parser::parse_dialogue_script;
use crate::renderer::render_comic_strip_to_svg;
use crate::universe::UniversePackage;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tiny_http::{Header, Method, Response, Server, StatusCode};

#[derive(Debug, Clone)]
pub struct ServerHandle {
    shutdown: Arc<AtomicBool>,
    port: u16,
}

impl ServerHandle {
    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn stop(&self) {
        self.shutdown.store(true, Ordering::SeqCst);
        // Ping server to unblock recv() loop
        let _ = std::net::TcpStream::connect(format!("127.0.0.1:{}", self.port));
    }
}

#[derive(Deserialize)]
struct RenderRequest {
    text: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    layout: Option<String>,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
}

#[derive(Serialize)]
struct VersionResponse {
    version: &'static str,
}

#[derive(Deserialize)]
struct ComposeRequest {
    universe_dir: String,
    primary_char: String,
    #[serde(default)]
    secondary_char: Option<String>,
    #[serde(default = "default_expressao")]
    expressao: String,
    #[serde(default = "default_plano")]
    plano: String,
    #[serde(default)]
    clima: Option<String>,
    #[serde(default = "default_viewport")]
    viewport: [f32; 2],
}

fn default_expressao() -> String {
    "neutro".to_string()
}

fn default_plano() -> String {
    "falantes_apenas".to_string()
}

fn default_viewport() -> [f32; 2] {
    [1920.0, 1080.0]
}

#[derive(Serialize)]
struct ComposeResponse {
    universe: String,
    plano: FramingPlan,
    clima: Option<String>,
    vignette: bool,
    suppress_center_balloons: bool,
    warnings: Vec<String>,
    placements: Vec<CharacterPlacement>,
    svgs: HashMap<String, String>,
}

/// Helper to start HTTP server on an OS-assigned random port for tests or embedding
pub fn run_server_on_random_port() -> Result<ServerHandle, Box<dyn std::error::Error>> {
    let (_, handle) =
        start_server_in_background("127.0.0.1", 0).map_err(Box::<dyn std::error::Error>::from)?;
    thread::sleep(Duration::from_millis(50));
    Ok(handle)
}

/// Start HTTP server in a background thread for tests and embedded usage
pub fn start_server_in_background(host: &str, port: u16) -> Result<(u16, ServerHandle), String> {
    let server = Server::http(format!("{}:{}", host, port))
        .map_err(|e| format!("Failed to bind HTTP server to {}:{}: {}", host, port, e))?;

    let bound_port = server
        .server_addr()
        .to_ip()
        .map(|a| a.port())
        .unwrap_or(port);

    let shutdown = Arc::new(AtomicBool::new(false));
    let shutdown_clone = Arc::clone(&shutdown);

    let handle = ServerHandle {
        shutdown,
        port: bound_port,
    };

    thread::spawn(move || {
        let server = server;
        while !shutdown_clone.load(Ordering::SeqCst) {
            match server.recv_timeout(Duration::from_millis(200)) {
                Ok(Some(request)) => {
                    handle_request(request);
                }
                Ok(None) => {}
                Err(_) => break,
            }
        }
    });

    Ok((bound_port, handle))
}

/// Run HTTP server synchronously (CLI daemon mode)
pub fn run_server(host: &str, port: u16) -> Result<(), String> {
    let server = Server::http(format!("{}:{}", host, port))
        .map_err(|e| format!("Failed to bind HTTP server to {}:{}: {}", host, port, e))?;

    println!(
        "Ayvu HTTP microservice listening on http://{}:{}",
        host, port
    );
    println!("Endpoints available: POST /render, GET /render?text=..., GET /characters, GET /health, GET /version");

    for request in server.incoming_requests() {
        handle_request(request);
    }

    Ok(())
}

fn handle_request(mut request: tiny_http::Request) {
    let cors_header = Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap();
    let cors_methods = Header::from_bytes(
        &b"Access-Control-Allow-Methods"[..],
        &b"GET, POST, OPTIONS"[..],
    )
    .unwrap();
    let cors_headers = Header::from_bytes(
        &b"Access-Control-Allow-Headers"[..],
        &b"Content-Type, Authorization"[..],
    )
    .unwrap();

    // Handle OPTIONS for CORS pre-flight
    if request.method() == &Method::Options {
        let res = Response::empty(StatusCode(204))
            .with_header(cors_header)
            .with_header(cors_methods)
            .with_header(cors_headers);
        let _ = request.respond(res);
        return;
    }

    let url = request.url().to_string();
    let (path, query) = match url.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (url.as_str(), None),
    };

    match (request.method(), path) {
        (&Method::Get, "/") | (&Method::Get, "/index.html") => {
            let html = include_str!("../site/index.html");
            let header =
                Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap();
            let res = Response::from_string(html)
                .with_header(header)
                .with_header(cors_header);
            let _ = request.respond(res);
        }
        (&Method::Get, "/character.html") | (&Method::Get, "/characters.html") => {
            let html = include_str!("../site/character.html");
            let header =
                Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap();
            let res = Response::from_string(html)
                .with_header(header)
                .with_header(cors_header);
            let _ = request.respond(res);
        }
        (&Method::Get, "/health") => {
            let json = serde_json::to_string(&HealthResponse {
                status: "ok",
                service: "ayvu",
            })
            .unwrap();

            let header = Header::from_bytes(
                &b"Content-Type"[..],
                &b"application/json; charset=utf-8"[..],
            )
            .unwrap();
            let res = Response::from_string(json)
                .with_header(header)
                .with_header(cors_header);
            let _ = request.respond(res);
        }
        (&Method::Get, "/version") => {
            let json = serde_json::to_string(&VersionResponse {
                version: crate::VERSION,
            })
            .unwrap();

            let header = Header::from_bytes(
                &b"Content-Type"[..],
                &b"application/json; charset=utf-8"[..],
            )
            .unwrap();
            let res = Response::from_string(json)
                .with_header(header)
                .with_header(cors_header);
            let _ = request.respond(res);
        }
        (&Method::Get, "/characters") => {
            let registry = CharacterRegistry::default();
            let metadata = registry.list_metadata();
            let json = serde_json::to_string(&metadata).unwrap();

            let header = Header::from_bytes(
                &b"Content-Type"[..],
                &b"application/json; charset=utf-8"[..],
            )
            .unwrap();
            let res = Response::from_string(json)
                .with_header(header)
                .with_header(cors_header);
            let _ = request.respond(res);
        }
        (&Method::Get, "/character") | (&Method::Get, "/character.json") => {
            let registry = CharacterRegistry::default();
            let id = query
                .and_then(|q| q.split('&').find_map(|pair| pair.strip_prefix("id=")))
                .unwrap_or("arti");

            if let Some(detail) = registry.get_detail(id) {
                let json = serde_json::to_string(&detail).unwrap();
                let header = Header::from_bytes(
                    &b"Content-Type"[..],
                    &b"application/json; charset=utf-8"[..],
                )
                .unwrap();
                let res = Response::from_string(json)
                    .with_header(header)
                    .with_header(cors_header);
                let _ = request.respond(res);
            } else {
                let res = Response::from_string("{\"error\":\"character not found\"}")
                    .with_status_code(StatusCode(404))
                    .with_header(cors_header);
                let _ = request.respond(res);
            }
        }
        (&Method::Post, "/compose") => {
            let mut body = String::new();
            if let Err(e) = request.as_reader().read_to_string(&mut body) {
                let res = Response::from_string(format!("Failed to read request body: {}", e))
                    .with_status_code(StatusCode(400))
                    .with_header(cors_header);
                let _ = request.respond(res);
                return;
            }
            let req = match serde_json::from_str::<ComposeRequest>(&body) {
                Ok(r) => r,
                Err(e) => {
                    let res = Response::from_string(format!("Invalid JSON payload: {}", e))
                        .with_status_code(StatusCode(400))
                        .with_header(cors_header);
                    let _ = request.respond(res);
                    return;
                }
            };
            respond_with_compose(request, req, cors_header);
        }
        (&Method::Post, "/render") | (&Method::Post, "/comic") => {
            let mut body = String::new();
            if let Err(e) = request.as_reader().read_to_string(&mut body) {
                let res = Response::from_string(format!("Failed to read request body: {}", e))
                    .with_status_code(StatusCode(400));
                let _ = request.respond(res);
                return;
            }

            let (text, title, layout) = if body.trim_start().starts_with('{') {
                match serde_json::from_str::<RenderRequest>(&body) {
                    Ok(req) => (req.text, req.title, req.layout),
                    Err(e) => {
                        let res = Response::from_string(format!("Invalid JSON payload: {}", e))
                            .with_status_code(StatusCode(400));
                        let _ = request.respond(res);
                        return;
                    }
                }
            } else {
                (body, None, None)
            };

            respond_with_svg(
                request,
                &text,
                title.as_deref(),
                layout.as_deref(),
                cors_header,
            );
        }
        (&Method::Get, "/render") | (&Method::Get, "/comic") => {
            let mut text = String::new();
            let mut title = None;
            let mut layout = None;

            if let Some(q) = query {
                for pair in q.split('&') {
                    if let Some((k, v)) = pair.split_once('=') {
                        let decoded = decode_percent(v);
                        if k == "text" {
                            text = decoded;
                        } else if k == "title" {
                            title = Some(decoded);
                        } else if k == "layout" {
                            layout = Some(decoded);
                        }
                    }
                }
            }

            if text.trim().is_empty() {
                let res = Response::from_string("Missing required 'text' query parameter")
                    .with_status_code(StatusCode(400))
                    .with_header(cors_header);
                let _ = request.respond(res);
                return;
            }

            respond_with_svg(
                request,
                &text,
                title.as_deref(),
                layout.as_deref(),
                cors_header,
            );
        }
        _ => {
            let res = Response::from_string("Not Found")
                .with_status_code(StatusCode(404))
                .with_header(cors_header);
            let _ = request.respond(res);
        }
    }
}

fn respond_with_compose(request: tiny_http::Request, req: ComposeRequest, cors_header: Header) {
    let pkg = match UniversePackage::load_from_dir(Path::new(&req.universe_dir)) {
        Ok(p) => p,
        Err(e) => {
            let res = Response::from_string(e.to_string())
                .with_status_code(StatusCode(400))
                .with_header(cors_header);
            let _ = request.respond(res);
            return;
        }
    };

    let mut warnings = Vec::new();
    let (resolved_plano_str, warn_p) = pkg.resolve_plano(&req.plano);
    if let Some(w) = warn_p {
        warnings.push(w);
    }
    let plano = FramingPlan::from_str_loose(&resolved_plano_str);

    let mut rules = load_css_rules(&pkg, &pkg.manifest.estilo.folha_css);
    if let Some(ref c) = req.clima {
        if let Some(cfg) = pkg.manifest.climas.get(c) {
            rules.extend(load_css_rules(&pkg, &cfg.iluminacao_css));
        }
    }

    let mut svgs = HashMap::new();
    let mut chars = vec![req.primary_char.clone()];
    if let Some(ref sec) = req.secondary_char {
        chars.push(sec.clone());
    }

    for cid in &chars {
        let (expr, warn_e) = match pkg.resolve_expression(cid, &req.expressao) {
            Ok(res) => res,
            Err(e) => {
                let res = Response::from_string(e.to_string())
                    .with_status_code(StatusCode(400))
                    .with_header(cors_header);
                let _ = request.respond(res);
                return;
            }
        };
        if let Some(w) = warn_e {
            warnings.push(w);
        }
        match build_flattened_character_svg(&pkg, cid, &expr, &rules) {
            Ok(svg) => {
                svgs.insert(cid.clone(), svg);
            }
            Err(e) => {
                let res = Response::from_string(e)
                    .with_status_code(StatusCode(400))
                    .with_header(cors_header);
                let _ = request.respond(res);
                return;
            }
        }
    }

    let frame = compose_frame_placements(
        plano,
        &req.primary_char,
        req.secondary_char.as_deref(),
        req.viewport[0],
        req.viewport[1],
    );

    let payload = ComposeResponse {
        universe: pkg.manifest.universo.id,
        plano: frame.plano,
        clima: req.clima,
        vignette: frame.vignette,
        suppress_center_balloons: frame.suppress_center_balloons,
        warnings,
        placements: frame.placements,
        svgs,
    };

    let json = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());
    let content_type = Header::from_bytes(
        &b"Content-Type"[..],
        &b"application/json; charset=utf-8"[..],
    )
    .unwrap();
    let res = Response::from_string(json)
        .with_header(content_type)
        .with_header(cors_header);
    let _ = request.respond(res);
}

fn load_css_rules(pkg: &UniversePackage, rel_path: &str) -> CssRuleList {
    pkg.resolve_asset_path(rel_path)
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|css| parse_css_rules(&css))
        .unwrap_or_default()
}

fn build_flattened_character_svg(
    pkg: &UniversePackage,
    char_id: &str,
    expr: &str,
    rules: &CssRuleList,
) -> Result<String, String> {
    let ch = pkg.get_character(char_id).map_err(|e| e.to_string())?;
    let read_rel = |rel: &str| -> Result<String, String> {
        let p = pkg.resolve_asset_path(rel).map_err(|e| e.to_string())?;
        std::fs::read_to_string(&p).map_err(|e| format!("{}: {}", p.display(), e))
    };

    let expr_rel = format!(
        "{}/{}.svg",
        pkg.manifest.camadas_comuns.expressoes_dir, expr
    );
    let layers = PaperDollLayers {
        cabelo_svg: read_rel(&ch.cabelo_svg)?,
        corpo_svg: read_rel(&pkg.manifest.camadas_comuns.corpo_padrao_svg)?,
        roupa_svg: read_rel(&pkg.manifest.camadas_comuns.roupa_padrao_svg)?,
        cabeca_svg: read_rel(&pkg.manifest.camadas_comuns.cabeca_base_svg)?,
        expressao_svg: read_rel(&expr_rel)?,
        acessorios_svg: None,
    };

    let assembled = assemble_paper_doll(&layers).map_err(|e| e.to_string())?;
    Ok(flatten_svg_css(&assembled, rules))
}

fn respond_with_svg(
    request: tiny_http::Request,
    text: &str,
    title: Option<&str>,
    layout_override: Option<&str>,
    cors_header: Header,
) {
    match parse_dialogue_script(text, title) {
        Ok(mut strip) => {
            if let Some(l) = layout_override {
                strip.layout = StripLayout::from_str_loose(l);
            }
            let svg = render_comic_strip_to_svg(&strip);
            let content_type =
                Header::from_bytes(&b"Content-Type"[..], &b"image/svg+xml; charset=utf-8"[..])
                    .unwrap();
            let res = Response::from_string(svg)
                .with_header(content_type)
                .with_header(cors_header);
            let _ = request.respond(res);
        }
        Err(e) => {
            let res = Response::from_string(format!("Script parsing error: {}", e))
                .with_status_code(StatusCode(400))
                .with_header(cors_header);
            let _ = request.respond(res);
        }
    }
}

fn decode_percent(s: &str) -> String {
    let replaced = s.replace('+', " ");
    let mut bytes = Vec::new();
    let mut chars = replaced.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '%' {
            let hex_high = chars.next();
            let hex_low = chars.next();
            if let (Some(h1), Some(h2)) = (hex_high, hex_low) {
                let hex_str = format!("{}{}", h1, h2);
                if let Ok(b) = u8::from_str_radix(&hex_str, 16) {
                    bytes.push(b);
                    continue;
                }
            }
            bytes.push(b'%');
        } else {
            let mut buf = [0; 4];
            let encoded = c.encode_utf8(&mut buf);
            bytes.extend_from_slice(encoded.as_bytes());
        }
    }

    String::from_utf8_lossy(&bytes).to_string()
}
