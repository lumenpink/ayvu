//! Modular 7-layer SVG paper-doll composition, anchor validation, and CSS flattening (ADR-004, ADR-005, ADR-007).

use std::collections::HashMap;
use std::fmt;

/// Canonical canvas dimensions (`1000x1400`) and anatomical anchor defaults.
pub const CANONICAL_VIEWBOX: &str = "0 0 1000 1400";
pub const DEFAULT_ANCHOR_OLHOS: [i32; 2] = [500, 460];
pub const DEFAULT_ANCHOR_BOCA: [i32; 2] = [500, 565];
pub const DEFAULT_ANCHOR_OMBRO_ESQ: [i32; 2] = [330, 740];
pub const DEFAULT_ANCHOR_OMBRO_DIR: [i32; 2] = [670, 740];
pub const DEFAULT_SAFE_ZONE: [i32; 4] = [260, 180, 740, 980];

/// Errors produced during paper-doll validation or layer assembly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaperDollError {
    InvalidViewBox(String),
    MissingAnchor(&'static str),
    InvalidAnchorFormat(&'static str),
    MissingLayer(&'static str),
}

impl fmt::Display for PaperDollError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PaperDollError::InvalidViewBox(vb) => {
                write!(
                    f,
                    "Expected canonical viewBox '{}', found '{}'",
                    CANONICAL_VIEWBOX, vb
                )
            }
            PaperDollError::MissingAnchor(attr) => write!(f, "Missing required anchor '{}'", attr),
            PaperDollError::InvalidAnchorFormat(attr) => {
                write!(f, "Invalid coordinate format in '{}'", attr)
            }
            PaperDollError::MissingLayer(id) => write!(f, "Missing required SVG layer '{}'", id),
        }
    }
}

impl std::error::Error for PaperDollError {}

/// Validated geometric anchors extracted from a canonical SVG root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanonicalAnchors {
    pub olhos: [i32; 2],
    pub boca: [i32; 2],
    pub ombro_esq: [i32; 2],
    pub ombro_dir: [i32; 2],
    pub safe_zone: [i32; 4],
}

/// Raw SVG sources for the 7 modular paper-doll layers.
#[derive(Debug, Clone)]
pub struct PaperDollLayers {
    pub cabelo_svg: String,
    pub corpo_svg: String,
    pub roupa_svg: String,
    pub cabeca_svg: String,
    pub expressao_svg: String,
    pub acessorios_svg: Option<String>,
}

/// Validates canonical `viewBox` and required `data-anchor-*` attributes on an SVG document.
pub fn validate_canonical_anchors(svg: &str) -> Result<CanonicalAnchors, PaperDollError> {
    let viewbox = extract_attr(svg, "viewBox").unwrap_or_default();
    if viewbox.trim() != CANONICAL_VIEWBOX {
        return Err(PaperDollError::InvalidViewBox(viewbox));
    }

    Ok(CanonicalAnchors {
        olhos: parse_pair(svg, "data-anchor-olhos")?,
        boca: parse_pair(svg, "data-anchor-boca")?,
        ombro_esq: parse_pair(svg, "data-anchor-ombro-esq")?,
        ombro_dir: parse_pair(svg, "data-anchor-ombro-dir")?,
        safe_zone: parse_quad(svg, "data-safe-zone")?,
    })
}

/// Assembles the 7 modular layers in deterministic Z-index order on the canonical `1000x1400` canvas.
pub fn assemble_paper_doll(layers: &PaperDollLayers) -> Result<String, PaperDollError> {
    let cabelo_tras = extract_group(&layers.cabelo_svg, "camada-cabelo-tras")?;
    let corpo_base = extract_group(&layers.corpo_svg, "camada-corpo-base")?;
    let roupa = extract_group(&layers.roupa_svg, "camada-roupa")?;
    let cabeca_base = extract_group(&layers.cabeca_svg, "camada-cabeca-base")?;
    let expressao = extract_group(&layers.expressao_svg, "camada-expressao")?;
    let cabelo_frente = extract_group(&layers.cabelo_svg, "camada-cabelo-frente")?;
    let acessorios = match &layers.acessorios_svg {
        Some(svg) => extract_group(svg, "camada-acessorios")?,
        None => String::from("<g id=\"camada-acessorios\"></g>"),
    };

    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{}\" \
         data-anchor-olhos=\"{},{}\" data-anchor-boca=\"{},{}\" \
         data-anchor-ombro-esq=\"{},{}\" data-anchor-ombro-dir=\"{},{}\" \
         data-safe-zone=\"{},{},{},{}\">\n\
         {}\n{}\n{}\n{}\n{}\n{}\n{}\n\
         </svg>",
        CANONICAL_VIEWBOX,
        DEFAULT_ANCHOR_OLHOS[0],
        DEFAULT_ANCHOR_OLHOS[1],
        DEFAULT_ANCHOR_BOCA[0],
        DEFAULT_ANCHOR_BOCA[1],
        DEFAULT_ANCHOR_OMBRO_ESQ[0],
        DEFAULT_ANCHOR_OMBRO_ESQ[1],
        DEFAULT_ANCHOR_OMBRO_DIR[0],
        DEFAULT_ANCHOR_OMBRO_DIR[1],
        DEFAULT_SAFE_ZONE[0],
        DEFAULT_SAFE_ZONE[1],
        DEFAULT_SAFE_ZONE[2],
        DEFAULT_SAFE_ZONE[3],
        cabelo_tras,
        corpo_base,
        roupa,
        cabeca_base,
        expressao,
        cabelo_frente,
        acessorios
    ))
}

/// Wraps raw PNG bytes as a base64 `<image>` inside a canonical `1000x1400` SVG layer group.
pub fn wrap_png_as_layer(group_id: &str, png_bytes: &[u8]) -> String {
    let b64 = encode_base64(png_bytes);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{}\">\
         <g id=\"{}\"><image href=\"data:image/png;base64,{}\" width=\"1000\" height=\"1400\"/></g>\
         </svg>",
        CANONICAL_VIEWBOX, group_id, b64
    )
}

fn encode_base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[(n >> 18) & 0x3f] as char);
        out.push(TABLE[(n >> 12) & 0x3f] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(n >> 6) & 0x3f] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[n & 0x3f] as char
        } else {
            '='
        });
    }
    out
}

/// Ordered CSS rule list: `(selector, properties)` where later rules override earlier ones.
pub type CssRuleList = Vec<(String, HashMap<String, String>)>;

/// Parses simple CSS rules (`.class { prop: val; }` or `#id { prop: val; }`) into an ordered list.
pub fn parse_css_rules(css: &str) -> CssRuleList {
    let mut rules = Vec::new();
    let mut rest = css;
    while let Some(open_brace) = rest.find('{') {
        let selector_raw = rest[..open_brace].trim();
        let after_open = &rest[open_brace + 1..];
        let Some(close_brace) = after_open.find('}') else {
            break;
        };
        let body = &after_open[..close_brace];
        let mut props = HashMap::new();
        for decl in body.split(';') {
            if let Some((k, v)) = decl.split_once(':') {
                let key = k.trim().to_string();
                let val = v.trim().to_string();
                if !key.is_empty() && !val.is_empty() {
                    props.insert(key, val);
                }
            }
        }
        if !selector_raw.is_empty() && !props.is_empty() {
            for sel in selector_raw.split(',') {
                let s = sel.trim();
                if !s.is_empty() {
                    rules.push((s.to_string(), props.clone()));
                }
            }
        }
        rest = &after_open[close_brace + 1..];
    }
    rules
}

/// Strips `<style>` blocks and flattens matching CSS class/ID rules into inline SVG attributes.
pub fn flatten_svg_css(svg: &str, rules: &CssRuleList) -> String {
    let cleaned = strip_style_blocks(svg);
    let mut out = String::with_capacity(cleaned.len() + 256);
    let mut pos = 0;

    while let Some(lt) = cleaned[pos..].find('<') {
        let abs_lt = pos + lt;
        out.push_str(&cleaned[pos..abs_lt]);

        let Some(gt_rel) = cleaned[abs_lt..].find('>') else {
            out.push_str(&cleaned[abs_lt..]);
            return out;
        };
        let abs_gt = abs_lt + gt_rel;
        let tag = &cleaned[abs_lt..=abs_gt];

        if tag.starts_with("</") || tag.starts_with("<?") || tag.starts_with("<!") {
            out.push_str(tag);
        } else {
            out.push_str(&apply_rules_to_tag(tag, rules));
        }
        pos = abs_gt + 1;
    }

    out.push_str(&cleaned[pos..]);
    out
}

fn apply_rules_to_tag(tag: &str, rules: &CssRuleList) -> String {
    let classes: Vec<String> = extract_attr(tag, "class")
        .map(|c| c.split_whitespace().map(|s| s.to_string()).collect())
        .unwrap_or_default();
    let id = extract_attr(tag, "id");

    if classes.is_empty() && id.is_none() {
        return tag.to_string();
    }

    let mut resolved: HashMap<String, String> = HashMap::new();
    for (selector, props) in rules {
        let matched = if let Some(cls) = selector.strip_prefix('.') {
            classes.iter().any(|c| c == cls)
        } else if let Some(sel_id) = selector.strip_prefix('#') {
            id.as_deref() == Some(sel_id)
        } else {
            false
        };
        if matched {
            for (k, v) in props {
                resolved.insert(k.clone(), v.clone());
            }
        }
    }

    if resolved.is_empty() {
        return tag.to_string();
    }

    let self_closing = tag.ends_with("/>");
    let suffix = if self_closing { "/>" } else { ">" };
    let mut head = tag[..tag.len() - suffix.len()].to_string();

    let mut keys: Vec<String> = resolved.keys().cloned().collect();
    keys.sort();
    let mut attrs = String::new();
    for k in keys {
        if let Some(v) = resolved.get(&k) {
            head = remove_attr(&head, &k);
            attrs.push_str(&format!(" {}=\"{}\"", k, v));
        }
    }

    format!("{}{}{}", head, attrs, suffix)
}

fn remove_attr(tag_head: &str, name: &str) -> String {
    let needle = format!(" {}=\"", name);
    let Some(start) = tag_head.find(&needle) else {
        return tag_head.to_string();
    };
    let val_start = start + needle.len();
    let Some(rel_end) = tag_head[val_start..].find('"') else {
        return tag_head.to_string();
    };
    let end = val_start + rel_end + 1;
    format!("{}{}", &tag_head[..start], &tag_head[end..])
}

fn strip_style_blocks(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(start) = rest.find("<style") {
        out.push_str(&rest[..start]);
        if let Some(end_rel) = rest[start..].find("</style>") {
            rest = &rest[start + end_rel + "</style>".len()..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn extract_attr(tag: &str, name: &str) -> Option<String> {
    let needle = format!("{}=\"", name);
    let start = tag.find(&needle)? + needle.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_string())
}

fn parse_pair(svg: &str, attr: &'static str) -> Result<[i32; 2], PaperDollError> {
    let raw = extract_attr(svg, attr).ok_or(PaperDollError::MissingAnchor(attr))?;
    let mut parts = raw.split(',').map(|s| s.trim().parse::<i32>());
    match (parts.next(), parts.next(), parts.next()) {
        (Some(Ok(x)), Some(Ok(y)), None) => Ok([x, y]),
        _ => Err(PaperDollError::InvalidAnchorFormat(attr)),
    }
}

fn parse_quad(svg: &str, attr: &'static str) -> Result<[i32; 4], PaperDollError> {
    let raw = extract_attr(svg, attr).ok_or(PaperDollError::MissingAnchor(attr))?;
    let nums: Result<Vec<i32>, _> = raw.split(',').map(|s| s.trim().parse::<i32>()).collect();
    let nums = nums.map_err(|_| PaperDollError::InvalidAnchorFormat(attr))?;
    if nums.len() != 4 {
        return Err(PaperDollError::InvalidAnchorFormat(attr));
    }
    Ok([nums[0], nums[1], nums[2], nums[3]])
}

fn extract_group(svg: &str, group_id: &'static str) -> Result<String, PaperDollError> {
    let marker = format!("id=\"{}\"", group_id);
    let id_pos = svg
        .find(&marker)
        .ok_or(PaperDollError::MissingLayer(group_id))?;
    let g_start = svg[..id_pos]
        .rfind("<g")
        .ok_or(PaperDollError::MissingLayer(group_id))?;

    let mut depth = 0usize;
    let mut i = g_start;
    let bytes = svg.as_bytes();
    while i < bytes.len() {
        if svg[i..].starts_with("<g")
            && (bytes.get(i + 2).copied() == Some(b' ') || bytes.get(i + 2).copied() == Some(b'>'))
        {
            depth += 1;
            i += 2;
        } else if svg[i..].starts_with("</g>") {
            depth = depth.saturating_sub(1);
            i += 4;
            if depth == 0 {
                return Ok(svg[g_start..i].to_string());
            }
        } else {
            i += 1;
        }
    }

    Err(PaperDollError::MissingLayer(group_id))
}
