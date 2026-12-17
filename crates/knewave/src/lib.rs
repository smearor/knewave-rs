//! The Knewave typeface, embedded.
//!
//! The two cuts of [Knewave](https://www.theleagueofmoveabletype.com/knewave)
//! by Tyler Finck (The League of Moveable Type) ship as
//! [`EmbeddedFont`] entries, feature-gated per variant (`regular`,
//! `outline`) so a binary only carries what it declares - plus
//! `all` for the set. Knewave is a bold brush-marker display face
//! for scores, badges and headlines; `outline` layers over
//! `regular` for two-tone text. The font is licensed under the
//! SIL Open Font License 1.1 (`assets/FONT-LICENSE.txt`), upstream
//! at <https://github.com/theleagueof/knewave>.

pub use smearor_commons_font::EmbeddedFont;
pub use smearor_commons_font::EmbeddedFonts;

/// `knewave.otf` - the filled marker cut.
#[cfg(feature = "regular")]
pub const KNEWAVE_REGULAR: EmbeddedFont = EmbeddedFont {
    name: "knewave.otf",
    bytes: include_bytes!("../assets/knewave.otf"),
};

/// `knewave-outline.otf` - the hollow cut, layers over
/// `KNEWAVE_REGULAR` for two-tone text.
#[cfg(feature = "outline")]
pub const KNEWAVE_OUTLINE: EmbeddedFont = EmbeddedFont {
    name: "knewave-outline.otf",
    bytes: include_bytes!("../assets/knewave-outline.otf"),
};

/// Both cuts - install with `KNEWAVE.install_app(app)`.
#[cfg(feature = "all")]
pub const KNEWAVE: EmbeddedFonts = EmbeddedFonts::new(&[KNEWAVE_REGULAR, KNEWAVE_OUTLINE]);
