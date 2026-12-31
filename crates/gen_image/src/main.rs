use std::fs;

use gen_image::Theme;

const USAGE: &str =
    "uso: gen_image <normal|pride> <fondo> <fuente bold> <fuente extra bold> <avatar> [nombre]";

pub fn main() {
    let position_number = 247;

    let mut args = std::env::args().skip(1);
    let mut next_arg = || args.next().expect(USAGE);

    let theme = match next_arg().as_str() {
        "normal" => Theme::NORMAL,
        "pride" => Theme::PRIDE,
        _ => panic!("{USAGE}"),
    };
    let background = next_arg();
    let bold_font = fs::read(next_arg()).unwrap();
    let extra_bold_font = fs::read(next_arg()).unwrap();
    let avatar = fs::read(next_arg()).unwrap();
    let fullname = args.next().unwrap_or_else(|| "Peronist man".to_string());

    let fullname = gen_image::printable_name(&extra_bold_font, &fullname)
        .expect("el nombre no se puede dibujar con esta fuente");

    if let Err(err) = gen_image::generate(
        &avatar,
        &background,
        &theme,
        &fullname,
        position_number,
        "welcome.png",
        &bold_font,
        &extra_bold_font,
    ) {
        panic!("{err:?}");
    }
}
