use std::borrow::Cow;

use gpui::App;

/// The family name inside the bundled files.
pub const FAMILY: &str = "Inter";
/// The cut of Inter for large text: narrower, with finer details.
pub const DISPLAY: &str = "Inter Display";

/// The large words of the opening: Special Gothic Expanded One, cut down to Latin letters.
/// It has another name inside, because Windows takes "Expanded" for a width and then does not
/// find a family of the full name.
pub const LOUD: &str = "Barre Loud";
/// The small ones.
pub const OPENING: &str = "Funnel Display";

/// One file per weight. GPUI 0.3 does not find the variable font on Windows:
/// DirectWrite matches it by weight, and GPUI asks for the plain family.
const FILES: [&[u8]; 8] = [
    include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/InterDisplay-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/Inter-Italic.ttf"),
    include_bytes!("../../assets/fonts/Inter-SemiBoldItalic.ttf"),
    include_bytes!("../../assets/fonts/SpecialGothicExpandedOne-Latin.ttf"),
    include_bytes!("../../assets/fonts/FunnelDisplay-Medium.ttf"),
];

/// Makes the bundled font known. Without it the system font is used, which is
/// no reason to stop.
pub fn load(cx: &App) {
    let files = FILES.iter().map(|file| Cow::Borrowed(*file)).collect();
    if let Err(error) = cx.text_system().add_fonts(files) {
        eprintln!("The bundled font could not be loaded: {error}");
    }
}
