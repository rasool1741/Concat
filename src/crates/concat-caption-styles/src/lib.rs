// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer and Concat contributors

//! Concat's caption-style engine.
//!
//! A caption style is one complete look, not a pile of dials. Everything
//! that makes a caption read the way it does lives in one [`Style`]: the
//! face and its weight, size, colour, outline, shadow and plate; the
//! entrance motion with its own time and strength; the way the spoken word
//! (and the keyword) is lit; where on the frame the lines sit; and a sample
//! sentence in the script the style was drawn for. Picking a style in the
//! gallery therefore picks all of that at once.
//!
//! The engine is deliberately free of the editor's types: it is plain data
//! and plain functions, so it can be read, tested and reused without the
//! timeline, the renderer or the window. `concat` maps a [`Style`] onto a
//! `TextStyle`, a `caption_fx::Effect` and the word-lighting layer.
//!
//! Strings that are colours are CSS hex (`#rrggbb`, or `#rrggbbaa` where the
//! alpha matters). Sizes and distances are fractions of the frame's height
//! or width, the unit the title engine uses, so a look composed against one
//! frame lands the same on every other.

/// The shelves the gallery can narrow its list to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Persian,
    Social,
    Word,
    Modern,
    Motion,
    Cinematic,
    Educational,
}

impl Category {
    /// Every shelf, in the order the gallery's filter shows them.
    pub const ALL: [Category; 7] = [
        Category::Persian,
        Category::Social,
        Category::Word,
        Category::Modern,
        Category::Motion,
        Category::Cinematic,
        Category::Educational,
    ];

    /// The interface string naming the shelf.
    pub fn label_key(self) -> &'static str {
        match self {
            Category::Persian => "captions.catPersian",
            Category::Social => "captions.catSocial",
            Category::Word => "captions.catWord",
            Category::Modern => "captions.catModern",
            Category::Motion => "captions.catMotion",
            Category::Cinematic => "captions.catCinematic",
            Category::Educational => "captions.catEducational",
        }
    }

    /// The shelf as a short stable identifier, for preferences and logs.
    pub fn id(self) -> &'static str {
        match self {
            Category::Persian => "persian",
            Category::Social => "social",
            Category::Word => "word",
            Category::Modern => "modern",
            Category::Motion => "motion",
            Category::Cinematic => "cinematic",
            Category::Educational => "educational",
        }
    }

    /// The shelf a stored identifier names.
    pub fn named(id: &str) -> Option<Category> {
        Self::ALL.into_iter().find(|category| category.id() == id)
    }
}

/// How much the sheet's Small / Medium / Large size row scales a style's own
/// size. The style carries the size it was drawn for; the row only makes the
/// same look smaller or larger.
pub const SIZE_SCALES: [f64; 3] = [0.85, 1.0, 1.2];

/// Where a style puts its lines, by the sheet's placement row: bottom,
/// centre, top. A style that is drawn for the middle of the frame says so,
/// and the sheet's row starts there when the style is picked.
pub const PLACEMENTS: usize = 3;

/// Every motion the engine can ask for, by the name the renderer reads
/// (`Effect::named`): none, fade, pop, slide (from below), scale, bounce,
/// elastic, glitch, slide-left (from the right), slide-right (from the left).
pub const MOTIONS: [&str; 10] = [
    "none",
    "fade",
    "pop",
    "slide",
    "scale",
    "bounce",
    "elastic",
    "glitch",
    "slide-left",
    "slide-right",
];

/// One complete caption look.
///
/// The fields are grouped by what they do, in the order a caption is drawn:
/// the face, the paint, the plate, the motion, the word light and the
/// placement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    /// Stable identifier, used in preferences and by [`find`].
    pub id: &'static str,
    /// The shelf it sits on.
    pub category: Category,

    // The face.
    /// The family as the bundled text engine knows it.
    pub font_family: &'static str,
    /// CSS-scale weight.
    pub font_weight: f64,
    pub italic: bool,
    /// Cap height as a fraction of frame height, at the Medium size row.
    pub size: f64,
    pub line_height: f64,
    /// Extra letter spacing as a fraction of frame height.
    pub tracking: f64,

    // The paint.
    pub colour: &'static str,
    /// Outline thickness as a fraction of frame height; zero for none.
    pub stroke_width: f64,
    pub stroke_colour: &'static str,
    pub shadow: bool,

    // The plate.
    /// `#rrggbb[aa]`; empty when the words sit straight on the picture.
    pub plate: &'static str,
    /// Corner radius as a fraction of frame height.
    pub plate_radius: f64,
    /// Air left and right of the words, as a fraction of frame height.
    pub pad_x: f64,
    /// Air above and below them.
    pub pad_y: f64,

    // The motion.
    /// One of [`MOTIONS`].
    pub motion: &'static str,
    pub motion_seconds: f64,
    pub motion_intensity: f64,

    // The word light.
    /// The spoken word's colour, when it is lit at all.
    pub active: Option<&'static str>,
    /// Each spoken word takes the next colour of the rainbow instead.
    pub rainbow: bool,
    /// The longest word of the line, kept lit for the whole caption.
    pub keyword: Option<&'static str>,

    // The placement.
    /// 0 bottom, 1 centre, 2 top; seeds the sheet's placement row.
    pub placement: usize,

    /// A short sentence in the script the style is drawn for; the sheet's
    /// preview starts from it.
    pub sample: &'static str,
}

impl Style {
    /// The style's cap height on the sheet's size row: its own size, scaled
    /// by Small / Medium / Large.
    pub fn font_size(&self, size_row: usize) -> f64 {
        self.size * SIZE_SCALES[size_row.min(SIZE_SCALES.len() - 1)]
    }

    /// Whether the word-light layer has anything to do at all.
    pub fn lights_words(&self) -> bool {
        self.active.is_some() || self.rainbow || self.keyword.is_some()
    }
}

/// Every built-in caption style, shelf by shelf. The first one is the
/// default a fresh install starts in.
pub const STYLES: &[Style] = &[
    // ---------------------------------------------------------------- Persian
    Style {
        id: "sahar",
        category: Category::Persian,
        font_family: "Noto Sans Arabic UI",
        font_weight: 700.0,
        italic: false,
        size: 0.055,
        line_height: 1.35,
        tracking: 0.0,
        colour: "#ffffff",
        stroke_width: 0.006,
        stroke_colour: "#000000",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "fade",
        motion_seconds: 0.25,
        motion_intensity: 1.0,
        active: Some("#ffd23f"),
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "pars",
        category: Category::Persian,
        font_family: "Vazirmatn",
        font_weight: 900.0,
        italic: false,
        size: 0.052,
        line_height: 1.35,
        tracking: 0.0,
        colour: "#1f1300",
        stroke_width: 0.0,
        stroke_colour: "#000000",
        shadow: false,
        plate: "#fff1cf",
        plate_radius: 0.018,
        pad_x: 0.03,
        pad_y: 0.016,
        motion: "pop",
        motion_seconds: 0.22,
        motion_intensity: 1.0,
        active: Some("#e8572a"),
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "homa",
        category: Category::Persian,
        font_family: "Estedad",
        font_weight: 700.0,
        italic: false,
        size: 0.054,
        line_height: 1.35,
        tracking: 0.0,
        colour: "#ffffff",
        stroke_width: 0.005,
        stroke_colour: "#0b1030",
        shadow: true,
        plate: "#1b1f5ecc",
        plate_radius: 0.02,
        pad_x: 0.028,
        pad_y: 0.014,
        motion: "slide",
        motion_seconds: 0.28,
        motion_intensity: 1.0,
        active: Some("#ffd166"),
        rainbow: false,
        keyword: Some("#7dd3fc"),
        placement: 0,
        sample: "امروز شروع می‌شود",
    },
    Style {
        id: "laleh",
        category: Category::Persian,
        font_family: "Lalezar",
        font_weight: 400.0,
        italic: false,
        size: 0.062,
        line_height: 1.3,
        tracking: 0.0,
        colour: "#fff8dc",
        stroke_width: 0.006,
        stroke_colour: "#b91c1c",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "bounce",
        motion_seconds: 0.38,
        motion_intensity: 1.0,
        active: Some("#ffd60a"),
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "kashi",
        category: Category::Persian,
        font_family: "Changa ExtraBold",
        font_weight: 800.0,
        italic: false,
        size: 0.052,
        line_height: 1.3,
        tracking: 0.0,
        colour: "#8ff7ea",
        stroke_width: 0.0,
        stroke_colour: "#000000",
        shadow: false,
        plate: "#06343add",
        plate_radius: 0.014,
        pad_x: 0.028,
        pad_y: 0.014,
        motion: "pop",
        motion_seconds: 0.24,
        motion_intensity: 1.0,
        active: Some("#ffffff"),
        rainbow: false,
        keyword: Some("#fde68a"),
        placement: 0,
        sample: "سلام دنیا",
    },
    // ----------------------------------------------------------------- Social
    Style {
        id: "hormozi",
        category: Category::Social,
        font_family: "Noto Sans Arabic UI",
        font_weight: 900.0,
        italic: false,
        size: 0.058,
        line_height: 1.3,
        tracking: 0.0,
        colour: "#ffffff",
        stroke_width: 0.014,
        stroke_colour: "#000000",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "pop",
        motion_seconds: 0.18,
        motion_intensity: 1.0,
        active: Some("#ffe600"),
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "reels",
        category: Category::Social,
        font_family: "Estedad",
        font_weight: 700.0,
        italic: false,
        size: 0.05,
        line_height: 1.35,
        tracking: 0.0,
        colour: "#ffffff",
        stroke_width: 0.0,
        stroke_colour: "#000000",
        shadow: false,
        plate: "#ff2d55",
        plate_radius: 0.016,
        pad_x: 0.03,
        pad_y: 0.014,
        motion: "slide",
        motion_seconds: 0.24,
        motion_intensity: 1.0,
        active: Some("#fff59d"),
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "tiktok",
        category: Category::Social,
        font_family: "Noto Sans Arabic UI",
        font_weight: 800.0,
        italic: false,
        size: 0.056,
        line_height: 1.3,
        tracking: 0.0,
        colour: "#ffffff",
        stroke_width: 0.01,
        stroke_colour: "#000000",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "bounce",
        motion_seconds: 0.3,
        motion_intensity: 1.0,
        active: Some("#25f4ee"),
        rainbow: false,
        keyword: Some("#fe2c55"),
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "beast",
        category: Category::Social,
        font_family: "Vazirmatn",
        font_weight: 900.0,
        italic: false,
        size: 0.056,
        line_height: 1.3,
        tracking: 0.0,
        colour: "#ffffff",
        stroke_width: 0.016,
        stroke_colour: "#000000",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "pop",
        motion_seconds: 0.16,
        motion_intensity: 1.1,
        active: Some("#ffd60a"),
        rainbow: false,
        keyword: Some("#ff3b30"),
        placement: 0,
        sample: "سلام دنیا",
    },
    // ------------------------------------------------------------------- Word
    Style {
        id: "karaoke",
        category: Category::Word,
        font_family: "Vazirmatn",
        font_weight: 700.0,
        italic: false,
        size: 0.054,
        line_height: 1.35,
        tracking: 0.0,
        colour: "#ffffff",
        stroke_width: 0.008,
        stroke_colour: "#000000",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "fade",
        motion_seconds: 0.15,
        motion_intensity: 1.0,
        active: Some("#ffe600"),
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "rainbow",
        category: Category::Word,
        font_family: "Noto Sans Arabic UI",
        font_weight: 800.0,
        italic: false,
        size: 0.056,
        line_height: 1.3,
        tracking: 0.0,
        colour: "#ffffff",
        stroke_width: 0.01,
        stroke_colour: "#000000",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "pop",
        motion_seconds: 0.2,
        motion_intensity: 1.0,
        active: None,
        rainbow: true,
        keyword: None,
        placement: 0,
        sample: "امروز شروع می‌شود",
    },
    Style {
        id: "spotlight",
        category: Category::Word,
        font_family: "Parastoo",
        font_weight: 700.0,
        italic: false,
        size: 0.052,
        line_height: 1.4,
        tracking: 0.0,
        colour: "#8b8b9e",
        stroke_width: 0.0,
        stroke_colour: "#000000",
        shadow: false,
        plate: "#0b0b12d9",
        plate_radius: 0.016,
        pad_x: 0.028,
        pad_y: 0.014,
        motion: "fade",
        motion_seconds: 0.2,
        motion_intensity: 1.0,
        active: Some("#ffffff"),
        rainbow: false,
        keyword: Some("#ffe600"),
        placement: 0,
        sample: "سلام دنیا",
    },
    // ---------------------------------------------------------------- Modern
    Style {
        id: "minimal",
        category: Category::Modern,
        font_family: "Shabnam",
        font_weight: 700.0,
        italic: false,
        size: 0.048,
        line_height: 1.4,
        tracking: 0.0,
        colour: "#ffffff",
        stroke_width: 0.0,
        stroke_colour: "#000000",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "fade",
        motion_seconds: 0.3,
        motion_intensity: 1.0,
        active: None,
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "glass",
        category: Category::Modern,
        font_family: "Samim",
        font_weight: 700.0,
        italic: false,
        size: 0.05,
        line_height: 1.35,
        tracking: 0.0,
        colour: "#f8fafc",
        stroke_width: 0.0,
        stroke_colour: "#000000",
        shadow: false,
        plate: "#0f172acc",
        plate_radius: 0.02,
        pad_x: 0.028,
        pad_y: 0.014,
        motion: "fade",
        motion_seconds: 0.25,
        motion_intensity: 1.0,
        active: Some("#38bdf8"),
        rainbow: false,
        keyword: Some("#a78bfa"),
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "neon",
        category: Category::Modern,
        font_family: "Vazirmatn",
        font_weight: 900.0,
        italic: false,
        size: 0.054,
        line_height: 1.3,
        tracking: 0.0,
        colour: "#5ef2ff",
        stroke_width: 0.005,
        stroke_colour: "#00406b",
        shadow: true,
        plate: "#00131fcc",
        plate_radius: 0.012,
        pad_x: 0.026,
        pad_y: 0.012,
        motion: "scale",
        motion_seconds: 0.25,
        motion_intensity: 1.0,
        active: Some("#ffffff"),
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "ocean",
        category: Category::Modern,
        font_family: "Sahel",
        font_weight: 900.0,
        italic: false,
        size: 0.052,
        line_height: 1.3,
        tracking: 0.0,
        colour: "#e0f2fe",
        stroke_width: 0.0,
        stroke_colour: "#000000",
        shadow: false,
        plate: "#0c4a6ecc",
        plate_radius: 0.02,
        pad_x: 0.028,
        pad_y: 0.014,
        motion: "slide",
        motion_seconds: 0.28,
        motion_intensity: 1.0,
        active: Some("#fde047"),
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    // ---------------------------------------------------------------- Motion
    Style {
        id: "bounce",
        category: Category::Motion,
        font_family: "Changa ExtraBold",
        font_weight: 800.0,
        italic: false,
        size: 0.056,
        line_height: 1.3,
        tracking: 0.0,
        colour: "#ffffff",
        stroke_width: 0.01,
        stroke_colour: "#000000",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "bounce",
        motion_seconds: 0.45,
        motion_intensity: 1.2,
        active: Some("#ffd60a"),
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "elastic",
        category: Category::Motion,
        font_family: "Lalezar",
        font_weight: 400.0,
        italic: false,
        size: 0.062,
        line_height: 1.3,
        tracking: 0.0,
        colour: "#fff3c4",
        stroke_width: 0.006,
        stroke_colour: "#7c2d12",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "elastic",
        motion_seconds: 0.55,
        motion_intensity: 1.0,
        active: Some("#fdba74"),
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "glitch",
        category: Category::Motion,
        font_family: "Rakkas",
        font_weight: 400.0,
        italic: false,
        size: 0.06,
        line_height: 1.3,
        tracking: 0.0,
        colour: "#d1fae5",
        stroke_width: 0.008,
        stroke_colour: "#065f46",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "glitch",
        motion_seconds: 0.45,
        motion_intensity: 1.3,
        active: Some("#34d399"),
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    // ------------------------------------------------------------- Cinematic
    Style {
        id: "gold",
        category: Category::Cinematic,
        font_family: "Aref Ruqaa",
        font_weight: 700.0,
        italic: false,
        size: 0.05,
        line_height: 1.4,
        tracking: 0.0,
        colour: "#f5c542",
        stroke_width: 0.006,
        stroke_colour: "#3a2600",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "fade",
        motion_seconds: 0.6,
        motion_intensity: 1.0,
        active: None,
        rainbow: false,
        keyword: Some("#fff1b8"),
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "film",
        category: Category::Cinematic,
        font_family: "Mirza",
        font_weight: 700.0,
        italic: false,
        size: 0.048,
        line_height: 1.4,
        tracking: 0.0,
        colour: "#f8f5ef",
        stroke_width: 0.0,
        stroke_colour: "#000000",
        shadow: false,
        plate: "#000000b3",
        plate_radius: 0.003,
        pad_x: 0.032,
        pad_y: 0.012,
        motion: "fade",
        motion_seconds: 0.45,
        motion_intensity: 1.0,
        active: None,
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "royal",
        category: Category::Cinematic,
        font_family: "Lemonada",
        font_weight: 700.0,
        italic: false,
        size: 0.05,
        line_height: 1.4,
        tracking: 0.0,
        colour: "#fde68a",
        stroke_width: 0.007,
        stroke_colour: "#451a03",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "scale",
        motion_seconds: 0.5,
        motion_intensity: 1.0,
        active: Some("#ffffff"),
        rainbow: false,
        keyword: Some("#fbbf24"),
        placement: 1,
        sample: "سلام دنیا",
    },
    // ----------------------------------------------------------- Educational
    Style {
        id: "lesson",
        category: Category::Educational,
        font_family: "Vazirmatn",
        font_weight: 700.0,
        italic: false,
        size: 0.05,
        line_height: 1.35,
        tracking: 0.0,
        colour: "#ffffff",
        stroke_width: 0.0,
        stroke_colour: "#000000",
        shadow: false,
        plate: "#1e3a8aee",
        plate_radius: 0.012,
        pad_x: 0.03,
        pad_y: 0.014,
        motion: "fade",
        motion_seconds: 0.2,
        motion_intensity: 1.0,
        active: Some("#fde047"),
        rainbow: false,
        keyword: Some("#93c5fd"),
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "keyterm",
        category: Category::Educational,
        font_family: "Estedad",
        font_weight: 700.0,
        italic: false,
        size: 0.052,
        line_height: 1.35,
        tracking: 0.0,
        colour: "#e2e8f0",
        stroke_width: 0.008,
        stroke_colour: "#0f172a",
        shadow: true,
        plate: "",
        plate_radius: 0.0,
        pad_x: 0.0,
        pad_y: 0.0,
        motion: "fade",
        motion_seconds: 0.25,
        motion_intensity: 1.0,
        active: None,
        rainbow: false,
        keyword: Some("#ffd166"),
        placement: 0,
        sample: "سلام دنیا",
    },
    Style {
        id: "news",
        category: Category::Educational,
        font_family: "Noto Sans Arabic UI",
        font_weight: 800.0,
        italic: false,
        size: 0.05,
        line_height: 1.3,
        tracking: 0.0,
        colour: "#ffffff",
        stroke_width: 0.0,
        stroke_colour: "#000000",
        shadow: false,
        plate: "#b91c1cee",
        plate_radius: 0.003,
        pad_x: 0.03,
        pad_y: 0.012,
        motion: "slide-left",
        motion_seconds: 0.26,
        motion_intensity: 1.0,
        active: Some("#fef08a"),
        rainbow: false,
        keyword: None,
        placement: 0,
        sample: "سلام دنیا",
    },
];

/// The style a fresh install starts in: the first one on the list.
pub fn default_style() -> &'static Style {
    &STYLES[0]
}

/// The style with this identifier, if the engine has it.
pub fn find(id: &str) -> Option<&'static Style> {
    STYLES.iter().find(|style| style.id == id)
}

/// Where a style sits in [`STYLES`].
pub fn index_of(id: &str) -> Option<usize> {
    STYLES.iter().position(|style| style.id == id)
}

/// The style at a shelf filter: `None` is every style, `Some(shelf)` only
/// that shelf. The order is always [`STYLES`]' order.
pub fn in_shelf(shelf: Option<Category>) -> Vec<&'static Style> {
    STYLES
        .iter()
        .filter(|style| shelf.is_none_or(|wanted| style.category == wanted))
        .collect()
}

/// The palette a rainbow-lit style walks for each spoken word: red, orange,
/// yellow, green, cyan, indigo, pink, then round again.
pub const RAINBOW: [&str; 7] = [
    "#ff3b30", "#ff9500", "#ffcc00", "#34c759", "#5ac8fa", "#5856d6", "#ff2d92",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_style_is_complete_and_unique() {
        let mut ids: Vec<&str> = Vec::new();
        for style in STYLES {
            assert!(!ids.contains(&style.id), "duplicate {}", style.id);
            ids.push(style.id);
            assert!(style.size >= 0.03 && style.size <= 0.1, "{}: size", style.id);
            assert!(style.font_weight >= 400.0 && style.font_weight <= 900.0, "{}", style.id);
            assert!(style.stroke_width >= 0.0 && style.stroke_width < 0.03, "{}", style.id);
            assert!(style.motion_seconds >= 0.1 && style.motion_seconds <= 1.0, "{}", style.id);
            assert!((0.5..=2.0).contains(&style.motion_intensity), "{}", style.id);
            assert!(MOTIONS.contains(&style.motion), "{}: motion {:?}", style.id, style.motion);
            assert!(style.placement < PLACEMENTS, "{}", style.id);
            assert!(!style.sample.trim().is_empty(), "{}", style.id);
            assert!(!style.font_family.trim().is_empty(), "{}", style.id);
            assert_eq!(
                style.lights_words(),
                style.active.is_some() || style.rainbow || style.keyword.is_some(),
                "{}",
                style.id
            );
        }
        assert_eq!(ids.len(), STYLES.len());
    }

    #[test]
    fn every_shelf_has_at_least_three_looks() {
        for category in Category::ALL {
            let count = STYLES.iter().filter(|style| style.category == category).count();
            assert!(count >= 3, "{} has {count}", category.id());
        }
        assert_eq!(in_shelf(None).len(), STYLES.len());
    }

    #[test]
    fn every_style_has_a_sample_in_its_own_script() {
        // Every look is drawn for Persian first, so its sample is Persian
        // and its face has to be one the bundled Persian faces include.
        const ARABIC_FACES: [&str; 16] = [
            "Noto Sans Arabic UI",
            "Vazirmatn",
            "Estedad",
            "Lalezar",
            "Shabnam",
            "Sahel",
            "Samim",
            "Parastoo",
            "Gandom",
            "Tanha",
            "Rakkas",
            "Aref Ruqaa",
            "Lemonada",
            "Katibeh",
            "Mirza",
            "Changa ExtraBold",
        ];
        for style in STYLES {
            assert!(ARABIC_FACES.contains(&style.font_family), "{}: {}", style.id, style.font_family);
            assert!(
                style.sample.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)),
                "{}: sample is not Persian",
                style.id
            );
            assert!(
                !style.plate.is_empty() || (style.pad_x == 0.0 && style.pad_y == 0.0),
                "{}: padding without a plate",
                style.id
            );
        }
    }

    #[test]
    fn colours_are_hex_and_motions_are_known() {
        fn hex(value: &str) -> bool {
            let digits = value.strip_prefix('#').unwrap_or("");
            (digits.len() == 6 || digits.len() == 8) && digits.chars().all(|c| c.is_ascii_hexdigit())
        }
        for style in STYLES {
            assert!(hex(style.colour), "{}: colour {}", style.id, style.colour);
            assert!(hex(style.stroke_colour), "{}: stroke {}", style.id, style.stroke_colour);
            assert!(style.plate.is_empty() || hex(style.plate), "{}: plate {}", style.id, style.plate);
            if let Some(active) = style.active {
                assert!(hex(active), "{}: active {active}", style.id);
            }
            if let Some(keyword) = style.keyword {
                assert!(hex(keyword), "{}: keyword {keyword}", style.id);
            }
        }
        for colour in RAINBOW {
            assert!(hex(colour), "rainbow {colour}");
        }
    }

    #[test]
    fn lookup_by_id_round_trips() {
        for (index, style) in STYLES.iter().enumerate() {
            assert_eq!(index_of(style.id), Some(index));
            assert_eq!(find(style.id).map(|found| found.id), Some(style.id));
        }
        assert!(find("no-such-style").is_none());
        assert_eq!(default_style().id, STYLES[0].id);
    }

    #[test]
    fn the_size_row_only_scales_the_styles_own_size() {
        let style = default_style();
        assert!((style.font_size(0) - style.size * 0.85).abs() < 1e-9);
        assert!((style.font_size(1) - style.size).abs() < 1e-9);
        assert!((style.font_size(2) - style.size * 1.2).abs() < 1e-9);
    }
}
