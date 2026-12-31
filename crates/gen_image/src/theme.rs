pub type Rgb = [u8; 3];

const WHITE: Rgb = [255, 255, 255];
const INK: Rgb = [11, 9, 11];
const MIDNIGHT: Rgb = [8, 11, 18];
const ORANGE: Rgb = [227, 149, 80];
const WINE: Rgb = [70, 8, 20];
const NAVY: Rgb = [16, 20, 80];

/// Apariencia de la tarjeta: todo lo que cambia entre una variante y otra.
#[derive(Debug, Clone)]
pub struct Theme {
    /// Color de las zonas que la imagen de fondo no cubre.
    pub canvas: Rgb,
    pub background: Placement,
    pub gradients: &'static [Gradient],
    pub title: Ink,
    pub subtitle: Ink,
    pub name: Ink,
    pub position_label: Ink,
    pub position: Ink,
}

/// Tamaño y posición horizontal de la imagen de fondo, alineada arriba.
#[derive(Debug, Clone, Copy)]
pub struct Placement {
    pub width: u32,
    pub height: u32,
    pub left: i64,
}

#[derive(Debug, Clone, Copy)]
pub struct Ink {
    pub color: Rgb,
    pub shadows: &'static [Shadow],
}

/// Equivalente a una capa de `text-shadow` en CSS (sin desplazamiento horizontal).
#[derive(Debug, Clone, Copy)]
pub struct Shadow {
    pub offset_y: i64,
    pub blur: f32,
    pub color: Rgb,
    pub alpha: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Gradient {
    pub shape: GradientShape,
    pub color: Rgb,
    /// Paradas `(posición, opacidad)` ordenadas por posición.
    pub stops: &'static [(f32, f32)],
}

#[derive(Debug, Clone, Copy)]
pub enum GradientShape {
    /// Lineal, desde el borde inferior hacia arriba.
    Bottom { height: f32 },
    /// Elíptico, con centro en la esquina superior izquierda.
    TopLeft { width: f32, height: f32 },
}

const fn plain(color: Rgb) -> Ink {
    Ink {
        color,
        shadows: &[],
    }
}

const fn shadow(offset_y: i64, blur: f32, color: Rgb, alpha: f32) -> Shadow {
    Shadow {
        offset_y,
        blur,
        color,
        alpha,
    }
}

impl Theme {
    pub const NORMAL: Self = Self {
        canvas: INK,
        background: Placement {
            width: 1200,
            height: 675,
            left: -116,
        },
        gradients: &[
            Gradient {
                shape: GradientShape::Bottom { height: 200. },
                color: INK,
                stops: &[(0., 1.), (0.54, 1.), (0.8, 0.62), (1., 0.)],
            },
            Gradient {
                shape: GradientShape::TopLeft {
                    width: 660.,
                    height: 300.,
                },
                color: MIDNIGHT,
                stops: &[(0., 0.86), (0.55, 0.7), (1., 0.)],
            },
        ],
        title: plain([240, 228, 189]),
        subtitle: plain(ORANGE),
        name: plain(WHITE),
        position_label: plain(ORANGE),
        position: plain(ORANGE),
    };

    pub const PRIDE: Self = Self {
        canvas: [58, 79, 180],
        background: Placement {
            width: 1281,
            height: 780,
            left: 0,
        },
        gradients: &[],
        title: Ink {
            color: [255, 243, 207],
            shadows: &[
                shadow(0, 3., WINE, 0.9),
                shadow(3, 10., WINE, 0.7),
                shadow(0, 34., WINE, 0.6),
            ],
        },
        subtitle: Ink {
            color: WHITE,
            shadows: &[
                shadow(0, 3., WINE, 0.95),
                shadow(2, 8., WINE, 0.85),
                shadow(0, 24., WINE, 0.7),
            ],
        },
        name: Ink {
            color: WHITE,
            shadows: &[shadow(3, 14., NAVY, 0.55)],
        },
        position_label: Ink {
            color: [255, 224, 102],
            shadows: &[shadow(2, 10., NAVY, 0.55)],
        },
        position: Ink {
            color: [255, 224, 102],
            shadows: &[shadow(3, 14., NAVY, 0.55)],
        },
    };
}
