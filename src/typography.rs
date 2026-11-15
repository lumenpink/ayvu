//! Módulo de tipografia determinística embutida (WASM & Nativo)
//!
//! Embutimento hermético da fonte manual aberta Patrick Hand em formato WOFF2 base64
//! e tabela estática de métricas de glifos para balanceamento determinístico de linhas.

/// Fonte Patrick Hand (subset latino ocidental / PT-BR) embutida em Base64
pub const PATRICK_HAND_WOFF2_BASE64: &str =
    include_str!("../assets/fonts/PatrickHand-Subset.woff2.b64");

/// Retorna a regra CSS @font-face para ser embutida dentro de <style> no SVG
pub fn font_face_css() -> String {
    format!(
        "@font-face {{
  font-family: 'Patrick Hand';
  font-style: normal;
  font-weight: 400;
  src: url('data:font/woff2;charset=utf-8;base64,{}') format('woff2');
}}",
        PATRICK_HAND_WOFF2_BASE64.trim()
    )
}

/// Retorna a largura do glifo normalizada para 1.0em na fonte Patrick Hand
pub fn glyph_width(c: char) -> f32 {
    match c {
        '\u{0}' | '\u{300}' | '\u{301}' | '\u{303}' | '\u{309}' | '\u{30f}' | '\u{31b}'
        | '\u{323}' | '\u{325}' | '\u{326}' => 0.0,
        '\u{2d9}' => 0.14,
        '\'' => 0.164,
        '\u{a6}' => 0.17,
        '|' => 0.176,
        '\u{2018}' => 0.19,
        '\u{2079}' => 0.199,
        '\u{b7}' | '\u{b9}' => 0.2,
        ',' | '\u{2da}' | '\u{2f3}' => 0.202,
        '\u{201a}' => 0.208,
        '.' | '\u{a1}' => 0.214,
        '`' | '\u{b3}' | '\u{2019}' | '\u{2074}' => 0.22,
        '\u{2076}' => 0.221,
        '\u{2075}' => 0.222,
        'i' | '\u{ec}' | '\u{ed}' | '\u{ee}' | '\u{ef}' | '\u{129}' | '\u{12b}' | '\u{12d}'
        | '\u{12f}' | '\u{131}' | '\u{1d0}' | '\u{1ec9}' | '\u{1ecb}' => 0.224,
        ' ' | '\u{a0}' | '\u{b2}' => 0.23,
        ':' | ';' | '\u{b0}' => 0.232,
        'I' | 'j' | '\u{cc}' | '\u{cd}' | '\u{ce}' | '\u{cf}' | '\u{128}' | '\u{12a}'
        | '\u{12c}' | '\u{12e}' | '\u{130}' | '\u{135}' | '\u{1cf}' | '\u{1f0}' | '\u{237}'
        | '\u{1ec8}' | '\u{1eca}' => 0.235,
        '\u{2078}' => 0.237,
        '\u{2077}' => 0.242,
        '!' | '\u{b4}' | '\u{2bc}' => 0.247,
        '\u{2070}' => 0.248,
        'l' | '\u{13a}' | '\u{13c}' => 0.266,
        '\u{207f}' => 0.27,
        '\u{aa}' => 0.289,
        ']' => 0.296,
        '\u{201e}' => 0.298,
        '\u{ba}' => 0.299,
        '\u{2d8}' | '\u{2db}' | '\u{203a}' => 0.3,
        '"' | '[' | '\u{201d}' => 0.303,
        '\u{2039}' => 0.304,
        '\u{2dd}' => 0.307,
        '\u{275c}' => 0.313,
        '\u{201c}' => 0.315,
        '\u{275b}' => 0.316,
        '\u{17f}' => 0.32,
        '\u{2c6}' | '\u{2c7}' => 0.325,
        '}' => 0.328,
        '\r' => 0.333,
        '(' => 0.334,
        '{' => 0.339,
        't' | '\u{163}' | '\u{165}' | '\u{167}' | '\u{21b}' => 0.344,
        '\u{13e}' | '\u{140}' => 0.35,
        '\u{2022}' => 0.352,
        'f' => 0.359,
        '1' => 0.363,
        ')' => 0.364,
        '9' => 0.367,
        '?' => 0.368,
        'J' | '^' | '\u{134}' => 0.37,
        'L' | '\u{139}' | '\u{13b}' | '\u{13d}' | '\u{13f}' => 0.372,
        '4' | 'F' | '\u{bf}' => 0.375,
        '\u{142}' => 0.38,
        '\u{a7}' => 0.384,
        'r' | 's' | '\u{155}' | '\u{157}' | '\u{159}' | '\u{15b}' | '\u{15d}' | '\u{15f}'
        | '\u{161}' | '\u{219}' => 0.385,
        'c' | '\u{e7}' | '\u{107}' | '\u{109}' | '\u{10b}' | '\u{10d}' => 0.388,
        'd' => 0.39,
        'a' | '\u{e0}' | '\u{e1}' | '\u{e2}' | '\u{e3}' | '\u{e4}' | '\u{e5}' | '\u{101}'
        | '\u{103}' | '\u{105}' | '\u{1ce}' | '\u{1fb}' | '\u{1e01}' | '\u{1ea1}' | '\u{1ea3}'
        | '\u{1ea5}' | '\u{1ea7}' | '\u{1ea9}' | '\u{1eab}' | '\u{1ead}' | '\u{1eaf}'
        | '\u{1eb1}' | '\u{1eb3}' | '\u{1eb5}' | '\u{1eb7}' => 0.392,
        '<' | '\u{2264}' => 0.396,
        '\u{2020}' => 0.397,
        'e' | '\u{e8}' | '\u{e9}' | '\u{ea}' | '\u{eb}' | '\u{113}' | '\u{115}' | '\u{117}'
        | '\u{119}' | '\u{11b}' | '\u{1eb9}' | '\u{1ebb}' | '\u{1ebd}' | '\u{1ebf}'
        | '\u{1ec1}' | '\u{1ec3}' | '\u{1ec5}' | '\u{1ec7}' => 0.398,
        '6' => 0.399,
        '>' | 'u' | 'v' | '\u{af}' | '\u{b8}' | '\u{f9}' | '\u{fa}' | '\u{fb}' | '\u{fc}'
        | '\u{169}' | '\u{16b}' | '\u{16d}' | '\u{16f}' | '\u{171}' | '\u{173}' | '\u{1b0}'
        | '\u{1d4}' | '\u{2dc}' | '\u{1ee5}' | '\u{1ee7}' | '\u{1ee9}' | '\u{1eeb}'
        | '\u{1eed}' | '\u{1eef}' | '\u{1ef1}' => 0.4,
        'o' | '\u{f2}' | '\u{f3}' | '\u{f4}' | '\u{f5}' | '\u{f6}' | '\u{14d}' | '\u{14f}'
        | '\u{151}' | '\u{1a1}' | '\u{1d2}' | '\u{1ecd}' | '\u{1ecf}' | '\u{1ed1}' | '\u{1ed3}'
        | '\u{1ed5}' | '\u{1ed7}' | '\u{1ed9}' | '\u{1edb}' | '\u{1edd}' | '\u{1edf}'
        | '\u{1ee1}' | '\u{1ee3}' => 0.403,
        '*' | '-' | '\u{a8}' | '\u{ad}' => 0.404,
        '\u{2021}' => 0.411,
        'b' | '\u{2265}' => 0.412,
        'k' | '\u{137}' => 0.415,
        '\\' | 'h' | '\u{f8}' | '\u{125}' | '\u{1ff}' | '\u{2013}' => 0.42,
        '/' | '5' | 'y' | '\u{fd}' | '\u{ff}' | '\u{177}' | '\u{1ef3}' | '\u{1ef5}'
        | '\u{1ef7}' | '\u{1ef9}' => 0.423,
        '\u{a2}' => 0.424,
        'p' | 'z' | '\u{17a}' | '\u{17c}' | '\u{17e}' => 0.428,
        '8' => 0.433,
        '\u{20ab}' => 0.44,
        'E' | 'Y' | '\u{c8}' | '\u{c9}' | '\u{ca}' | '\u{cb}' | '\u{dd}' | '\u{112}'
        | '\u{114}' | '\u{116}' | '\u{118}' | '\u{11a}' | '\u{176}' | '\u{178}' | '\u{1eb8}'
        | '\u{1eba}' | '\u{1ebc}' | '\u{1ebe}' | '\u{1ec0}' | '\u{1ec2}' | '\u{1ec4}'
        | '\u{1ec6}' | '\u{1ef2}' | '\u{1ef4}' | '\u{1ef6}' | '\u{1ef8}' => 0.442,
        'g' | '\u{11d}' | '\u{11f}' | '\u{121}' | '\u{123}' => 0.445,
        '0' | '3' | 'x' => 0.448,
        '\u{111}' | '\u{127}' | '\u{141}' => 0.45,
        '\u{14b}' | '\u{25ca}' => 0.451,
        'n' | '\u{f1}' | '\u{144}' | '\u{146}' | '\u{148}' | '\u{149}' => 0.452,
        'R' | '\u{fe}' | '\u{154}' | '\u{156}' | '\u{158}' => 0.454,
        '#' => 0.457,
        'S' | '\u{133}' | '\u{15a}' | '\u{15c}' | '\u{15e}' | '\u{160}' | '\u{218}' => 0.459,
        'q' | 'w' | '\u{f0}' | '\u{175}' | '\u{1e81}' | '\u{1e83}' | '\u{1e85}' => 0.463,
        '\u{a5}' => 0.464,
        '2' | 'H' | 'T' | '\u{124}' | '\u{162}' | '\u{164}' | '\u{166}' | '\u{21a}' => 0.468,
        '\u{2212}' => 0.472,
        'D' | '\u{b1}' | '\u{10e}' => 0.475,
        '\u{2122}' => 0.476,
        '\u{ab}' => 0.478,
        '+' | 'G' | '\u{11c}' | '\u{11e}' | '\u{120}' | '\u{122}' => 0.48,
        'P' | '\u{20ac}' => 0.481,
        '\u{ac}' => 0.484,
        'A' | '\u{c0}' | '\u{c1}' | '\u{c2}' | '\u{c3}' | '\u{c4}' | '\u{c5}' | '\u{100}'
        | '\u{102}' | '\u{104}' | '\u{1cd}' | '\u{1fa}' | '\u{1e00}' | '\u{1ea0}' | '\u{1ea2}'
        | '\u{1ea4}' | '\u{1ea6}' | '\u{1ea8}' | '\u{1eaa}' | '\u{1eac}' | '\u{1eae}'
        | '\u{1eb0}' | '\u{1eb2}' | '\u{1eb4}' | '\u{1eb6}' => 0.488,
        '\u{d7}' => 0.49,
        '\u{de}' => 0.492,
        '\u{3bc}' => 0.493,
        '7' => 0.495,
        '\u{b6}' | '\u{126}' => 0.5,
        '\u{138}' => 0.506,
        '$' | 'B' | 'Z' | '\u{179}' | '\u{17b}' | '\u{17d}' | '\u{2766}' => 0.507,
        '\u{bb}' => 0.508,
        '\u{f7}' => 0.519,
        'K' | '\u{136}' => 0.523,
        '~' | '\u{df}' => 0.529,
        '&' => 0.53,
        'N' | '\u{d1}' | '\u{143}' | '\u{145}' | '\u{147}' | '\u{14a}' => 0.532,
        '\u{bc}' => 0.535,
        '\u{be}' => 0.536,
        '\u{3a9}' => 0.547,
        'C' | '\u{c7}' | '\u{106}' | '\u{108}' | '\u{10a}' | '\u{10c}' => 0.548,
        '@' | 'U' | '\u{a3}' | '\u{d9}' | '\u{da}' | '\u{db}' | '\u{dc}' | '\u{10f}'
        | '\u{110}' | '\u{168}' | '\u{16a}' | '\u{16c}' | '\u{16e}' | '\u{170}' | '\u{172}'
        | '\u{1af}' | '\u{1d3}' | '\u{1ee4}' | '\u{1ee6}' | '\u{1ee8}' | '\u{1eea}'
        | '\u{1eec}' | '\u{1eee}' | '\u{1ef0}' | '\u{20a3}' | '\u{20a4}' => 0.55,
        '\u{221a}' => 0.553,
        'O' | '\u{d2}' | '\u{d3}' | '\u{d4}' | '\u{d5}' | '\u{d6}' | '\u{14c}' | '\u{14e}'
        | '\u{150}' | '\u{1a0}' | '\u{1d1}' | '\u{1ecc}' | '\u{1ece}' | '\u{1ed0}' | '\u{1ed2}'
        | '\u{1ed4}' | '\u{1ed6}' | '\u{1ed8}' | '\u{1eda}' | '\u{1edc}' | '\u{1ede}'
        | '\u{1ee0}' | '\u{1ee2}' => 0.556,
        '\u{222b}' => 0.56,
        'V' => 0.562,
        '\u{275e}' => 0.565,
        '\u{d8}' | '\u{1fe}' => 0.568,
        '\u{20a7}' => 0.57,
        '_' | '\u{2026}' | '\u{2248}' => 0.571,
        '=' | '\u{2211}' | '\u{275d}' => 0.572,
        '\u{192}' => 0.577,
        '\u{3bb}' => 0.584,
        '\u{bd}' => 0.586,
        '\u{d0}' => 0.589,
        'M' | '\u{1e3e}' => 0.595,
        'X' => 0.601,
        '\u{132}' => 0.605,
        '\u{2260}' => 0.607,
        '\u{2044}' => 0.612,
        'W' | '\u{174}' | '\u{3c0}' | '\u{1e80}' | '\u{1e82}' | '\u{1e84}' => 0.616,
        '%' => 0.643,
        '\u{2767}' => 0.646,
        '\u{2014}' => 0.648,
        '\u{2665}' => 0.649,
        'Q' => 0.655,
        '\u{c6}' | '\u{1fc}' => 0.661,
        'm' | '\u{1e3f}' => 0.68,
        '\u{e6}' | '\u{1fd}' => 0.682,
        '\u{153}' => 0.687,
        '\u{a4}' => 0.692,
        '\u{a9}' => 0.759,
        '\u{ae}' => 0.76,
        '\u{152}' => 0.775,
        '\u{2030}' => 0.958,
        '\u{221e}' => 0.975,
        _ => 0.50,
    }
}

/// Mede a largura calculada de uma linha de texto na fonte Patrick Hand (em pontos/pixels)
pub fn measure_text_width(text: &str, font_size: f32) -> f32 {
    text.chars().map(glyph_width).sum::<f32>() * font_size
}

/// Balanceia e quebra o texto em linhas respeitando uma largura máxima,
/// proibindo estritamente a quebra de palavras no meio.
pub fn wrap_text(text: &str, max_width: f32, font_size: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let paragraphs = text.lines();

    for para in paragraphs {
        let words: Vec<&str> = para.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }

        let mut current_line = String::new();

        for word in words {
            if current_line.is_empty() {
                current_line.push_str(word);
            } else {
                let candidate = format!("{} {}", current_line, word);
                let w = measure_text_width(&candidate, font_size);
                if w <= max_width {
                    current_line = candidate;
                } else {
                    lines.push(current_line);
                    current_line = word.to_string();
                }
            }
        }

        if !current_line.is_empty() {
            lines.push(current_line);
        }
    }

    if lines.is_empty() && !text.trim().is_empty() {
        lines.push(text.trim().to_string());
    }

    lines
}
