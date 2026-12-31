mod name;
mod theme;

use ab_glyph::{Font, FontRef, InvalidFont, PxScale, ScaleFont};
use image::{
    DynamicImage, GrayImage, ImageError, Luma, Rgba, RgbaImage,
    imageops::{self, FilterType},
};

pub use name::printable_name;
pub use theme::{Gradient, GradientShape, Ink, Placement, Rgb, Shadow, Theme};

const WIDTH: u32 = 1084;
const HEIGHT: u32 = 780;
const MARGIN: f32 = 48.;
const COLUMN_GAP: f32 = 28.;

const TITLE: &str = "BIENVENIDO";
const SUBTITLE: [&str; 2] = ["Sírvete un café", "y haz tu primer commit."];
const POSITION_LABEL: &str = "Eres el chad";

const NAME_SIZE: f32 = 60.;
const NAME_MIN_SIZE: f32 = 36.;

const AVATAR_SIZE: u32 = 168;
const AVATAR_BORDER: u32 = 5;
const AVATAR_TOP: i64 = 576;

#[derive(Debug)]
pub enum GenerateImageError {
    FontError(String),
    ImageError(String),
}

impl From<InvalidFont> for GenerateImageError {
    fn from(value: InvalidFont) -> Self {
        Self::FontError(value.to_string())
    }
}

impl From<ImageError> for GenerateImageError {
    fn from(value: ImageError) -> Self {
        Self::ImageError(value.to_string())
    }
}

#[allow(clippy::too_many_arguments)]
pub fn generate(
    avatar: &[u8],
    background: &str,
    theme: &Theme,
    fullname: &str,
    position_number: usize,
    out_path: &str,
    bold_font: &[u8],
    extra_bold_font: &[u8],
) -> Result<(), GenerateImageError> {
    let avatar = image::load_from_memory(avatar)?;
    let background = image::open(background)?;
    let bold = FontRef::try_from_slice(bold_font)?;
    let extra_bold = FontRef::try_from_slice(extra_bold_font)?;

    let mut canvas = draw_background(&background, theme);

    let title = TextStyle::new(&extra_bold, 78., 88., theme.title);
    title.draw(&mut canvas, TITLE, MARGIN, 30.);

    let subtitle = TextStyle::new(&bold, 29., 38., theme.subtitle);
    for (line, top) in SUBTITLE.into_iter().zip([124., 162.]) {
        subtitle.draw(&mut canvas, line, MARGIN, top);
    }

    let avatar = framed_avatar(&avatar);
    imageops::overlay(&mut canvas, &avatar, MARGIN as i64, AVATAR_TOP);

    let label = TextStyle::new(&bold, 28., 38., theme.position_label);
    let position = TextStyle::new(&extra_bold, 60., 72., theme.position);
    let position_text = format!("#{position_number}");
    let label_width = label.width(POSITION_LABEL);
    let position_width = position.width(&position_text);
    let right = WIDTH as f32 - MARGIN;
    label.draw(&mut canvas, POSITION_LABEL, right - label_width, 603.);
    position.draw(&mut canvas, &position_text, right - position_width, 645.);

    // El nombre ocupa el espacio libre entre el avatar y la posición.
    let name_left = MARGIN + AVATAR_SIZE as f32 + COLUMN_GAP;
    let name_width = right - label_width.max(position_width) - COLUMN_GAP - name_left;
    let name = TextStyle::new(&extra_bold, NAME_SIZE, 84., theme.name).shrink_to_fit(
        fullname,
        name_width,
        NAME_MIN_SIZE,
    );
    let name_text = name.truncate(fullname, name_width);
    name.draw(&mut canvas, &name_text, name_left, 618.);

    // La tarjeta es opaca: sin canal alfa el PNG pesa menos.
    DynamicImage::ImageRgba8(canvas).to_rgb8().save(out_path)?;

    Ok(())
}

/// Estilo de una línea de texto, con las mismas unidades que CSS.
struct TextStyle<'a> {
    font: &'a FontRef<'a>,
    size: f32,
    line_height: f32,
    ink: Ink,
}

impl<'a> TextStyle<'a> {
    fn new(font: &'a FontRef<'a>, size: f32, line_height: f32, ink: Ink) -> Self {
        Self {
            font,
            size,
            line_height,
            ink,
        }
    }

    /// `PxScale` mide ascendente + descendente, mientras que `font-size` mide el em.
    fn scale(&self) -> PxScale {
        let units_per_em = self.font.units_per_em().unwrap_or(1000.);
        PxScale::from(self.size * self.font.height_unscaled() / units_per_em)
    }

    fn width(&self, text: &str) -> f32 {
        let font = self.font.as_scaled(self.scale());
        text.chars().map(|c| font.h_advance(font.glyph_id(c))).sum()
    }

    /// Reduce el tamaño de letra, sin bajar de `min_size`, para que el texto quepa en `max_width`.
    fn shrink_to_fit(mut self, text: &str, max_width: f32, min_size: f32) -> Self {
        let width = self.width(text);
        if width > max_width {
            self.size = (self.size * max_width / width).floor().max(min_size);
        }

        self
    }

    /// Recorta el texto con puntos suspensivos si supera `max_width`.
    fn truncate(&self, text: &str, max_width: f32) -> String {
        if self.width(text) <= max_width {
            return text.to_string();
        }

        let mut truncated = text.to_string();
        while truncated.pop().is_some() {
            let candidate = format!("{}…", truncated.trim_end());
            if self.width(&candidate) <= max_width {
                return candidate;
            }
        }

        String::new()
    }

    fn draw(&self, canvas: &mut RgbaImage, text: &str, left: f32, top: f32) {
        let scale = self.scale();
        // Margen para que el desenfoque de las sombras no quede cortado.
        let max_blur = self.ink.shadows.iter().map(|s| s.blur).fold(0., f32::max);
        let padding = (max_blur * 1.5).ceil() as u32 + 2;

        let mut mask = GrayImage::new(
            self.width(text).ceil() as u32 + padding * 2,
            scale.y.ceil() as u32 + padding * 2,
        );
        imageproc::drawing::draw_text_mut(
            &mut mask,
            Luma([255]),
            padding as i32,
            padding as i32,
            scale,
            self.font,
            text,
        );

        let x = left.round() as i64 - i64::from(padding);
        let y = (top + (self.line_height - scale.y) / 2.).round() as i64 - i64::from(padding);

        // En CSS la primera sombra queda por encima de las demás.
        for shadow in self.ink.shadows.iter().rev() {
            let blurred = imageops::blur(&mask, shadow.blur / 2.);
            let y = y + shadow.offset_y;
            paint_mask(canvas, &blurred, x, y, shadow.color, shadow.alpha);
        }

        paint_mask(canvas, &mask, x, y, self.ink.color, 1.);
    }
}

fn draw_background(background: &DynamicImage, theme: &Theme) -> RgbaImage {
    let [r, g, b] = theme.canvas;
    let mut canvas = RgbaImage::from_pixel(WIDTH, HEIGHT, Rgba([r, g, b, 255]));

    let Placement {
        width,
        height,
        left,
    } = theme.background;
    let background = background
        .resize_exact(width, height, FilterType::CatmullRom)
        .to_rgba8();
    imageops::overlay(&mut canvas, &background, left, 0);

    for gradient in theme.gradients {
        for (x, y, pixel) in canvas.enumerate_pixels_mut() {
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            let at = match gradient.shape {
                GradientShape::Bottom { height } => (HEIGHT as f32 - y) / height,
                GradientShape::TopLeft { width, height } => (x / width).hypot(y / height),
            };
            blend(pixel, gradient.color, interpolate(gradient.stops, at));
        }
    }

    canvas
}

/// Interpola la opacidad entre las paradas de un degradado.
fn interpolate(stops: &[(f32, f32)], at: f32) -> f32 {
    stops
        .windows(2)
        .find(|pair| at <= pair[1].0)
        .map(|pair| {
            let ((from, a), (to, b)) = (pair[0], pair[1]);
            a + (b - a) * (at - from) / (to - from)
        })
        .unwrap_or_else(|| stops.last().map_or(0., |stop| stop.1))
}

/// Avatar circular con borde blanco y contornos suavizados.
fn framed_avatar(avatar: &DynamicImage) -> RgbaImage {
    let radius = AVATAR_SIZE as f32 / 2.;
    let inner_radius = radius - AVATAR_BORDER as f32;
    let inner_size = AVATAR_SIZE - 2 * AVATAR_BORDER;
    let border = i64::from(AVATAR_BORDER);

    let mut photo = RgbaImage::new(AVATAR_SIZE, AVATAR_SIZE);
    let avatar = avatar
        .resize_to_fill(inner_size, inner_size, FilterType::Lanczos3)
        .to_rgba8();
    imageops::replace(&mut photo, &avatar, border, border);

    RgbaImage::from_fn(AVATAR_SIZE, AVATAR_SIZE, |x, y| {
        let distance = (x as f32 + 0.5 - radius).hypot(y as f32 + 0.5 - radius);
        let circle = (radius - distance + 0.5).clamp(0., 1.);
        let ring = (distance - inner_radius + 0.5).clamp(0., 1.);

        let Rgba([r, g, b, a]) = *photo.get_pixel(x, y);
        let photo_alpha = f32::from(a) / 255. * (1. - ring);
        let alpha = ring + photo_alpha;
        if alpha == 0. {
            return Rgba([0; 4]);
        }

        let mix = |c: u8| ((255. * ring + f32::from(c) * photo_alpha) / alpha).round() as u8;
        Rgba([
            mix(r),
            mix(g),
            mix(b),
            (alpha * circle * 255.).round() as u8,
        ])
    })
}

/// Pinta `color` en el lienzo usando `mask` como opacidad.
fn paint_mask(
    canvas: &mut RgbaImage,
    mask: &GrayImage,
    left: i64,
    top: i64,
    color: Rgb,
    alpha: f32,
) {
    for (x, y, Luma([coverage])) in mask.enumerate_pixels() {
        let x = u32::try_from(left + i64::from(x));
        let y = u32::try_from(top + i64::from(y));
        if let (Ok(x), Ok(y)) = (x, y)
            && let Some(pixel) = canvas.get_pixel_mut_checked(x, y)
        {
            blend(pixel, color, alpha * f32::from(*coverage) / 255.);
        }
    }
}

/// Mezcla `color` sobre un píxel opaco.
fn blend(pixel: &mut Rgba<u8>, color: Rgb, alpha: f32) {
    for (channel, color) in pixel.0.iter_mut().zip(color) {
        let base = f32::from(*channel);
        *channel = (base + (f32::from(color) - base) * alpha).round() as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_BOLD: &[u8] = include_bytes!("../../../assets/fonts/JetBrainsMono-ExtraBold.ttf");

    #[test]
    fn truncates_only_names_that_do_not_fit() {
        let font = FontRef::try_from_slice(EXTRA_BOLD).unwrap();
        let style = TextStyle::new(&font, 60., 84., Theme::NORMAL.name);

        // La fuente es monoespaciada: cada carácter mide 0.6em = 36px.
        assert_eq!(style.truncate("Chad Programmer", 562.), "Chad Programmer");
        assert_eq!(
            style.truncate("Chad Programmer Gómez", 562.),
            "Chad Programme…"
        );
        assert_eq!(style.truncate("Chad", 10.), "");
    }

    #[test]
    fn shrinks_long_names_down_to_the_minimum_size() {
        let font = FontRef::try_from_slice(EXTRA_BOLD).unwrap();
        let fit = |text: &str| {
            TextStyle::new(&font, NAME_SIZE, 84., Theme::NORMAL.name).shrink_to_fit(
                text,
                562.,
                NAME_MIN_SIZE,
            )
        };

        assert_eq!(fit("Chad Programmer").size, NAME_SIZE);

        let long = "Chad Programmer Gómez";
        assert!(fit(long).size < NAME_SIZE);
        assert_eq!(fit(long).truncate(long, 562.), long);

        let longest = "M".repeat(32);
        assert_eq!(fit(&longest).size, NAME_MIN_SIZE);
        assert!(fit(&longest).truncate(&longest, 562.).ends_with('…'));
    }

    #[test]
    fn interpolates_gradient_stops() {
        let stops = [(0., 1.), (0.5, 1.), (1., 0.)];
        assert_eq!(interpolate(&stops, 0.25), 1.);
        assert_eq!(interpolate(&stops, 0.75), 0.5);
        assert_eq!(interpolate(&stops, 2.), 0.);
    }
}
