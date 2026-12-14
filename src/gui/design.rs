use macroquad::prelude::*;

pub(super) const MIN: Vec2 = Vec2::new(1280., 720.);
pub(super) const GAP: f32 = 8.;
pub(super) const PAD: f32 = 12.;
pub(super) const ROW: f32 = 34.;
pub(super) const SMALL: u16 = 14;
pub(super) const BODY: u16 = 16;
pub(super) const TITLE: u16 = 21;
pub(super) const HERO: u16 = 34;
pub(super) const EDGE: f32 = 32.;
pub(super) const TOP: f32 = 80. * UNIT;
pub(super) const UNIT: f32 = 2. / 3.;
pub(super) const PANEL: f32 = 292. * UNIT;
pub(super) const SELECTION: Color = color_u8!(85, 119, 139, 255);
pub(super) const MINT: Color = color_u8!(57, 158, 112, 255);
pub(super) const FLAME: Color = color_u8!(217, 93, 47, 255);
pub(super) const SUN: Color = color_u8!(255, 210, 64, 255);
pub(super) const INK: Color = color_u8!(27, 30, 29, 255);
pub(super) const DIM: Color = color_u8!(14, 18, 17, 150);
pub(super) const GLASS: Color = color_u8!(24, 29, 27, 178);
pub(super) const CONTROL: Color = color_u8!(41, 48, 46, 255);
pub(super) const WHEEL: [Color; 4] = [
    color_u8!(134, 50, 198, 255),
    color_u8!(0, 183, 247, 255),
    color_u8!(238, 126, 53, 255),
    SUN,
];
pub(super) const CLOSED: f32 = 0.16;
pub(super) const STROKE: f32 = 2.;

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub panel: Color,
    pub control: Color,
    pub text: Color,
    pub muted: Color,
}
impl Palette {
    pub fn new(day: bool) -> Self {
        if day {
            Self {
                panel: color_u8!(246, 244, 228, 218),
                control: color_u8!(214, 220, 206, 255),
                text: INK,
                muted: color_u8!(72, 91, 81, 255),
            }
        } else {
            Self {
                panel: GLASS,
                control: CONTROL,
                text: WHITE,
                muted: color_u8!(183, 201, 192, 255),
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    Panel,
    Booth,
    Button,
}
impl Shape {
    // Source borders from Sprite/*.asset. RoundedBackground is 400 PPU, booth art 100.
    pub fn slice(self) -> (&'static str, f32, f32) {
        match self {
            Self::Panel => ("lobby/RoundedBackground", 160., 160. / 4. * UNIT),
            Self::Booth => ("studio/BoothMainBG", 16., 16. * UNIT),
            Self::Button => ("lobby/NewMenuTintableButton", 14., 14. * UNIT),
        }
    }
}
