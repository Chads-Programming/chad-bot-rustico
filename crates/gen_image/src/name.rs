use ab_glyph::{Font, FontRef};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Adapta un nombre a los caracteres que la fuente puede dibujar.
///
/// Las letras decorativas pasan a su forma básica (`𝓒𝓱𝓪𝓭` → `Chad`) y se descartan emojis, símbolos
/// sin glifo, marcas apiladas y caracteres invisibles. Devuelve `None` si se perdería alguna letra
/// (otro alfabeto, por ejemplo) o si no queda nada que mostrar.
pub fn printable_name(font: &[u8], name: &str) -> Option<String> {
    let font = FontRef::try_from_slice(font).ok()?;
    let mut printable = String::new();

    for c in name.nfkc().filter(|c| !is_combining_mark(*c)) {
        if c.is_whitespace() {
            printable.push(' ');
        } else if is_invisible(c) {
            continue;
        } else if font.glyph_id(c).0 != 0 {
            printable.push(c);
        } else if c.is_alphanumeric() {
            return None;
        }
    }

    let printable = printable.split_whitespace().collect::<Vec<_>>().join(" ");
    (!printable.is_empty()).then_some(printable)
}

/// Caracteres de control y de formato: uniones, espacios de ancho cero y cambios de dirección.
fn is_invisible(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{ad}'
                | '\u{61c}'
                | '\u{200b}'..='\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    const FONT: &[u8] = include_bytes!("../../../assets/fonts/JetBrainsMono-ExtraBold.ttf");

    fn printable(name: &str) -> Option<String> {
        printable_name(FONT, name)
    }

    #[test]
    fn keeps_regular_names() {
        assert_eq!(printable("José Ñandú").as_deref(), Some("José Ñandú"));
        assert_eq!(printable("Jose\u{301}").as_deref(), Some("José"));
        assert_eq!(printable("x_Dev-99_x").as_deref(), Some("x_Dev-99_x"));
    }

    #[test]
    fn converts_decorative_letters() {
        assert_eq!(printable("𝓒𝓱𝓪𝓭").as_deref(), Some("Chad"));
        assert_eq!(printable("Ｃｈａｄ").as_deref(), Some("Chad"));
        assert_eq!(printable("Ⓒⓗⓐⓓ").as_deref(), Some("Chad"));
    }

    #[test]
    fn drops_emojis_stacked_marks_and_invisible_characters() {
        assert_eq!(printable("🚀 José  👨‍💻 Dev 🔥").as_deref(), Some("José Dev"));
        assert_eq!(
            printable("M\u{336}\u{35b}a\u{321}\u{489}x").as_deref(),
            Some("Max")
        );
        assert_eq!(
            printable("\u{202e}Ma\u{200b}x\u{feff}").as_deref(),
            Some("Max")
        );
    }

    #[test]
    fn rejects_names_that_cannot_be_drawn() {
        assert_eq!(printable("山田太郎"), None);
        assert_eq!(printable("山田 Chad"), None);
        assert_eq!(printable("🚀🔥"), None);
        assert_eq!(printable("\u{200b} \u{2060}"), None);
    }
}
