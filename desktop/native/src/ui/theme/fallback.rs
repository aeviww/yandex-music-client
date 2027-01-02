use super::{Arc, FontData, FontDefinitions};

// Keep the chosen UI/custom font and icon faces ahead of the language fallbacks.
// The CJK face uses Japanese glyph forms by default and covers Hangul and Han.
const LANGUAGES: &[(&str, &[u8])] = &[
    ("noto-cjk", include_bytes!("../../../fonts/fallback/cjk.otf")),
    ("noto-latin-greek-cyrillic", include_bytes!("../../../fonts/fallback/latin-greek-cyrillic.ttf")),
    ("noto-arabic", include_bytes!("../../../fonts/fallback/arabic.ttf")),
    ("noto-armenian", include_bytes!("../../../fonts/fallback/armenian.ttf")),
    ("noto-bengali", include_bytes!("../../../fonts/fallback/bengali.ttf")),
    ("noto-devanagari", include_bytes!("../../../fonts/fallback/devanagari.ttf")),
    ("noto-ethiopic", include_bytes!("../../../fonts/fallback/ethiopic.ttf")),
    ("noto-georgian", include_bytes!("../../../fonts/fallback/georgian.ttf")),
    ("noto-hebrew", include_bytes!("../../../fonts/fallback/hebrew.ttf")),
    ("noto-khmer", include_bytes!("../../../fonts/fallback/khmer.ttf")),
    ("noto-lao", include_bytes!("../../../fonts/fallback/lao.ttf")),
    ("noto-myanmar", include_bytes!("../../../fonts/fallback/myanmar.ttf")),
    ("noto-tamil", include_bytes!("../../../fonts/fallback/tamil.ttf")),
    ("noto-thai", include_bytes!("../../../fonts/fallback/thai.ttf")),
];

pub(super) fn add(fonts: &mut FontDefinitions) {
    for &(name, bytes) in LANGUAGES {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
        for family in fonts.families.values_mut() {
            family.push(name.to_owned());
        }
    }
}
