use crate::balloon::{
    escape_xml, measure_balloon, render_balloon_svg, render_rectangular_balloon_svg_with_tail,
    BalloonTail, Point,
};
use crate::camera::CameraPlan;
use crate::character::CharacterRegistry;
use crate::editorial::{render_editorial_footer_svg, render_editorial_header_svg};
use crate::embedded::{extract_hu_backdrop_ink, get_character_asset};
use crate::layout::{
    plan_panel_balloon_pages, DialogueTurn, PanelBalloonPage, PanelObstacles, Rect,
    SceneContinuityTracker,
};
use crate::model::{
    ComicStrip, DialogueLine, Emotion, Panel, StickerType, StripLayout, VisualEffect,
};
use crate::parser::MarkdownStrip;
use crate::typography::font_face_css;

pub const PANEL_WIDTH: f64 = 280.0;
pub const PANEL_HEIGHT: f64 = 280.0;
pub const PANEL_MARGIN: f64 = 16.0;

/// Render an entire ComicStrip to a standalone SVG string using the default embedded character registry
pub fn render_comic_strip_to_svg(strip: &ComicStrip) -> String {
    let registry = CharacterRegistry::default();
    render_comic_strip_to_svg_with_registry(strip, &registry)
}

/// Render an entire ComicStrip to a standalone SVG string using a provided CharacterRegistry
pub fn render_comic_strip_to_svg_with_registry(
    strip: &ComicStrip,
    registry: &CharacterRegistry,
) -> String {
    let mut registry_clone = registry.clone();
    let title_height = if strip.title.is_some() { 48.0 } else { 0.0 };

    // Compute (px, py, pw) for each panel according to strip layout
    let (panel_layouts, total_width, total_height) = match strip.layout {
        StripLayout::Horizontal => {
            let mut layouts = Vec::with_capacity(strip.panels.len());
            let mut cur_x = PANEL_MARGIN;
            for panel in &strip.panels {
                let pw = panel.resolve_width();
                let py = PANEL_MARGIN + title_height;
                layouts.push((cur_x, py, pw));
                cur_x += pw + PANEL_MARGIN;
            }
            let w = if strip.panels.is_empty() {
                PANEL_WIDTH + (PANEL_MARGIN * 2.0)
            } else {
                cur_x
            };
            let h = PANEL_HEIGHT + (PANEL_MARGIN * 2.0) + title_height;
            (layouts, w, h)
        }
        StripLayout::Vertical => {
            let max_w = strip
                .panels
                .iter()
                .map(|p| p.resolve_width())
                .fold(PANEL_WIDTH, f64::max);
            let w = max_w + (PANEL_MARGIN * 2.0);
            let mut layouts = Vec::with_capacity(strip.panels.len());
            let mut cur_y = PANEL_MARGIN + title_height;
            for panel in &strip.panels {
                let pw = panel.resolve_width();
                let px = PANEL_MARGIN + (max_w - pw) / 2.0;
                layouts.push((px, cur_y, pw));
                cur_y += PANEL_HEIGHT + PANEL_MARGIN;
            }
            let h = if strip.panels.is_empty() {
                PANEL_HEIGHT + (PANEL_MARGIN * 2.0) + title_height
            } else {
                cur_y
            };
            (layouts, w, h)
        }
        StripLayout::Grid => {
            let rows: Vec<&[Panel]> = strip.panels.chunks(2).collect();
            let mut max_row_w: f64 = PANEL_WIDTH * 2.0 + PANEL_MARGIN * 3.0;
            for row in &rows {
                let row_w: f64 = row.iter().map(|p| p.resolve_width()).sum::<f64>()
                    + (row.len() as f64 + 1.0) * PANEL_MARGIN;
                if row_w > max_row_w {
                    max_row_w = row_w;
                }
            }
            let total_w = max_row_w;
            let mut layouts = Vec::with_capacity(strip.panels.len());
            let mut cur_y = PANEL_MARGIN + title_height;
            for row in &rows {
                let row_panels_w: f64 = row.iter().map(|p| p.resolve_width()).sum();
                let extra_space = total_w - row_panels_w - (row.len() as f64 + 1.0) * PANEL_MARGIN;
                let mut cur_x = PANEL_MARGIN + (extra_space / 2.0).max(0.0);
                for panel in *row {
                    let pw = panel.resolve_width();
                    layouts.push((cur_x, cur_y, pw));
                    cur_x += pw + PANEL_MARGIN;
                }
                cur_y += PANEL_HEIGHT + PANEL_MARGIN;
            }
            let h = if strip.panels.is_empty() {
                PANEL_HEIGHT + (PANEL_MARGIN * 2.0) + title_height
            } else {
                cur_y
            };
            (layouts, total_w, h)
        }
    };

    let mut out = String::new();

    out.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {total_width:.1} {total_height:.1}" width="{total_width:.1}" height="{total_height:.1}" style="background-color: #fdfbf7;">"##,
        total_width = total_width,
        total_height = total_height
    ));

    out.push_str(r##"<defs><style>
        .strip-title { font-family: 'Comic Sans MS', 'Comic Relief', 'Impact', sans-serif; font-size: 18px; font-weight: bold; text-anchor: middle; text-transform: uppercase; fill: #111111; letter-spacing: 1.5px; }
        .panel-bg { fill: #ffffff; }
        .panel-floor { stroke: #444444; stroke-width: 1.8; stroke-linecap: round; }
        .panel-floor-wash { fill: #f8f6f0; opacity: 0.75; }
        .panel-frame-ink { stroke: #111111; stroke-width: 2.5; stroke-linecap: square; }
        .panel-corner-tick { stroke: #111111; stroke-width: 2.5; }
        .sfx-text { font-family: 'Impact', 'Arial Black', sans-serif; font-size: 24px; font-weight: 900; text-anchor: middle; fill: #d90429; stroke: #ffffff; stroke-width: 1.5; letter-spacing: 2px; }
        .comic-prop { pointer-events: none; }
    </style></defs>"##);

    // Render Title
    if let Some(ref title) = strip.title {
        let title_x = total_width / 2.0;
        let title_y = 30.0;
        out.push_str(&format!(
            r##"<text x="{title_x:.1}" y="{title_y:.1}" class="strip-title">★ {} ★</text>"##,
            escape_xml(title)
        ));
        out.push_str(&format!(
            r##"<line x1="{}" y1="40" x2="{}" y2="40" stroke="#111111" stroke-width="1.5" stroke-dasharray="4,4" />"##,
            PANEL_MARGIN,
            total_width - PANEL_MARGIN
        ));
    }

    // Render Panels
    for (idx, (panel, &(px, py, pw))) in strip.panels.iter().zip(&panel_layouts).enumerate() {
        let effective_backdrop = panel.backdrop.as_deref().or(strip.backdrop.as_deref());

        render_single_panel(
            &mut out,
            panel,
            px,
            py,
            pw,
            idx + 1,
            effective_backdrop,
            &mut registry_clone,
        );
    }

    out.push_str("</svg>");
    out
}

struct CharacterSlot {
    speaker: String,
    char_id: String,
    char_x: f64,
    char_y: f64,
    scale: f64,
    scaled_w: f64,
    mouth: Point,
    hand: Point,
    pose_svg: String,
    flipped: bool,
}

#[allow(clippy::too_many_arguments)]
fn render_single_panel(
    out: &mut String,
    panel: &Panel,
    px: f64,
    py: f64,
    pw: f64,
    panel_num: usize,
    backdrop: Option<&str>,
    registry: &mut CharacterRegistry,
) {
    // 1. Panel background and floor staging
    out.push_str(&format!(r##"<g id="panel-{panel_num}">"##));
    out.push_str(&format!(
        r##"<rect x="{px:.1}" y="{py:.1}" width="{pw:.1}" height="{PANEL_HEIGHT:.1}" class="panel-bg" />"##
    ));

    // Optional vector backdrop (UFSC academic / vector pastoral / room) or authentic Jim Woodring bitmap
    let has_backdrop = if let Some(bg_name) = backdrop {
        if let Some(vector_svg) =
            crate::backdrop::get_vector_backdrop_svg(bg_name, px, py, pw, PANEL_HEIGHT)
        {
            out.push_str(&vector_svg);
            true
        } else if let Some(b64) = crate::assets::get_backdrop_b64(bg_name) {
            out.push_str(&format!(
                r##"<image href="data:image/png;base64,{b64}" x="{px:.1}" y="{py:.1}" width="{pw:.1}" height="{PANEL_HEIGHT:.1}" preserveAspectRatio="xMidYMid slice" opacity="0.95" />"##
            ));
            true
        } else {
            false
        }
    } else {
        false
    };

    let floor_y = if has_backdrop {
        py + PANEL_HEIGHT - 16.0
    } else {
        py + PANEL_HEIGHT - 24.0
    };

    if !has_backdrop {
        // Floor area wash & floor line
        out.push_str(&format!(
            r##"<rect x="{px:.1}" y="{floor_y:.1}" width="{pw:.1}" height="24.0" class="panel-floor-wash" />"##
        ));
        out.push_str(&format!(
            r##"<line x1="{px:.1}" y1="{floor_y:.1}" x2="{:.1}" y2="{floor_y:.1}" class="panel-floor" stroke-dasharray="12,3" />"##,
            px + pw
        ));
    }

    // Hand-inked panel frame with draft corner ticks (extending 4px beyond vertices)
    let tick = 4.0;
    out.push_str(&format!(
        r##"<g class="panel-frame-ink">
<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" class="panel-corner-tick" />
<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" class="panel-corner-tick" />
<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" class="panel-corner-tick" />
<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" class="panel-corner-tick" />
</g>"##,
        px - tick,
        py,
        px + pw + tick,
        py,
        px - tick,
        py + PANEL_HEIGHT,
        px + pw + tick,
        py + PANEL_HEIGHT,
        px,
        py - tick,
        px,
        py + PANEL_HEIGHT + tick,
        px + pw,
        py - tick,
        px + pw,
        py + PANEL_HEIGHT + tick
    ));

    // Panel number in top-right corner
    out.push_str(&format!(
        r##"<text x="{:.1}" y="{:.1}" font-size="10" font-weight="bold" fill="#aaaaaa" font-family="sans-serif">{panel_num}</text>"##,
        px + pw - 14.0,
        py + 14.0
    ));

    // 2. Identify characters present in this panel
    let mut speakers: Vec<String> = Vec::new();
    if !panel.characters.is_empty() {
        for c in &panel.characters {
            if !speakers.iter().any(|s| s.eq_ignore_ascii_case(c)) {
                speakers.push(c.clone());
            }
        }
    }
    for d in &panel.dialogues {
        if !speakers.iter().any(|s| s.eq_ignore_ascii_case(&d.speaker)) {
            speakers.push(d.speaker.clone());
        }
    }

    // 3. Resolve characters and positioning according to Comic Chat LayoutAvatars
    let mut slots: Vec<CharacterSlot> = Vec::new();
    let target_height = 125.0; // maxBodyHeight in Comic Chat (unitHeight / 1.9 = 240 / 1.9 ~ 126)

    let mut resolved_packs = Vec::new();
    let mut max_char_h: f64 = 400.0;
    for speaker in &speakers {
        let pack = registry.resolve_speaker(speaker);
        let dims = pack.dimensions();
        if dims.1 > max_char_h {
            max_char_h = dims.1;
        }
        resolved_packs.push((speaker.clone(), pack, dims));
    }

    // Comic Chat uniform scale ratio: newHeight = maxBodyHeight * (normHeight / maxNorm)
    let base_scale = target_height / max_char_h;

    // Check if sum of widths exceeds panel width
    let total_avatar_w: f64 = resolved_packs
        .iter()
        .map(|(_, _, d)| d.0 * base_scale)
        .sum();
    let max_allowed_w = pw - 24.0;
    let final_scale = if total_avatar_w > max_allowed_w && total_avatar_w > 0.0 {
        base_scale * (max_allowed_w / total_avatar_w)
    } else {
        base_scale
    };

    let actual_total_w: f64 = resolved_packs
        .iter()
        .map(|(_, _, d)| d.0 * final_scale)
        .sum();
    let margin = (pw - actual_total_w) / (resolved_packs.len() + 1).max(1) as f64;
    let mut cur_x = px + margin;
    let n_speakers = resolved_packs.len();

    for (idx, (speaker, pack, dims)) in resolved_packs.into_iter().enumerate() {
        let scale = final_scale;
        let scaled_w = dims.0 * scale;
        let scaled_h = dims.1 * scale;
        let char_id = pack.id.clone();
        let anchor = pack.balloon_anchor;
        let char_x = cur_x;
        let char_y = floor_y - scaled_h;

        // Facing direction:
        // In Comic Chat (m_flip), all Jim Woodring original base bitmaps face RIGHT.
        // In a two-character conversation, the character on the right faces LEFT (flipped)
        // so that they face each other directly.
        // In three-or-more character scenes, characters on the right half face LEFT,
        // characters on the left half face RIGHT, and center characters face their interlocutor.
        let flipped = if n_speakers <= 1 {
            false
        } else if n_speakers == 2 {
            idx == 1 // Right speaker faces Left speaker
        } else if idx < n_speakers / 2 {
            false // Left side faces right
        } else if idx > n_speakers / 2 {
            true // Right side faces left
        } else {
            // Center character in 3+ cast: face the first speaker or stage-left
            let first_speaker = panel
                .dialogues
                .first()
                .map(|d| d.speaker.as_str())
                .unwrap_or("");
            if let Some(first_idx) = speakers.iter().position(|s| s == first_speaker) {
                first_idx < idx
            } else {
                true
            }
        };

        // Pointer target points toward the mouth X position (adjusted for flip), terminating above the head apex!
        let mouth_x = if flipped {
            char_x + ((1.0 - anchor.x) * scaled_w)
        } else {
            char_x + (anchor.x * scaled_w)
        };
        let mouth = Point {
            x: mouth_x,
            y: char_y - 2.0,
        };

        let emotion = panel
            .dialogues
            .iter()
            .rev()
            .find(|d| d.speaker == speaker)
            .map(|d| d.emotion.clone())
            .unwrap_or(Emotion::Neutral);

        let hand_anchor = pack.get_hand_anchor(&emotion);
        let hand_x = if flipped {
            char_x + ((1.0 - hand_anchor.x) * scaled_w)
        } else {
            char_x + (hand_anchor.x * scaled_w)
        };
        let hand_y = char_y + (hand_anchor.y * scaled_h);
        let hand = Point {
            x: hand_x,
            y: hand_y,
        };

        let pose_svg = pack.get_pose_svg(&emotion).to_string();

        slots.push(CharacterSlot {
            speaker,
            char_id,
            char_x,
            char_y,
            scale,
            scaled_w,
            mouth,
            hand,
            pose_svg,
            flipped,
        });

        cur_x += scaled_w + margin;
    }

    // 4. Render Contact Shadows & Character Avatars
    for slot in &slots {
        if !has_backdrop {
            out.push_str(&format!(
                r##"<ellipse cx="{:.1}" cy="{:.1}" rx="{:.1}" ry="6" class="contact-shadow" fill="rgba(0,0,0,0.12)" />"##,
                slot.char_x + (slot.scaled_w / 2.0),
                floor_y + 1.0,
                (slot.scaled_w * 0.45).clamp(20.0, 45.0)
            ));
        }

        if slot.flipped {
            out.push_str(&format!(
                r##"<g class="character-pose flipped" id="char-{}" data-speaker="{}" aria-label="{}" transform="translate({:.1}, {:.1}) scale(-{:.4}, {:.4})">"##,
                escape_xml(&slot.char_id),
                escape_xml(&slot.speaker),
                escape_xml(&slot.speaker),
                slot.char_x + slot.scaled_w,
                slot.char_y,
                slot.scale,
                slot.scale
            ));
        } else {
            out.push_str(&format!(
                r##"<g class="character-pose" id="char-{}" data-speaker="{}" aria-label="{}" transform="translate({:.1}, {:.1}) scale({:.4})">"##,
                escape_xml(&slot.char_id),
                escape_xml(&slot.speaker),
                escape_xml(&slot.speaker),
                slot.char_x,
                slot.char_y,
                slot.scale
            ));
        }
        out.push_str(&slot.pose_svg);
        out.push_str("</g>");
    }

    // 4.5. Render Props (Academic & comic items in authentic nanquim style)
    let mut untargeted_count = 0;
    for prop in &panel.props {
        let is_targeted = if let Some(target_name) = &prop.target {
            slots
                .iter()
                .any(|s| s.speaker.eq_ignore_ascii_case(target_name))
        } else {
            false
        };
        if !is_targeted {
            untargeted_count += 1;
        }
    }

    let mut speaker_prop_counts: std::collections::HashMap<String, usize> =
        std::collections::HashMap::new();
    let mut untargeted_idx = 0;
    for prop in &panel.props {
        let (cx, cy, scale, flipped) = if let Some(target_name) = &prop.target {
            if let Some(slot) = slots
                .iter()
                .find(|s| s.speaker.eq_ignore_ascii_case(target_name))
            {
                // Character-held prop: position around hand anchor
                let count = speaker_prop_counts.entry(slot.speaker.clone()).or_insert(0);
                let offset_x = (*count as f64) * 16.0;
                *count += 1;
                let (grip_x, grip_y) = prop.prop_type.grip_offset();
                let prop_scale = 0.95;
                let base_x = if slot.flipped {
                    slot.hand.x - offset_x - (grip_x * prop_scale)
                } else {
                    slot.hand.x + offset_x - (grip_x * prop_scale)
                };
                let base_y = slot.hand.y - (grip_y * prop_scale);
                (
                    base_x.clamp(px + 12.0, px + pw - 12.0),
                    base_y,
                    prop_scale,
                    slot.flipped,
                )
            } else {
                let idx = untargeted_idx;
                untargeted_idx += 1;
                let cx = if slots.len() == 1 {
                    if idx % 2 == 0 {
                        px + 36.0 + ((idx / 2) as f64 * 32.0)
                    } else {
                        px + pw - 36.0 - ((idx / 2) as f64 * 32.0)
                    }
                } else {
                    px + (pw * (idx + 1) as f64) / (untargeted_count + 1) as f64
                };
                let ground_offset = match prop.prop_type {
                    crate::model::PropType::Coffee
                    | crate::model::PropType::Book
                    | crate::model::PropType::Caderno => 10.0,
                    crate::model::PropType::Tray => 6.0,
                    crate::model::PropType::Laptop => 14.0,
                    crate::model::PropType::Erlenmeyer => 15.0,
                    crate::model::PropType::Chalk => 4.0,
                    crate::model::PropType::Stethoscope => 20.0,
                    crate::model::PropType::Microphone => 18.0,
                    crate::model::PropType::Phone => 12.0,
                    crate::model::PropType::Backpack => 18.0,
                    crate::model::PropType::Umbrella => 24.0,
                    crate::model::PropType::Custom(_) => 10.0,
                };
                let cy = floor_y - ground_offset;
                (cx, cy, 0.95, false)
            }
        } else {
            let idx = untargeted_idx;
            untargeted_idx += 1;
            let cx = if slots.len() == 1 {
                if idx % 2 == 0 {
                    px + 36.0 + ((idx / 2) as f64 * 32.0)
                } else {
                    px + pw - 36.0 - ((idx / 2) as f64 * 32.0)
                }
            } else {
                px + (pw * (idx + 1) as f64) / (untargeted_count + 1) as f64
            };
            let ground_offset = match prop.prop_type {
                crate::model::PropType::Coffee
                | crate::model::PropType::Book
                | crate::model::PropType::Caderno => 10.0,
                crate::model::PropType::Tray => 6.0,
                crate::model::PropType::Laptop => 14.0,
                crate::model::PropType::Erlenmeyer => 15.0,
                crate::model::PropType::Chalk => 4.0,
                crate::model::PropType::Stethoscope => 20.0,
                crate::model::PropType::Microphone => 18.0,
                crate::model::PropType::Phone => 12.0,
                crate::model::PropType::Backpack => 18.0,
                crate::model::PropType::Umbrella => 24.0,
                crate::model::PropType::Custom(_) => 10.0,
            };
            let cy = floor_y - ground_offset;
            (cx, cy, 0.95, false)
        };

        out.push_str(&crate::props::render_prop_svg(prop, cx, cy, scale, flipped));
    }

    // 5. Render Visual Effects (Onomatopoeia & Stickers)
    let mut sticker_offset_x = px + pw - 36.0;
    for effect in &panel.effects {
        match effect {
            VisualEffect::Onomatopoeia(text) => {
                render_onomatopoeia_starburst(out, text, px + pw / 2.0, py + 75.0);
            }
            VisualEffect::Sticker(sticker) => {
                render_sticker(out, *sticker, sticker_offset_x, py + 38.0);
                sticker_offset_x -= 30.0;
            }
        }
    }

    // 6. Render Balloons with Comic Chat Anti-Crossing Algorithm
    let num_dialogues = panel.dialogues.len();
    if num_dialogues == 1 {
        let d = &panel.dialogues[0];
        let slot = slots
            .iter()
            .find(|s| s.speaker.eq_ignore_ascii_case(&d.speaker));
        let mouth_target = if let Some(s) = slot {
            s.mouth
        } else {
            Point {
                x: px + 65.0,
                y: py + 180.0,
            }
        };

        let origin = if mouth_target.x < (px + pw / 2.0) {
            Point {
                x: px + 12.0,
                y: py + 14.0,
            }
        } else {
            Point {
                x: px + 40.0,
                y: py + 14.0,
            }
        };

        out.push_str(r##"<g class="balloon-container anti-crossing balloon-left">"##);
        let balloon_svg =
            render_balloon_svg(&d.text, d.balloon_type, origin, mouth_target, pw - 40.0);
        out.push_str(&balloon_svg);
        out.push_str("</g>");
    } else if num_dialogues == 2 {
        // Multi-speaker layout: Comic Chat Rule (No crossing tails)
        let d0 = &panel.dialogues[0];
        let d1 = &panel.dialogues[1];

        let slot0 = slots
            .iter()
            .find(|s| s.speaker.eq_ignore_ascii_case(&d0.speaker));
        let slot1 = slots
            .iter()
            .find(|s| s.speaker.eq_ignore_ascii_case(&d1.speaker));

        let mouth0 = slot0.map(|s| s.mouth).unwrap_or(Point {
            x: px + 50.0,
            y: py + 170.0,
        });
        let mouth1 = slot1.map(|s| s.mouth).unwrap_or(Point {
            x: px + pw - 60.0,
            y: py + 170.0,
        });

        let is_d0_left = mouth0.x <= mouth1.x;

        let max_balloon_w = ((pw - 28.0) / 2.0).clamp(90.0, 190.0);

        let (bw1, _, _) = measure_balloon(&d1.text, max_balloon_w);
        let (bw0, _, _) = measure_balloon(&d0.text, max_balloon_w);

        let (origin0, origin1) = if is_d0_left {
            // First speaker on left (top-left), second on right (top-right)
            (
                Point {
                    x: px + 10.0,
                    y: py + 10.0,
                },
                Point {
                    x: px + pw - bw1 - 10.0,
                    y: py + 12.0,
                },
            )
        } else {
            // First speaker on right (top-right), second on left (top-left)
            (
                Point {
                    x: px + pw - bw0 - 10.0,
                    y: py + 10.0,
                },
                Point {
                    x: px + 10.0,
                    y: py + 12.0,
                },
            )
        };

        // Render first balloon
        out.push_str(r##"<g class="balloon-container anti-crossing balloon-left">"##);
        out.push_str(&render_balloon_svg(
            &d0.text,
            d0.balloon_type,
            origin0,
            mouth0,
            max_balloon_w,
        ));
        out.push_str("</g>");

        // Render second balloon
        out.push_str(r##"<g class="balloon-container anti-crossing balloon-right">"##);
        out.push_str(&render_balloon_svg(
            &d1.text,
            d1.balloon_type,
            origin1,
            mouth1,
            max_balloon_w,
        ));
        out.push_str("</g>");
    } else if num_dialogues == 3 {
        // 3-dialogue layout: 3 side-by-side columns sorted by speaker mouth X (anti-crossing)
        let max_balloon_w = ((pw - 24.0) / 3.0).clamp(80.0, 160.0);

        struct BalloonItem<'a> {
            orig_idx: usize,
            dialogue: &'a DialogueLine,
            mouth: Point,
            bubble_w: f64,
        }

        let mut items: Vec<BalloonItem> = panel
            .dialogues
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let slot = slots
                    .iter()
                    .find(|s| s.speaker.eq_ignore_ascii_case(&d.speaker));
                let mouth = slot.map(|s| s.mouth).unwrap_or(Point {
                    x: px + 40.0 + (i as f64 * (pw - 80.0) / 2.0),
                    y: py + 170.0,
                });
                let (bw, _, _) = measure_balloon(&d.text, max_balloon_w);
                BalloonItem {
                    orig_idx: i,
                    dialogue: d,
                    mouth,
                    bubble_w: bw,
                }
            })
            .collect();

        // Sort items by mouth X so balloon columns match character positions left-to-right (no crossed tails)
        items.sort_by(|a, b| {
            a.mouth
                .x
                .partial_cmp(&b.mouth.x)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let x0 = px + 8.0;
        let x2 = px + pw - items[2].bubble_w - 8.0;
        let ideal_x1 = px + (pw / 2.0) - (items[1].bubble_w / 2.0);
        let x1 = ideal_x1.clamp(
            x0 + items[0].bubble_w + 6.0,
            (x2 - items[1].bubble_w - 6.0).max(x0 + items[0].bubble_w + 6.0),
        );
        let origins_x = [x0, x1, x2];

        for (col_idx, item) in items.iter().enumerate() {
            let origin_x = origins_x[col_idx];

            // Stagger Y slightly based on original dialogue order to indicate temporal precedence
            let origin_y = py + 8.0 + (item.orig_idx as f64 * 6.0);
            let origin = Point {
                x: origin_x,
                y: origin_y,
            };

            out.push_str(&format!(
                r##"<g class="balloon-container anti-crossing balloon-col-{}">"##,
                col_idx
            ));
            out.push_str(&render_balloon_svg(
                &item.dialogue.text.to_uppercase(),
                item.dialogue.balloon_type,
                origin,
                item.mouth,
                max_balloon_w,
            ));
            out.push_str("</g>");
        }
    } else if num_dialogues >= 4 {
        // 4+ dialogues: 2x2 grid layout (take first 4)
        let max_balloon_w = ((pw - 36.0) / 2.0).clamp(90.0, 190.0);

        struct BalloonItem<'a> {
            orig_idx: usize,
            dialogue: &'a DialogueLine,
            mouth: Point,
            bubble_w: f64,
        }

        let items: Vec<BalloonItem> = panel
            .dialogues
            .iter()
            .take(4)
            .enumerate()
            .map(|(i, d)| {
                let slot = slots
                    .iter()
                    .find(|s| s.speaker.eq_ignore_ascii_case(&d.speaker));
                let mouth = slot.map(|s| s.mouth).unwrap_or(Point {
                    x: px + 50.0 + ((i % 2) as f64 * (pw - 100.0)),
                    y: py + 170.0,
                });
                let (bw, _, _) = measure_balloon(&d.text, max_balloon_w);
                BalloonItem {
                    orig_idx: i,
                    dialogue: d,
                    mouth,
                    bubble_w: bw,
                }
            })
            .collect();

        for (i, item) in items.iter().enumerate() {
            let is_left = item.mouth.x <= px + (pw / 2.0);
            let is_top = i < 2;

            let origin_x = if is_left {
                px + 10.0
            } else {
                px + pw - item.bubble_w - 10.0
            };
            let origin_y = if is_top {
                py + 8.0 + ((item.orig_idx % 2) as f64 * 6.0)
            } else {
                py + 68.0 + ((item.orig_idx % 2) as f64 * 6.0)
            };

            let origin = Point {
                x: origin_x,
                y: origin_y,
            };

            out.push_str(&format!(
                r##"<g class="balloon-container anti-crossing balloon-grid-{}">"##,
                i
            ));
            out.push_str(&render_balloon_svg(
                &item.dialogue.text.to_uppercase(),
                item.dialogue.balloon_type,
                origin,
                item.mouth,
                max_balloon_w,
            ));
            out.push_str("</g>");
        }
    }

    out.push_str("</g>");
}

fn render_onomatopoeia_starburst(out: &mut String, text: &str, cx: f64, cy: f64) {
    // Generate 16-point starburst polygon
    let num_points = 16;
    let r_outer = 48.0;
    let r_inner = 28.0;
    let mut points = String::new();

    for i in 0..num_points {
        let angle = std::f64::consts::PI * 2.0 * (i as f64) / (num_points as f64);
        let r = if i % 2 == 0 { r_outer } else { r_inner };
        let x = cx + r * angle.cos();
        let y = cy + r * angle.sin();
        points.push_str(&format!("{:.1},{:.1} ", x, y));
    }

    out.push_str(&format!(
        r##"<polygon points="{}" fill="#ffe600" stroke="#d90429" stroke-width="3" class="onomatopoeia-starburst" />"##,
        points.trim()
    ));

    out.push_str(&format!(
        r##"<text x="{cx:.1}" y="{:.1}" class="sfx-text" transform="rotate(-8 {cx:.1} {cy:.1})">{}</text>"##,
        cy + 8.0,
        escape_xml(text)
    ));
}

fn render_sticker(out: &mut String, sticker: StickerType, sx: f64, sy: f64) {
    match sticker {
        StickerType::Sweat => {
            out.push_str(&format!(
                r##"<g class="sticker-sweat" transform="translate({sx:.1}, {sy:.1})"><path d="M 0 -12 C 4 -6, 8 0, 8 5 C 8 10, 4 14, 0 14 C -4 14, -8 10, -8 5 C -8 0, -4 -6, 0 -12 Z" fill="#00b4d8" stroke="#03045e" stroke-width="1.5" /></g>"##
            ));
        }
        StickerType::Shock => {
            out.push_str(&format!(
                r##"<g class="sticker-shock" transform="translate({sx:.1}, {sy:.1})"><path d="M -4 -12 L 8 -2 L 1 0 L 8 12 L -6 2 L 0 0 Z" fill="#ffb703" stroke="#d00000" stroke-width="1.5" /></g>"##
            ));
        }
        StickerType::Heart => {
            out.push_str(&format!(
                r##"<g class="sticker-heart" transform="translate({sx:.1}, {sy:.1})"><path d="M 0 -4 C 0 -10, -10 -10, -10 -2 C -10 4, 0 12, 0 14 C 0 12, 10 4, 10 -2 C 10 -10, 0 -10, 0 -4 Z" fill="#ff4d6d" stroke="#590d22" stroke-width="1.5" /></g>"##
            ));
        }
        StickerType::Idea => {
            out.push_str(&format!(
                r##"<g class="sticker-idea" transform="translate({sx:.1}, {sy:.1})"><circle cx="0" cy="-2" r="8" fill="#ffd166" stroke="#222" stroke-width="1.5" /><rect x="-4" y="6" width="8" height="4" rx="1" fill="#bbb" stroke="#222" stroke-width="1" /></g>"##
            ));
        }
        StickerType::Question => {
            out.push_str(&format!(
                r##"<g class="sticker-question" transform="translate({sx:.1}, {sy:.1})"><text x="0" y="8" font-family="'Comic Sans MS', sans-serif" font-size="22" font-weight="bold" fill="#7209b7" stroke="#222" stroke-width="1" text-anchor="middle">?</text></g>"##
            ));
        }
    }
}

/// Renderiza uma prancha completa a partir da estrutura MarkdownStrip hermética
pub fn render_markdown_strip_to_svg(strip: &MarkdownStrip) -> String {
    render_markdown_strip_to_svg_in_universe(strip, None)
}

/// Renderiza uma prancha MarkdownStrip vinculada opcionalmente a um UniversePackage fechado (ADR-004/008)
pub fn render_markdown_strip_to_svg_in_universe(
    strip: &MarkdownStrip,
    pkg: Option<&crate::universe::UniversePackage>,
) -> String {
    let panel_w = 420.0;
    let panel_h = 340.0;
    let panel_gap = 14.0;
    let margin = 16.0;

    let has_header = strip.title.is_some() || strip.author.is_some();
    let header_h = if has_header { 44.0 } else { 0.0 };
    let footer_h = if strip.show_footer { 38.0 } else { 0.0 };

    let mut continuity = SceneContinuityTracker::new();
    struct VisualPanel<'a> {
        panel: &'a crate::parser::MarkdownPanel,
        page_idx: usize,
        page: PanelBalloonPage,
    }

    let mut visual_panels: Vec<VisualPanel<'_>> = Vec::new();
    for panel in &strip.panels {
        let mut cast: Vec<String> = Vec::new();
        for d in &panel.dialogues {
            if !cast.contains(&d.speaker) {
                cast.push(d.speaker.clone());
            }
        }
        let backdrop_key = panel.backdrop.as_deref().unwrap_or("default");
        let slots = continuity.assign_slots(backdrop_key, &cast);
        let (_, char_obstacles, speaker_mouths) =
            layout_panel_characters(panel, &cast, 0.0, 0.0, panel_w, pkg);

        let mut caption_obstacles: Vec<Rect> = Vec::new();
        let mut caption_accum_h = 0.0;
        for cap in &panel.captions {
            let cap_w = panel_w;
            let cap_text = cap.text.to_uppercase();
            let lines = crate::typography::wrap_text(&cap_text, (cap_w - 24.0) as f32, 12.0);
            let cap_h = (lines.len() as f64 * 14.0) + 10.0;
            caption_obstacles.push(Rect::new(0.0, caption_accum_h, cap_w, cap_h));
            caption_accum_h += cap_h;
        }

        let turns: Vec<DialogueTurn> = panel
            .dialogues
            .iter()
            .map(|d| {
                let slot = slots
                    .get(&d.speaker)
                    .map(|s| s.as_str())
                    .unwrap_or("center");
                let (sp_x, safe_anchor_y) =
                    if let Some(&(mx, my)) = speaker_mouths.get(&d.speaker.to_lowercase()) {
                        (mx, my)
                    } else {
                        let fallback_x = match panel.camera_plan {
                            CameraPlan::SoloMedium => panel_w - 70.0,
                            _ => match slot {
                                "left" => 80.0,
                                "right" => panel_w - 80.0,
                                _ => panel_w * 0.5,
                            },
                        };
                        let fallback_y = match panel.camera_plan {
                            CameraPlan::Establishing => 135.0,
                            CameraPlan::TwoShot => match slot {
                                "left" => 218.0,
                                _ => 250.0,
                            },
                            CameraPlan::SoloMedium => 160.0,
                            CameraPlan::Closeup => 202.0,
                        };
                        (fallback_x, fallback_y)
                    };
                DialogueTurn {
                    speaker: d.speaker.clone(),
                    speaker_x: sp_x,
                    mouth_y: safe_anchor_y,
                    text: d.text.clone(),
                    balloon_type: d.balloon_type,
                }
            })
            .collect();

        let obstacles = PanelObstacles {
            captions: caption_obstacles,
            characters: char_obstacles,
        };
        let pages = plan_panel_balloon_pages(&turns, panel_w, panel_h, &obstacles);
        for (page_idx, page) in pages.into_iter().enumerate() {
            visual_panels.push(VisualPanel {
                panel,
                page_idx,
                page,
            });
        }
    }

    let n = visual_panels.len().max(1);
    let total_w = (margin * 2.0) + (n as f64 * panel_w) + (((n - 1) as f64) * panel_gap);
    let total_h = margin * 2.0 + header_h + panel_h + footer_h;

    let mut out = String::new();
    out.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{total_w:.1}" height="{total_h:.1}" viewBox="0 0 {total_w:.1} {total_h:.1}">"##
    ));

    out.push_str("<defs><style>");
    out.push_str(&font_face_css());
    out.push_str(
        r##"
      .tubarao_aaamed_noir-silhouette, .arti_sarouel_noir-silhouette, .billi_detailed_ink_noir-silhouette,
      .brisa_villarrenal_noir-silhouette, .garoa_twink_calimed-silhouette, .aly_detailed_v2_noir-silhouette {
        fill: #ffffff; stroke: none;
      }
      .tubarao_aaamed_noir-ink, .arti_sarouel_noir-ink, .billi_detailed_ink_noir-ink,
      .brisa_villarrenal_noir-ink, .garoa_twink_calimed-ink, .aly_detailed_v2_noir-ink {
        fill: #000000; stroke: none;
      }
    "##,
    );
    out.push_str("</style>");
    out.push_str(&build_character_outline_filter(pkg));

    // Clipes para cada painel visual (incluindo quebras automáticas Comic Chat)
    for (idx, vp) in visual_panels.iter().enumerate() {
        let px = margin + (idx as f64 * (panel_w + panel_gap));
        let py = margin + header_h;
        let clip_id = if vp.page_idx == 0 {
            format!("clip-panel-{}", vp.panel.id)
        } else {
            format!("clip-panel-{}-{}", vp.panel.id, vp.page_idx)
        };
        out.push_str(&format!(
            r##"<clipPath id="{clip_id}"><rect x="{px:.1}" y="{py:.1}" width="{panel_w:.1}" height="{panel_h:.1}" /></clipPath>"##,
        ));
    }
    out.push_str("</defs>");

    out.push_str(r##"<rect width="100%" height="100%" fill="#ffffff" />"##);

    // Cabeçalho Editorial
    if has_header {
        let title = strip.title.as_deref().unwrap_or("");
        let author = strip.author.as_deref().unwrap_or("");
        out.push_str(&render_editorial_header_svg(title, author, total_w));
    }

    // Renderização dos Quadros
    for (idx, vp) in visual_panels.iter().enumerate() {
        let panel = vp.panel;
        let px = margin + (idx as f64 * (panel_w + panel_gap));
        let py = margin + header_h;
        let group_id = if vp.page_idx == 0 {
            format!("panel-{}", panel.id)
        } else {
            format!("panel-{}-{}", panel.id, vp.page_idx)
        };
        let clip_id = if vp.page_idx == 0 {
            format!("clip-panel-{}", panel.id)
        } else {
            format!("clip-panel-{}-{}", panel.id, vp.page_idx)
        };

        out.push_str(&format!(r##"<g id="{group_id}">"##));

        // Grupo recortado com cenário e personagens
        out.push_str(&format!(r##"<g clip-path="url(#{clip_id})">"##,));

        // 1. Fundo do painel
        out.push_str(&format!(
            r##"<rect x="{px:.1}" y="{py:.1}" width="{panel_w:.1}" height="{panel_h:.1}" fill="#ffffff" />"##
        ));

        // 2. Cenário do universo fechado (ou legado HU quando sem UniversePackage)
        if let Some(u) = pkg {
            let scenario_id = panel
                .backdrop
                .as_deref()
                .or_else(|| u.manifest.cenarios.keys().next().map(|s| s.as_str()));
            if let Some(sid) = scenario_id {
                if let Ok((sc_svg, sc_w, sc_h)) = u.resolve_scenario_svg(sid) {
                    let sx = (panel_w / sc_w).max(panel_h / sc_h);
                    out.push_str(&format!(
                        r##"<g class="universe-backdrop" transform="translate({:.1}, {:.1}) scale({:.3})">{}</g>"##,
                        px, py, sx, sc_svg
                    ));
                }
            }
        } else {
            let is_hu = panel
                .backdrop
                .as_deref()
                .map(|b| b.contains("hu"))
                .unwrap_or(true);
            if is_hu {
                let hu_ink = extract_hu_backdrop_ink();
                match panel.camera_plan {
                    CameraPlan::Establishing => {
                        out.push_str(&format!(
                            r##"<g class="hu_ink hu_fachada-backdrop" transform="translate({:.1}, {:.1}) scale(0.95)">{}</g>"##,
                            px,
                            py - 20.0,
                            hu_ink
                        ));
                        out.push_str(&format!(
                            r##"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="#000000" stroke-width="2" stroke-dasharray="4,4" opacity="0.4" />"##,
                            px,
                            py + 324.0,
                            px + panel_w,
                            py + 324.0
                        ));
                    }
                    CameraPlan::TwoShot => {
                        out.push_str(&format!(
                            r##"<g class="hu_ink hu_fachada-backdrop" transform="translate({:.1}, {:.1}) scale(1.35)">{}</g>"##,
                            px - 160.0,
                            py - 70.0,
                            hu_ink
                        ));
                    }
                    CameraPlan::SoloMedium => {
                        out.push_str(&format!(
                            r##"<g class="hu_ink hu_fachada-backdrop" transform="translate({:.1}, {:.1}) scale(1.6)">{}</g>"##,
                            px - 290.0,
                            py - 110.0,
                            hu_ink
                        ));
                    }
                    CameraPlan::Closeup => {
                        out.push_str(&format!(
                            r##"<g class="hu_ink hu_fachada-backdrop" transform="translate({:.1}, {:.1}) scale(2.3)">{}</g>"##,
                            px - 480.0,
                            py - 40.0,
                            hu_ink
                        ));
                    }
                }
            }
        }

        // 3. Personagens (Zonas Estritamente Calibradas sem Colisão)
        let mut cast: Vec<String> = Vec::new();
        for d in &panel.dialogues {
            if !cast.contains(&d.speaker) {
                cast.push(d.speaker.clone());
            }
        }
        let (chars_svg, _, _) = layout_panel_characters(panel, &cast, px, py, panel_w, pkg);
        out.push_str(&chars_svg);

        out.push_str("</g>"); // Fecha clip-path

        // Moldura clássica nítida de 2.0px no padrão Comic Chat
        out.push_str(&format!(
            r##"<rect x="{px:.1}" y="{py:.1}" width="{panel_w:.1}" height="{panel_h:.1}" fill="none" stroke="#000000" stroke-width="2.0" />"##
        ));

        // 4. Captions apenas na primeira página do quadro
        if vp.page_idx == 0 {
            let mut caption_accum_h = 0.0;
            for cap in &panel.captions {
                let cap_w = panel_w;
                let cap_text = cap.text.to_uppercase();
                let lines = crate::typography::wrap_text(&cap_text, (cap_w - 24.0) as f32, 12.0);
                let cap_h = (lines.len() as f64 * 14.0) + 10.0;
                let cap_y = py + caption_accum_h;

                out.push_str(&format!(
                    r##"<rect x="{px:.1}" y="{cap_y:.1}" width="{cap_w:.1}" height="{cap_h:.1}" fill="#ffffff" stroke="#000000" stroke-width="2.0" />"##
                ));

                let text_y = cap_y + 16.0;
                out.push_str(&format!(
                    r##"<text x="{:.1}" y="{:.1}" font-family="'Comic Relief', 'Comic Sans MS', sans-serif" font-size="12" font-weight="bold" fill="#000000">"##,
                    px + 14.0,
                    text_y
                ));
                for (l_idx, line) in lines.iter().enumerate() {
                    if l_idx == 0 {
                        out.push_str(&escape_xml(line));
                    } else {
                        out.push_str(&format!(
                            r##"<tspan x="{:.1}" dy="14">{}</tspan>"##,
                            px + 14.0,
                            escape_xml(line)
                        ));
                    }
                }
                out.push_str("</text>");
                caption_accum_h += cap_h;
            }
        }

        // 5. Balões já planejados pelo algoritmo SIGGRAPH '96
        for b in &vp.page.layout.balloons {
            let abs_origin = Point {
                x: px + b.x,
                y: py + b.y,
            };
            let abs_target = Point {
                x: px + b.tail.tip_x,
                y: py + b.tail.tip_y,
            };
            let abs_tail = Some(BalloonTail {
                tip_x: px + b.tail.tip_x,
                tip_y: py + b.tail.tip_y,
                base_x: px + b.tail.base_x,
                base_w: b.tail.base_w,
            });
            let balloon_svg = render_rectangular_balloon_svg_with_tail(
                &b.text.to_uppercase(),
                b.balloon_type,
                abs_origin,
                abs_tail,
                abs_target,
                b.w,
            );
            out.push_str(&balloon_svg);
        }

        out.push_str("</g>");
    }

    // Rodapé Editorial
    if strip.show_footer {
        let footer_y = total_h - margin - 22.0;
        out.push_str(&render_editorial_footer_svg(total_w, footer_y));
    }

    out.push_str("</svg>");
    out
}

fn build_character_outline_filter(pkg: Option<&crate::universe::UniversePackage>) -> String {
    let Some(u) = pkg else {
        return String::new();
    };
    let Some(px) = u.manifest.estilo.borda_personagem_px else {
        return String::new();
    };
    if px <= 0.0 {
        return String::new();
    }
    let color = u
        .manifest
        .estilo
        .borda_personagem_cor
        .as_deref()
        .unwrap_or("#ffffff");
    format!(
        r##"<filter id="universe-char-outline" x="-15%" y="-15%" width="130%" height="130%"><feMorphology in="SourceAlpha" result="DILATED" operator="dilate" radius="{px:.2}" /><feFlood flood-color="{color}" flood-opacity="1" result="HALO_COLOR" /><feComposite in="HALO_COLOR" in2="DILATED" operator="in" result="HALO" /><feMerge><feMergeNode in="HALO" /><feMergeNode in="SourceGraphic" /></feMerge></filter>"##,
        px = px,
        color = escape_xml(color),
    )
}

fn push_character_group(
    out: &mut String,
    c_x: f64,
    c_y: f64,
    scale: f64,
    inner_svg: &str,
    pkg: Option<&crate::universe::UniversePackage>,
) {
    let has_outline = pkg
        .and_then(|u| u.manifest.estilo.borda_personagem_px)
        .is_some_and(|px| px > 0.0);
    if has_outline {
        out.push_str(&format!(
            r##"<g filter="url(#universe-char-outline)"><g transform="translate({:.1}, {:.1}) scale({scale})">{}</g></g>"##,
            c_x, c_y, inner_svg
        ));
    } else {
        out.push_str(&format!(
            r##"<g transform="translate({:.1}, {:.1}) scale({scale})">{}</g>"##,
            c_x, c_y, inner_svg
        ));
    }
}

/// Computes `(effective_scale, top_y)` following Comic Chat's `panel.cpp` rule:
/// full-body sprites (`ah >= 280`) expand downward past the panel floor during zoom-in,
/// whereas short bust sprites (`ah < 280`) stay anchored on the visible floor (`py + 334`)
/// and cap zoom so their heads are never pushed below the bottom frame.
/// Computes `(effective_scale, top_y)` following Comic Chat's `panel.cpp` / `avatar.cpp`:
/// all full-body characters normalize to the same base height (`175px = panel_h / 2`),
/// and zoom-in plans keep `top_y` anchored so the head and neck stay above the bottom edge.
fn compute_character_placement(
    ah: f64,
    py: f64,
    target_scale: f64,
    zoom_top_y_offset: f64,
    max_bust_h: f64,
) -> (f64, f64) {
    if ah < 280.0 {
        let bust_scale = target_scale.max(0.72).min(max_bust_h / ah.max(1.0));
        (bust_scale, py + 350.0 - ah * bust_scale)
    } else {
        // Normalize against canonical 420px character height so Armando/Waf/Lynnea match height.
        let zoom_factor = (target_scale / 0.42).max(1.0);
        let norm_scale = (175.0 * zoom_factor) / ah.max(1.0);
        (norm_scale, py + zoom_top_y_offset)
    }
}

fn resolve_panel_character(
    name: &str,
    pkg: Option<&crate::universe::UniversePackage>,
) -> Option<(String, f64, f64, f64, f64)> {
    if let Some(u) = pkg {
        u.resolve_character_svg(name).ok().flatten().map(|s| {
            (
                s.inner_svg,
                s.width,
                s.height,
                s.mouth_x_ratio,
                s.mouth_y_ratio,
            )
        })
    } else {
        get_character_asset(name).map(|a| {
            (
                a.inner_svg.to_string(),
                a.width,
                a.height,
                a.mouth_x_ratio,
                a.mouth_y_ratio,
            )
        })
    }
}

fn layout_panel_characters(
    panel: &crate::parser::MarkdownPanel,
    cast: &[String],
    px: f64,
    py: f64,
    panel_w: f64,
    pkg: Option<&crate::universe::UniversePackage>,
) -> (
    String,
    Vec<Rect>,
    std::collections::HashMap<String, (f64, f64)>,
) {
    let mut out = String::new();
    let mut char_obstacles: Vec<Rect> = Vec::new();
    let mut speaker_mouths: std::collections::HashMap<String, (f64, f64)> =
        std::collections::HashMap::new();

    match panel.camera_plan {
        CameraPlan::Establishing => {
            let base_h = 175.0;
            let ground_y = py + 334.0;
            let default_humans: Vec<String> = if let Some(u) = pkg {
                u.manifest.personagens.keys().take(4).cloned().collect()
            } else {
                vec!["Arti".to_string(), "Billi".to_string(), "Aly".to_string()]
            };
            let active_cast: &[String] = if cast.is_empty() {
                &default_humans
            } else {
                &cast[..cast.len().min(5)]
            };
            let count = active_cast.len().max(1);
            let span = panel_w - 60.0;

            for (c_idx, char_name) in active_cast.iter().enumerate() {
                if let Some((inner_svg, aw, ah, mx_r, my_r)) =
                    resolve_panel_character(char_name, pkg)
                {
                    let scale = if ah >= 280.0 {
                        base_h / ah.max(1.0)
                    } else {
                        0.42
                    };
                    let center_x = px + 30.0 + span * ((c_idx as f64 + 0.5) / (count as f64));
                    let c_x = (center_x - aw * scale * 0.5)
                        .clamp(px + 8.0, px + panel_w - aw * scale - 8.0);
                    let c_y = ground_y - (ah * scale);
                    char_obstacles.push(Rect::new(c_x - px, c_y - py, aw * scale, ah * scale));
                    speaker_mouths.insert(
                        char_name.to_lowercase(),
                        (
                            (c_x - px) + aw * scale * mx_r,
                            (c_y - py) + (ah * scale * my_r).max(6.0),
                        ),
                    );
                    push_character_group(&mut out, c_x, c_y, scale, &inner_svg, pkg);
                }
            }
        }
        CameraPlan::TwoShot => {
            let left_speaker = cast.first().map(|s| s.as_str()).unwrap_or("Maresia");
            let right_speaker = cast.get(1).map(|s| s.as_str()).unwrap_or("Brisa");
            let scale_left = if left_speaker.eq_ignore_ascii_case("Maresia") {
                0.46
            } else {
                0.52
            };
            let scale_right = if right_speaker.eq_ignore_ascii_case("Maresia") {
                0.46
            } else {
                0.52
            };
            let zoom_top_offset = 168.0;

            if let Some((inner_svg, aw, ah, mx_r, my_r)) =
                resolve_panel_character(left_speaker, pkg)
            {
                let (eff_scale, c_y) =
                    compute_character_placement(ah, py, scale_left * 1.15, zoom_top_offset, 135.0);
                let c_x = px + 10.0;
                char_obstacles.push(Rect::new(
                    c_x - px,
                    c_y - py,
                    aw * eff_scale,
                    ah * eff_scale,
                ));
                speaker_mouths.insert(
                    left_speaker.to_lowercase(),
                    (
                        (c_x - px) + aw * eff_scale * mx_r,
                        (c_y - py) + (ah * eff_scale * my_r).max(6.0),
                    ),
                );
                push_character_group(&mut out, c_x, c_y, eff_scale, &inner_svg, pkg);
            }

            if let Some((inner_svg, aw, ah, mx_r, my_r)) =
                resolve_panel_character(right_speaker, pkg)
            {
                let (eff_scale, c_y) =
                    compute_character_placement(ah, py, scale_right * 1.15, zoom_top_offset, 135.0);
                let c_x = px + panel_w - (aw * eff_scale) - 10.0;
                char_obstacles.push(Rect::new(
                    c_x - px,
                    c_y - py,
                    aw * eff_scale,
                    ah * eff_scale,
                ));
                speaker_mouths.insert(
                    right_speaker.to_lowercase(),
                    (
                        (c_x - px) + aw * eff_scale * mx_r,
                        (c_y - py) + (ah * eff_scale * my_r).max(6.0),
                    ),
                );
                push_character_group(&mut out, c_x, c_y, eff_scale, &inner_svg, pkg);
            }
        }
        CameraPlan::SoloMedium => {
            let scale = 0.72;
            let zoom_top_offset = 155.0;
            let solo_speaker = cast.first().map(|s| s.as_str()).unwrap_or("Neblina");
            if let Some((inner_svg, aw, ah, mx_r, my_r)) =
                resolve_panel_character(solo_speaker, pkg)
            {
                let (eff_scale, c_y) =
                    compute_character_placement(ah, py, scale, zoom_top_offset, 165.0);
                let c_x = px + panel_w - (aw * eff_scale) - 15.0;
                char_obstacles.push(Rect::new(
                    c_x - px,
                    c_y - py,
                    aw * eff_scale,
                    ah * eff_scale,
                ));
                speaker_mouths.insert(
                    solo_speaker.to_lowercase(),
                    (
                        (c_x - px) + aw * eff_scale * mx_r,
                        (c_y - py) + (ah * eff_scale * my_r).max(6.0),
                    ),
                );
                push_character_group(&mut out, c_x, c_y, eff_scale, &inner_svg, pkg);
            }
        }
        CameraPlan::Closeup => {
            let scale = 0.90;
            let zoom_top_offset = 148.0;
            let closeup_speaker = cast.first().map(|s| s.as_str()).unwrap_or("Billi");
            if let Some((inner_svg, aw, ah, mx_r, my_r)) =
                resolve_panel_character(closeup_speaker, pkg)
            {
                let (eff_scale, c_y) =
                    compute_character_placement(ah, py, scale, zoom_top_offset, 195.0);
                let c_x = px + (panel_w - aw * eff_scale) * 0.5;
                char_obstacles.push(Rect::new(
                    c_x - px,
                    (c_y - py + 55.0).max(0.0),
                    aw * eff_scale,
                    (ah * eff_scale - 55.0).max(10.0),
                ));
                speaker_mouths.insert(
                    closeup_speaker.to_lowercase(),
                    (
                        (c_x - px) + aw * eff_scale * mx_r,
                        (c_y - py + ah * eff_scale * my_r).max(10.0),
                    ),
                );
                push_character_group(&mut out, c_x, c_y, eff_scale, &inner_svg, pkg);
            }
        }
    }

    (out, char_obstacles, speaker_mouths)
}
