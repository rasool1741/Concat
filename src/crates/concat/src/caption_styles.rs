// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer and Concat contributors

//! The bridge between the independent caption-style engine
//! (`concat-caption-styles`) and the editor.
//!
//! The engine knows only plain data: a [`Style`] says which face, colours,
//! plate, motion, word light and placement belong together. This module is
//! the one place that turns that data into what the rest of Concat already
//! understands - a `TextStyle` for the title engine, a `caption_fx::Effect`
//! for the entrance keys, a [`Lighting`] for the highlight lane, and the
//! preview rows the gallery's live cards draw.

use std::rc::Rc;

use concat_caption_styles::Style;
use concat_project::caption_fx::{self, Effect};
use concat_project::model::TextStyle;
use slint::{Color, SharedString, VecModel};

use crate::format::colour_of;
use crate::i18n::t;

/// Where a caption sits, by the sheet's placement row: a frame-height
/// fraction from the centre, positive down. Bottom, centre, top. A style
/// names its row; the sheet's row starts there and can still move it.
pub const OFFSETS: [f64; 3] = [0.35, 0.0, -0.35];

/// What a style lights: the spoken word's colour, or the rainbow's in turn,
/// and the colour the longest word of each caption is kept in.
#[derive(Default)]
pub struct Lighting {
    pub colour: Option<String>,
    pub rainbow: bool,
    pub keywords: Option<String>,
}

/// The style's word lighting, as the highlight lane takes it.
pub fn lighting(style: &Style) -> Lighting {
    Lighting {
        colour: style.active.map(str::to_owned),
        rainbow: style.rainbow,
        keywords: style.keyword.map(str::to_owned),
    }
}

/// The style's name in the interface's language. Each key is spelled out
/// where it is used: `scripts/locales.py` finds the strings the source
/// asks for by reading the source itself.
pub fn style_name(style: &Style) -> SharedString {
    match style.id {
        "sahar" => t("captions.style.sahar"),
        "pars" => t("captions.style.pars"),
        "homa" => t("captions.style.homa"),
        "laleh" => t("captions.style.laleh"),
        "kashi" => t("captions.style.kashi"),
        "hormozi" => t("captions.style.hormozi"),
        "reels" => t("captions.style.reels"),
        "tiktok" => t("captions.style.tiktok"),
        "beast" => t("captions.style.beast"),
        "karaoke" => t("captions.style.karaoke"),
        "rainbow" => t("captions.style.rainbow"),
        "spotlight" => t("captions.style.spotlight"),
        "minimal" => t("captions.style.minimal"),
        "glass" => t("captions.style.glass"),
        "neon" => t("captions.style.neon"),
        "ocean" => t("captions.style.ocean"),
        "bounce" => t("captions.style.bounce"),
        "elastic" => t("captions.style.elastic"),
        "glitch" => t("captions.style.glitch"),
        "gold" => t("captions.style.gold"),
        "film" => t("captions.style.film"),
        "royal" => t("captions.style.royal"),
        "lesson" => t("captions.style.lesson"),
        "keyterm" => t("captions.style.keyterm"),
        "news" => t("captions.style.news"),
        "ts-ada" => t("captions.style.tsAda"),
        "ts-anya" => t("captions.style.tsAnya"),
        "ts-apollo" => t("captions.style.tsApollo"),
        "ts-aris" => t("captions.style.tsAris"),
        "ts-bean" => t("captions.style.tsBean"),
        "ts-boba" => t("captions.style.tsBoba"),
        "ts-cleo" => t("captions.style.tsCleo"),
        "ts-cora" => t("captions.style.tsCora"),
        "ts-dot" => t("captions.style.tsDot"),
        "ts-edie" => t("captions.style.tsEdie"),
        "ts-elio" => t("captions.style.tsElio"),
        "ts-enzo" => t("captions.style.tsEnzo"),
        "ts-ezra" => t("captions.style.tsEzra"),
        "ts-freya" => t("captions.style.tsFreya"),
        "ts-hugo" => t("captions.style.tsHugo"),
        "ts-iris" => t("captions.style.tsIris"),
        "ts-ivo" => t("captions.style.tsIvo"),
        "ts-ivy" => t("captions.style.tsIvy"),
        "ts-juno" => t("captions.style.tsJuno"),
        "ts-kel" => t("captions.style.tsKel"),
        "ts-lena" => t("captions.style.tsLena"),
        "ts-levi" => t("captions.style.tsLevi"),
        "ts-lewis" => t("captions.style.tsLewis"),
        "ts-loki" => t("captions.style.tsLoki"),
        "ts-luca" => t("captions.style.tsLuca"),
        "ts-luna" => t("captions.style.tsLuna"),
        "ts-lyra" => t("captions.style.tsLyra"),
        "ts-maren" => t("captions.style.tsMaren"),
        "ts-margo" => t("captions.style.tsMargo"),
        "ts-milo" => t("captions.style.tsMilo"),
        "ts-mira" => t("captions.style.tsMira"),
        "ts-miso" => t("captions.style.tsMiso"),
        "ts-naya" => t("captions.style.tsNaya"),
        "ts-nina" => t("captions.style.tsNina"),
        "ts-noor" => t("captions.style.tsNoor"),
        "ts-nova" => t("captions.style.tsNova"),
        "ts-nyx" => t("captions.style.tsNyx"),
        "ts-otto" => t("captions.style.tsOtto"),
        "ts-pastor" => t("captions.style.tsPastor"),
        "ts-pepper" => t("captions.style.tsPepper"),
        "ts-pico" => t("captions.style.tsPico"),
        "ts-pippa" => t("captions.style.tsPippa"),
        "ts-remi" => t("captions.style.tsRemi"),
        "ts-ren" => t("captions.style.tsRen"),
        "ts-rhea" => t("captions.style.tsRhea"),
        "ts-sara" => t("captions.style.tsSara"),
        "ts-selene" => t("captions.style.tsSelene"),
        "ts-sol" => t("captions.style.tsSol"),
        "ts-suki" => t("captions.style.tsSuki"),
        "ts-tala" => t("captions.style.tsTala"),
        "ts-theo" => t("captions.style.tsTheo"),
        "ts-tito" => t("captions.style.tsTito"),
        "ts-vera" => t("captions.style.tsVera"),
        "ts-vida" => t("captions.style.tsVida"),
        "ts-yuki" => t("captions.style.tsYuki"),
        "ts-ziggy" => t("captions.style.tsZiggy"),
        "sub-bounce" => t("captions.style.subBounce"),
        "sub-colorful" => t("captions.style.subColorful"),
        "sub-explosive" => t("captions.style.subExplosive"),
        "sub-fade" => t("captions.style.subFade"),
        "sub-fire" => t("captions.style.subFire"),
        "sub-glitch" => t("captions.style.subGlitch"),
        "sub-glowing" => t("captions.style.subGlowing"),
        "sub-lightning" => t("captions.style.subLightning"),
        "sub-neon" => t("captions.style.subNeon"),
        "sub-rotating" => t("captions.style.subRotating"),
        "sub-shake" => t("captions.style.subShake"),
        "sub-three-dish" => t("captions.style.subThreeDish"),
        "sub-tilt-shift" => t("captions.style.subTiltShift"),
        "sub-typewriter" => t("captions.style.subTypewriter"),
        "sub-waving" => t("captions.style.subWaving"),
        "sub-zoom" => t("captions.style.subZoom"),
        "th-pop" => t("captions.style.thPop"),
        "th-karaoke" => t("captions.style.thKaraoke"),
        "th-kinetic-01" => t("captions.style.thKinetic01"),
        "th-kinetic-02" => t("captions.style.thKinetic02"),
        "th-hustle" => t("captions.style.thHustle"),
        "th-grape" => t("captions.style.thGrape"),
        "th-beast" => t("captions.style.thBeast"),
        "th-poppin" => t("captions.style.thPoppin"),
        "th-aarit" => t("captions.style.thAarit"),
        "th-soft-ai" => t("captions.style.thSoftAi"),
        "th-gaming-stream" => t("captions.style.thGamingStream"),
        "th-simple-one-word" => t("captions.style.thSimpleOneWord"),
        "th-podcast" => t("captions.style.thPodcast"),
        "kit-karaoke-fill" => t("captions.style.kitKaraokeFill"),
        "kit-kinetic-slam" => t("captions.style.kitKineticSlam"),
        "kit-pill-karaoke" => t("captions.style.kitPillKaraoke"),
        "kit-weight-shift" => t("captions.style.kitWeightShift"),
        "kit-neon-glow" => t("captions.style.kitNeonGlow"),
        "kit-editorial-emphasis" => t("captions.style.kitEditorialEmphasis"),
        "kit-pop-highlight" => t("captions.style.kitPopHighlight"),
        "kit-highlight-box" => t("captions.style.kitHighlightBox"),
        "kit-bounce-kit" => t("captions.style.kitBounceKit"),
        "kit-one-word" => t("captions.style.kitOneWord"),
        "kit-pop-in" => t("captions.style.kitPopIn"),
        "cap-word-highlight" => t("captions.style.capWordHighlight"),
        "cap-karaoke" => t("captions.style.capKaraoke"),
        "cap-typewriter" => t("captions.style.capTypewriter"),
        "cap-bounce" => t("captions.style.capBounce"),
        "cap-wave" => t("captions.style.capWave"),
        "cap-glow" => t("captions.style.capGlow"),
        "cap-typewriter-erase" => t("captions.style.capTypewriterErase"),
        "cap-pill" => t("captions.style.capPill"),
        "cap-flicker" => t("captions.style.capFlicker"),
        "cap-highlighter" => t("captions.style.capHighlighter"),
        "cap-blur" => t("captions.style.capBlur"),
        "cap-rainbow" => t("captions.style.capRainbow"),
        "cap-scale" => t("captions.style.capScale"),
        "cap-spotlight" => t("captions.style.capSpotlight"),
        _ => return SharedString::from(style.id),
    }
    .into()
}

/// The interface's name for a shelf of styles. Spelled out in `t` calls so
/// the locale inventory sees each key.
pub fn category_label(category: concat_caption_styles::Category) -> SharedString {
    use concat_caption_styles::Category;
    match category {
        Category::Persian => t("captions.catPersian"),
        Category::Social => t("captions.catSocial"),
        Category::Word => t("captions.catWord"),
        Category::Modern => t("captions.catModern"),
        Category::Motion => t("captions.catMotion"),
        Category::Cinematic => t("captions.catCinematic"),
        Category::Educational => t("captions.catEducational"),
    }
    .into()
}

/// The entrance motion the style carries, its time and strength included.
pub fn effect(style: &Style) -> Effect {
    effect_named(style, style.motion)
}

/// The exit motion the style carries by default.
pub fn exit_effect(style: &Style) -> Effect {
    effect_named(style, style.exit_motion)
}

/// One of [`concat_caption_styles::MOTIONS`] at this style's own speed and
/// strength: what the sheet's entrance and exit buttons hand back.
pub fn effect_named(style: &Style, name: &str) -> Effect {
    Effect::named(name, style.motion_seconds, style.motion_intensity)
}

/// The picker row of a motion name, or 0 (`none`) when unknown.
pub fn motion_index(name: &str) -> usize {
    concat_caption_styles::MOTIONS
        .iter()
        .position(|candidate| *candidate == name)
        .unwrap_or(0)
}

/// The motion name at a picker row, clamped to the list.
pub fn motion_name(row: usize) -> &'static str {
    concat_caption_styles::MOTIONS[row.min(concat_caption_styles::MOTIONS.len() - 1)]
}

/// The style's motion as the preview card's code: 0 none, 1 fade, 2 pop,
/// 3 slide up, 4 scale, 5 bounce, 6 elastic, 7 glitch, 8 from the right,
/// 9 from the left.
pub fn motion_code(name: &str) -> i32 {
    match name {
        "fade" => 1,
        "pop" => 2,
        "slide" => 3,
        "scale" => 4,
        "bounce" => 5,
        "elastic" => 6,
        "glitch" => 7,
        "slide-left" => 8,
        "slide-right" => 9,
        _ => 0,
    }
}

/// The title style a caption is drawn in. `size_row` is the sheet's Small /
/// Medium / Large row, which only scales the size the style was drawn at.
/// Captions hug their plate instead of taking a fixed box, so the width and
/// height limits stay zero (the words are wrapped when they are cut).
pub fn text_style(style: &Style, content: String, size_row: usize) -> TextStyle {
    text_style_at(style, content, style.font_size(size_row))
}

/// The title style at an explicit cap height as a fraction of frame height:
/// what the sheet's numeric size field writes, independent of Small / Medium /
/// Large. `font_size` is clamped to the title engine's usable range.
pub fn text_style_at(style: &Style, content: String, font_size: f64) -> TextStyle {
    TextStyle {
        content,
        font_family: style.font_family.to_owned(),
        font_size: font_size.clamp(0.01, 0.5),
        font_weight: style.font_weight,
        italic: style.italic,
        color: style.colour.to_owned(),
        stroke_width: style.stroke_width,
        stroke_color: style.stroke_colour.to_owned(),
        shadow: style.shadow,
        background: style.plate.to_owned(),
        background_radius: style.plate_radius,
        background_padding_x: style.pad_x,
        background_padding_y: style.pad_y,
        line_height: style.line_height,
        tracking: style.tracking,
        ..TextStyle::default()
    }
}

/// The sentence the preview plays: what was typed, or the style's own
/// sample when the field is empty.
pub fn sample(style: &Style, typed: &str) -> String {
    let typed = typed.trim();
    if typed.is_empty() {
        style.sample.to_owned()
    } else {
        typed.to_owned()
    }
}

/// Where the style's placement row puts a caption, as a frame-height
/// fraction from the centre.
pub fn offset_y(placement: usize) -> f64 {
    OFFSETS[placement.min(OFFSETS.len() - 1)]
}

/// The preview card's rows for one style: the sample in visual order, the
/// face and paint, the plate, the motion code and the word light.
pub fn preview(
    style: &Style,
    placement: usize,
    size_row: usize,
    typed_sample: &str,
    slot: i32,
) -> crate::ui::CaptionStylePreview {
    preview_at(style, placement, style.font_size(size_row), typed_sample, slot)
}

/// The same preview card at an explicit cap height, so typing a number in
/// the sheet's size field moves the live card too.
pub fn preview_at(
    style: &Style,
    placement: usize,
    font_size: f64,
    typed_sample: &str,
    slot: i32,
) -> crate::ui::CaptionStylePreview {
    let sentence = sample(style, typed_sample);
    let rtl = caption_fx::is_rtl(&sentence);
    let reading: Vec<&str> = sentence.split_whitespace().collect();
    // The longest word of five letters or more, the first of a tie, is the
    // keyword the highlight lane keeps lit; its index is in reading order.
    let keyword = reading
        .iter()
        .enumerate()
        .filter(|(_, word)| word.chars().count() >= 5)
        .max_by_key(|(index, word)| (word.chars().count(), std::cmp::Reverse(*index)))
        .map(|(index, _)| index);
    let mut words: Vec<SharedString> = reading
        .iter()
        .map(|word| SharedString::from(*word))
        .collect();
    if rtl {
        words.reverse();
    }
    // Kept in reading order: the card numbers its words the same way, so
    // the keyword is the same word whichever way the sentence is written.
    let keyword_index = keyword.map_or(-1, |index| index as i32);
    let clear = Color::from_argb_u8(0, 0, 0, 0);
    crate::ui::CaptionStylePreview {
        id: style.id.into(),
        name: style_name(style),
        category: style.category.id().into(),
        sample: sentence.as_str().into(),
        words: Rc::new(VecModel::from(words)).into(),
        rtl,
        font: style.font_family.into(),
        weight: style.font_weight.round() as i32,
        italic: style.italic,
        colour: colour_of(style.colour),
        stroke_colour: colour_of(style.stroke_colour),
        stroke: style.stroke_width as f32,
        shadow: style.shadow,
        plate: if style.plate.is_empty() {
            clear
        } else {
            colour_of(style.plate)
        },
        plate_radius: style.plate_radius as f32,
        pad_x: style.pad_x as f32,
        pad_y: style.pad_y as f32,
        size: font_size.clamp(0.01, 0.5) as f32,
        tracking: style.tracking as f32,
        motion: motion_code(style.motion),
        seconds: style.motion_seconds as f32,
        intensity: style.motion_intensity as f32,
        lit: style.active.is_some() || style.rainbow,
        lit_colour: style.active.map(colour_of).unwrap_or(clear),
        rainbow: style.rainbow,
        has_keyword: style.keyword.is_some(),
        keyword_colour: style.keyword.map(colour_of).unwrap_or(clear),
        keyword_index,
        placement: placement.min(OFFSETS.len() - 1) as i32,
        slot,
    }
}
