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
    Effect::named(style.motion, style.motion_seconds, style.motion_intensity)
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
    TextStyle {
        content,
        font_family: style.font_family.to_owned(),
        font_size: style.font_size(size_row),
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
        size: style.font_size(size_row) as f32,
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
