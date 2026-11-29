// GENERADO por tools/gen-tokens.mjs desde @nexfluid/foundation 0.9.0. No editar a mano.
#![allow(clippy::excessive_precision, clippy::unreadable_literal)]

use crate::*;

/// Versión de @nexfluid/foundation de la que salen estos tokens.
pub const NEXFLUID_VERSION: &str = "0.9.0";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeId { EditorialLight, EditorialDark, PulseLight, PulseDark, MonochromeInk, ChromaticFluid }

impl ThemeId {
    pub const ALL: [ThemeId; 6] = [ThemeId::EditorialLight, ThemeId::EditorialDark, ThemeId::PulseLight, ThemeId::PulseDark, ThemeId::MonochromeInk, ThemeId::ChromaticFluid];
    pub const fn slug(self) -> &'static str { match self { ThemeId::EditorialLight => "editorial-light", ThemeId::EditorialDark => "editorial-dark", ThemeId::PulseLight => "pulse-light", ThemeId::PulseDark => "pulse-dark", ThemeId::MonochromeInk => "monochrome-ink", ThemeId::ChromaticFluid => "chromatic-fluid" } }
    pub const fn theme(self) -> &'static Theme { match self { ThemeId::EditorialLight => &EDITORIAL_LIGHT, ThemeId::EditorialDark => &EDITORIAL_DARK, ThemeId::PulseLight => &PULSE_LIGHT, ThemeId::PulseDark => &PULSE_DARK, ThemeId::MonochromeInk => &MONOCHROME_INK, ThemeId::ChromaticFluid => &CHROMATIC_FLUID } }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub name: &'static str,
    pub dark: bool,
    pub bg: Rgba,
    pub surface: Rgba,
    pub surface_raised: Rgba,
    pub surface_sunken: Rgba,
    pub fg: Rgba,
    pub fg_muted: Rgba,
    pub fg_subtle: Rgba,
    pub border: Rgba,
    pub border_strong: Rgba,
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub accent_fg: Rgba,
    pub accent_soft: Rgba,
    pub accent_line: Rgba,
    pub success: Rgba,
    pub success_soft: Rgba,
    pub warning: Rgba,
    pub warning_soft: Rgba,
    pub danger: Rgba,
    pub danger_soft: Rgba,
    pub fluid: Rgba,
    pub fluid_soft: Rgba,
    pub fluid_fg: Rgba,
    pub zone: Rgba,
    pub depth: Rgba,
    pub code_keyword: Rgba,
    pub code_string: Rgba,
    pub code_number: Rgba,
    pub code_comment: Rgba,
    pub code_type: Rgba,
}

/// Valor hexadecimal 0xRRGGBB de cada rol (None si lleva alfa). Para pruebas de contraste.
pub const fn theme_hex(id: ThemeId, role: Role) -> Option<u32> {
    match (id, role) {
        (ThemeId::EditorialLight, Role::Bg) => Some(0xf3f1ea),
        (ThemeId::EditorialLight, Role::Surface) => Some(0xfbfaf6),
        (ThemeId::EditorialLight, Role::SurfaceRaised) => Some(0xffffff),
        (ThemeId::EditorialLight, Role::SurfaceSunken) => Some(0xeceadf),
        (ThemeId::EditorialLight, Role::Fg) => Some(0x191a1c),
        (ThemeId::EditorialLight, Role::FgMuted) => Some(0x56585f),
        (ThemeId::EditorialLight, Role::FgSubtle) => Some(0x6b6d75),
        (ThemeId::EditorialLight, Role::Border) => Some(0xded9cc),
        (ThemeId::EditorialLight, Role::BorderStrong) => Some(0xc3bcaa),
        (ThemeId::EditorialLight, Role::Accent) => Some(0xad3f1c),
        (ThemeId::EditorialLight, Role::AccentHover) => Some(0x8c3013),
        (ThemeId::EditorialLight, Role::AccentFg) => Some(0xfffaf7),
        (ThemeId::EditorialLight, Role::AccentSoft) => Some(0xf4e3da),
        (ThemeId::EditorialLight, Role::AccentLine) => Some(0xe2c3b4),
        (ThemeId::EditorialLight, Role::Success) => Some(0x1c6b46),
        (ThemeId::EditorialLight, Role::SuccessSoft) => Some(0xdcece3),
        (ThemeId::EditorialLight, Role::Warning) => Some(0x8a5c07),
        (ThemeId::EditorialLight, Role::WarningSoft) => Some(0xf5e9cf),
        (ThemeId::EditorialLight, Role::Danger) => Some(0xa52418),
        (ThemeId::EditorialLight, Role::DangerSoft) => Some(0xf6dedb),
        (ThemeId::EditorialLight, Role::Fluid) => Some(0xad3f1c),
        (ThemeId::EditorialLight, Role::FluidSoft) => Some(0xe2c3b4),
        (ThemeId::EditorialLight, Role::FluidFg) => Some(0xfffaf7),
        (ThemeId::EditorialLight, Role::Zone) => None,
        (ThemeId::EditorialLight, Role::Depth) => None,
        (ThemeId::EditorialLight, Role::CodeKeyword) => Some(0xad3f1c),
        (ThemeId::EditorialLight, Role::CodeString) => Some(0x1c6b46),
        (ThemeId::EditorialLight, Role::CodeNumber) => Some(0x7a5106),
        (ThemeId::EditorialLight, Role::CodeComment) => Some(0x56585f),
        (ThemeId::EditorialLight, Role::CodeType) => Some(0x8c3013),
        (ThemeId::EditorialDark, Role::Bg) => Some(0x121316),
        (ThemeId::EditorialDark, Role::Surface) => Some(0x191a1e),
        (ThemeId::EditorialDark, Role::SurfaceRaised) => Some(0x212328),
        (ThemeId::EditorialDark, Role::SurfaceSunken) => Some(0x0d0e10),
        (ThemeId::EditorialDark, Role::Fg) => Some(0xf0eee9),
        (ThemeId::EditorialDark, Role::FgMuted) => Some(0xa7aab3),
        (ThemeId::EditorialDark, Role::FgSubtle) => Some(0x878a93),
        (ThemeId::EditorialDark, Role::Border) => Some(0x2c2e34),
        (ThemeId::EditorialDark, Role::BorderStrong) => Some(0x414450),
        (ThemeId::EditorialDark, Role::Accent) => Some(0xff8a5c),
        (ThemeId::EditorialDark, Role::AccentHover) => Some(0xffa887),
        (ThemeId::EditorialDark, Role::AccentFg) => Some(0x1a0d07),
        (ThemeId::EditorialDark, Role::AccentSoft) => Some(0x2a1a12),
        (ThemeId::EditorialDark, Role::AccentLine) => Some(0x4a2c1c),
        (ThemeId::EditorialDark, Role::Success) => Some(0x55d19a),
        (ThemeId::EditorialDark, Role::SuccessSoft) => Some(0x14261e),
        (ThemeId::EditorialDark, Role::Warning) => Some(0xe8b45c),
        (ThemeId::EditorialDark, Role::WarningSoft) => Some(0x2a2114),
        (ThemeId::EditorialDark, Role::Danger) => Some(0xff8a80),
        (ThemeId::EditorialDark, Role::DangerSoft) => Some(0x2c1715),
        (ThemeId::EditorialDark, Role::Fluid) => Some(0xff8a5c),
        (ThemeId::EditorialDark, Role::FluidSoft) => Some(0x4a2c1c),
        (ThemeId::EditorialDark, Role::FluidFg) => Some(0x1a0d07),
        (ThemeId::EditorialDark, Role::Zone) => None,
        (ThemeId::EditorialDark, Role::Depth) => None,
        (ThemeId::EditorialDark, Role::CodeKeyword) => Some(0xff8a5c),
        (ThemeId::EditorialDark, Role::CodeString) => Some(0x55d19a),
        (ThemeId::EditorialDark, Role::CodeNumber) => Some(0xe8b45c),
        (ThemeId::EditorialDark, Role::CodeComment) => Some(0xa7aab3),
        (ThemeId::EditorialDark, Role::CodeType) => Some(0xffa887),
        (ThemeId::PulseLight, Role::Bg) => Some(0xf7f5fa),
        (ThemeId::PulseLight, Role::Surface) => Some(0xffffff),
        (ThemeId::PulseLight, Role::SurfaceRaised) => Some(0xffffff),
        (ThemeId::PulseLight, Role::SurfaceSunken) => Some(0xf0eff4),
        (ThemeId::PulseLight, Role::Fg) => Some(0x201f22),
        (ThemeId::PulseLight, Role::FgMuted) => Some(0x59585b),
        (ThemeId::PulseLight, Role::FgSubtle) => Some(0x6d6c6f),
        (ThemeId::PulseLight, Role::Border) => Some(0xe0dfe3),
        (ThemeId::PulseLight, Role::BorderStrong) => Some(0x8f8d91),
        (ThemeId::PulseLight, Role::Accent) => Some(0xb9006d),
        (ThemeId::PulseLight, Role::AccentHover) => Some(0x930055),
        (ThemeId::PulseLight, Role::AccentFg) => Some(0xffffff),
        (ThemeId::PulseLight, Role::AccentSoft) => Some(0xffeef4),
        (ThemeId::PulseLight, Role::AccentLine) => Some(0xffb0ce),
        (ThemeId::PulseLight, Role::Success) => Some(0x1c6b46),
        (ThemeId::PulseLight, Role::SuccessSoft) => Some(0xdcece3),
        (ThemeId::PulseLight, Role::Warning) => Some(0x8a5c07),
        (ThemeId::PulseLight, Role::WarningSoft) => Some(0xf5e9cf),
        (ThemeId::PulseLight, Role::Danger) => Some(0xa52418),
        (ThemeId::PulseLight, Role::DangerSoft) => Some(0xf6dedb),
        (ThemeId::PulseLight, Role::Fluid) => Some(0xb9006d),
        (ThemeId::PulseLight, Role::FluidSoft) => Some(0xffb0ce),
        (ThemeId::PulseLight, Role::FluidFg) => Some(0xffffff),
        (ThemeId::PulseLight, Role::Zone) => None,
        (ThemeId::PulseLight, Role::Depth) => None,
        (ThemeId::PulseLight, Role::CodeKeyword) => Some(0xb9006d),
        (ThemeId::PulseLight, Role::CodeString) => Some(0x1c6b46),
        (ThemeId::PulseLight, Role::CodeNumber) => Some(0x7a5106),
        (ThemeId::PulseLight, Role::CodeComment) => Some(0x59585b),
        (ThemeId::PulseLight, Role::CodeType) => Some(0x930055),
        (ThemeId::PulseDark, Role::Bg) => Some(0x131315),
        (ThemeId::PulseDark, Role::Surface) => Some(0x1d1c1f),
        (ThemeId::PulseDark, Role::SurfaceRaised) => Some(0x28272a),
        (ThemeId::PulseDark, Role::SurfaceSunken) => Some(0x171619),
        (ThemeId::PulseDark, Role::Fg) => Some(0xf0eff4),
        (ThemeId::PulseDark, Role::FgMuted) => Some(0xbbbabe),
        (ThemeId::PulseDark, Role::FgSubtle) => Some(0xa2a1a5),
        (ThemeId::PulseDark, Role::Border) => Some(0x37363a),
        (ThemeId::PulseDark, Role::BorderStrong) => Some(0x6f6e71),
        (ThemeId::PulseDark, Role::Accent) => Some(0xffa5c8),
        (ThemeId::PulseDark, Role::AccentHover) => Some(0xffc4db),
        (ThemeId::PulseDark, Role::AccentFg) => Some(0x2a0016),
        (ThemeId::PulseDark, Role::AccentSoft) => Some(0x3a1a29),
        (ThemeId::PulseDark, Role::AccentLine) => Some(0x6b2c48),
        (ThemeId::PulseDark, Role::Success) => Some(0x55d19a),
        (ThemeId::PulseDark, Role::SuccessSoft) => Some(0x14261e),
        (ThemeId::PulseDark, Role::Warning) => Some(0xe8b45c),
        (ThemeId::PulseDark, Role::WarningSoft) => Some(0x2a2114),
        (ThemeId::PulseDark, Role::Danger) => Some(0xff8a80),
        (ThemeId::PulseDark, Role::DangerSoft) => Some(0x2c1715),
        (ThemeId::PulseDark, Role::Fluid) => Some(0xffa5c8),
        (ThemeId::PulseDark, Role::FluidSoft) => Some(0x6b2c48),
        (ThemeId::PulseDark, Role::FluidFg) => Some(0x2a0016),
        (ThemeId::PulseDark, Role::Zone) => None,
        (ThemeId::PulseDark, Role::Depth) => None,
        (ThemeId::PulseDark, Role::CodeKeyword) => Some(0xffa5c8),
        (ThemeId::PulseDark, Role::CodeString) => Some(0x55d19a),
        (ThemeId::PulseDark, Role::CodeNumber) => Some(0xe8b45c),
        (ThemeId::PulseDark, Role::CodeComment) => Some(0xbbbabe),
        (ThemeId::PulseDark, Role::CodeType) => Some(0xffc4db),
        (ThemeId::MonochromeInk, Role::Bg) => Some(0xffffff),
        (ThemeId::MonochromeInk, Role::Surface) => Some(0xfafaf9),
        (ThemeId::MonochromeInk, Role::SurfaceRaised) => Some(0xffffff),
        (ThemeId::MonochromeInk, Role::SurfaceSunken) => Some(0xf1f1ef),
        (ThemeId::MonochromeInk, Role::Fg) => Some(0x0d0d0d),
        (ThemeId::MonochromeInk, Role::FgMuted) => Some(0x555555),
        (ThemeId::MonochromeInk, Role::FgSubtle) => Some(0x666666),
        (ThemeId::MonochromeInk, Role::Border) => Some(0xdcdcd8),
        (ThemeId::MonochromeInk, Role::BorderStrong) => Some(0x9a9a96),
        (ThemeId::MonochromeInk, Role::Accent) => Some(0x0d0d0d),
        (ThemeId::MonochromeInk, Role::AccentHover) => Some(0x333333),
        (ThemeId::MonochromeInk, Role::AccentFg) => Some(0xffffff),
        (ThemeId::MonochromeInk, Role::AccentSoft) => Some(0xececea),
        (ThemeId::MonochromeInk, Role::AccentLine) => Some(0xbdbdb8),
        (ThemeId::MonochromeInk, Role::Success) => Some(0x1c6b46),
        (ThemeId::MonochromeInk, Role::SuccessSoft) => Some(0xdcece3),
        (ThemeId::MonochromeInk, Role::Warning) => Some(0x8a5c07),
        (ThemeId::MonochromeInk, Role::WarningSoft) => Some(0xf5e9cf),
        (ThemeId::MonochromeInk, Role::Danger) => Some(0xa52418),
        (ThemeId::MonochromeInk, Role::DangerSoft) => Some(0xf6dedb),
        (ThemeId::MonochromeInk, Role::Fluid) => Some(0x0d0d0d),
        (ThemeId::MonochromeInk, Role::FluidSoft) => Some(0xcfcfcb),
        (ThemeId::MonochromeInk, Role::FluidFg) => Some(0xffffff),
        (ThemeId::MonochromeInk, Role::Zone) => None,
        (ThemeId::MonochromeInk, Role::Depth) => None,
        (ThemeId::MonochromeInk, Role::CodeKeyword) => Some(0x0d0d0d),
        (ThemeId::MonochromeInk, Role::CodeString) => Some(0x1c6b46),
        (ThemeId::MonochromeInk, Role::CodeNumber) => Some(0x7a5106),
        (ThemeId::MonochromeInk, Role::CodeComment) => Some(0x555555),
        (ThemeId::MonochromeInk, Role::CodeType) => Some(0x333333),
        (ThemeId::ChromaticFluid, Role::Bg) => Some(0x0f1024),
        (ThemeId::ChromaticFluid, Role::Surface) => Some(0x171833),
        (ThemeId::ChromaticFluid, Role::SurfaceRaised) => Some(0x1f2142),
        (ThemeId::ChromaticFluid, Role::SurfaceSunken) => Some(0x0b0c1c),
        (ThemeId::ChromaticFluid, Role::Fg) => Some(0xf4f1ff),
        (ThemeId::ChromaticFluid, Role::FgMuted) => Some(0xb2acd6),
        (ThemeId::ChromaticFluid, Role::FgSubtle) => Some(0x9f99c9),
        (ThemeId::ChromaticFluid, Role::Border) => Some(0x2a2b52),
        (ThemeId::ChromaticFluid, Role::BorderStrong) => Some(0x454775),
        (ThemeId::ChromaticFluid, Role::Accent) => Some(0xff7a63),
        (ThemeId::ChromaticFluid, Role::AccentHover) => Some(0xff9a88),
        (ThemeId::ChromaticFluid, Role::AccentFg) => Some(0x1b0a06),
        (ThemeId::ChromaticFluid, Role::AccentSoft) => Some(0x2e1a2a),
        (ThemeId::ChromaticFluid, Role::AccentLine) => Some(0x5a2f3a),
        (ThemeId::ChromaticFluid, Role::Success) => Some(0x55d19a),
        (ThemeId::ChromaticFluid, Role::SuccessSoft) => Some(0x14261e),
        (ThemeId::ChromaticFluid, Role::Warning) => Some(0xe8b45c),
        (ThemeId::ChromaticFluid, Role::WarningSoft) => Some(0x2a2114),
        (ThemeId::ChromaticFluid, Role::Danger) => Some(0xff8a80),
        (ThemeId::ChromaticFluid, Role::DangerSoft) => Some(0x2c1715),
        (ThemeId::ChromaticFluid, Role::Fluid) => Some(0x8577ff),
        (ThemeId::ChromaticFluid, Role::FluidSoft) => Some(0xff7a63),
        (ThemeId::ChromaticFluid, Role::FluidFg) => Some(0x0b0820),
        (ThemeId::ChromaticFluid, Role::Zone) => None,
        (ThemeId::ChromaticFluid, Role::Depth) => None,
        (ThemeId::ChromaticFluid, Role::CodeKeyword) => Some(0xff7a63),
        (ThemeId::ChromaticFluid, Role::CodeString) => Some(0x55d19a),
        (ThemeId::ChromaticFluid, Role::CodeNumber) => Some(0xe8b45c),
        (ThemeId::ChromaticFluid, Role::CodeComment) => Some(0xb2acd6),
        (ThemeId::ChromaticFluid, Role::CodeType) => Some(0xa99fff),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role { Bg, Surface, SurfaceRaised, SurfaceSunken, Fg, FgMuted, FgSubtle, Border, BorderStrong, Accent, AccentHover, AccentFg, AccentSoft, AccentLine, Success, SuccessSoft, Warning, WarningSoft, Danger, DangerSoft, Fluid, FluidSoft, FluidFg, Zone, Depth, CodeKeyword, CodeString, CodeNumber, CodeComment, CodeType }

pub const EDITORIAL_LIGHT: Theme = Theme {
    name: "Editorial Light",
    dark: false,
    bg: Rgba::new(0.952941, 0.945098, 0.917647, 1.0),
    surface: Rgba::new(0.984314, 0.980392, 0.964706, 1.0),
    surface_raised: Rgba::new(1.0, 1.0, 1.0, 1.0),
    surface_sunken: Rgba::new(0.92549, 0.917647, 0.87451, 1.0),
    fg: Rgba::new(0.098039, 0.101961, 0.109804, 1.0),
    fg_muted: Rgba::new(0.337255, 0.345098, 0.372549, 1.0),
    fg_subtle: Rgba::new(0.419608, 0.427451, 0.458824, 1.0),
    border: Rgba::new(0.870588, 0.85098, 0.8, 1.0),
    border_strong: Rgba::new(0.764706, 0.737255, 0.666667, 1.0),
    accent: Rgba::new(0.678431, 0.247059, 0.109804, 1.0),
    accent_hover: Rgba::new(0.54902, 0.188235, 0.07451, 1.0),
    accent_fg: Rgba::new(1.0, 0.980392, 0.968627, 1.0),
    accent_soft: Rgba::new(0.956863, 0.890196, 0.854902, 1.0),
    accent_line: Rgba::new(0.886275, 0.764706, 0.705882, 1.0),
    success: Rgba::new(0.109804, 0.419608, 0.27451, 1.0),
    success_soft: Rgba::new(0.862745, 0.92549, 0.890196, 1.0),
    warning: Rgba::new(0.541176, 0.360784, 0.027451, 1.0),
    warning_soft: Rgba::new(0.960784, 0.913725, 0.811765, 1.0),
    danger: Rgba::new(0.647059, 0.141176, 0.094118, 1.0),
    danger_soft: Rgba::new(0.964706, 0.870588, 0.858824, 1.0),
    fluid: Rgba::new(0.678431, 0.247059, 0.109804, 1.0),
    fluid_soft: Rgba::new(0.886275, 0.764706, 0.705882, 1.0),
    fluid_fg: Rgba::new(1.0, 0.980392, 0.968627, 1.0),
    zone: Rgba::new(0.678431, 0.247059, 0.109804, 0.1),
    depth: Rgba::new(0.098039, 0.101961, 0.109804, 0.16),
    code_keyword: Rgba::new(0.678431, 0.247059, 0.109804, 1.0),
    code_string: Rgba::new(0.109804, 0.419608, 0.27451, 1.0),
    code_number: Rgba::new(0.478431, 0.317647, 0.023529, 1.0),
    code_comment: Rgba::new(0.337255, 0.345098, 0.372549, 1.0),
    code_type: Rgba::new(0.54902, 0.188235, 0.07451, 1.0),
};

pub const EDITORIAL_DARK: Theme = Theme {
    name: "Editorial Dark",
    dark: true,
    bg: Rgba::new(0.070588, 0.07451, 0.086275, 1.0),
    surface: Rgba::new(0.098039, 0.101961, 0.117647, 1.0),
    surface_raised: Rgba::new(0.129412, 0.137255, 0.156863, 1.0),
    surface_sunken: Rgba::new(0.05098, 0.054902, 0.062745, 1.0),
    fg: Rgba::new(0.941176, 0.933333, 0.913725, 1.0),
    fg_muted: Rgba::new(0.654902, 0.666667, 0.701961, 1.0),
    fg_subtle: Rgba::new(0.529412, 0.541176, 0.576471, 1.0),
    border: Rgba::new(0.172549, 0.180392, 0.203922, 1.0),
    border_strong: Rgba::new(0.254902, 0.266667, 0.313725, 1.0),
    accent: Rgba::new(1.0, 0.541176, 0.360784, 1.0),
    accent_hover: Rgba::new(1.0, 0.658824, 0.529412, 1.0),
    accent_fg: Rgba::new(0.101961, 0.05098, 0.027451, 1.0),
    accent_soft: Rgba::new(0.164706, 0.101961, 0.070588, 1.0),
    accent_line: Rgba::new(0.290196, 0.172549, 0.109804, 1.0),
    success: Rgba::new(0.333333, 0.819608, 0.603922, 1.0),
    success_soft: Rgba::new(0.078431, 0.14902, 0.117647, 1.0),
    warning: Rgba::new(0.909804, 0.705882, 0.360784, 1.0),
    warning_soft: Rgba::new(0.164706, 0.129412, 0.078431, 1.0),
    danger: Rgba::new(1.0, 0.541176, 0.501961, 1.0),
    danger_soft: Rgba::new(0.172549, 0.090196, 0.082353, 1.0),
    fluid: Rgba::new(1.0, 0.541176, 0.360784, 1.0),
    fluid_soft: Rgba::new(0.290196, 0.172549, 0.109804, 1.0),
    fluid_fg: Rgba::new(0.101961, 0.05098, 0.027451, 1.0),
    zone: Rgba::new(1.0, 0.541176, 0.360784, 0.12),
    depth: Rgba::new(0.0, 0.0, 0.0, 0.6),
    code_keyword: Rgba::new(1.0, 0.541176, 0.360784, 1.0),
    code_string: Rgba::new(0.333333, 0.819608, 0.603922, 1.0),
    code_number: Rgba::new(0.909804, 0.705882, 0.360784, 1.0),
    code_comment: Rgba::new(0.654902, 0.666667, 0.701961, 1.0),
    code_type: Rgba::new(1.0, 0.658824, 0.529412, 1.0),
};

pub const PULSE_LIGHT: Theme = Theme {
    name: "Pulse Light",
    dark: false,
    bg: Rgba::new(0.968627, 0.960784, 0.980392, 1.0),
    surface: Rgba::new(1.0, 1.0, 1.0, 1.0),
    surface_raised: Rgba::new(1.0, 1.0, 1.0, 1.0),
    surface_sunken: Rgba::new(0.941176, 0.937255, 0.956863, 1.0),
    fg: Rgba::new(0.12549, 0.121569, 0.133333, 1.0),
    fg_muted: Rgba::new(0.34902, 0.345098, 0.356863, 1.0),
    fg_subtle: Rgba::new(0.427451, 0.423529, 0.435294, 1.0),
    border: Rgba::new(0.878431, 0.87451, 0.890196, 1.0),
    border_strong: Rgba::new(0.560784, 0.552941, 0.568627, 1.0),
    accent: Rgba::new(0.72549, 0.0, 0.427451, 1.0),
    accent_hover: Rgba::new(0.576471, 0.0, 0.333333, 1.0),
    accent_fg: Rgba::new(1.0, 1.0, 1.0, 1.0),
    accent_soft: Rgba::new(1.0, 0.933333, 0.956863, 1.0),
    accent_line: Rgba::new(1.0, 0.690196, 0.807843, 1.0),
    success: Rgba::new(0.109804, 0.419608, 0.27451, 1.0),
    success_soft: Rgba::new(0.862745, 0.92549, 0.890196, 1.0),
    warning: Rgba::new(0.541176, 0.360784, 0.027451, 1.0),
    warning_soft: Rgba::new(0.960784, 0.913725, 0.811765, 1.0),
    danger: Rgba::new(0.647059, 0.141176, 0.094118, 1.0),
    danger_soft: Rgba::new(0.964706, 0.870588, 0.858824, 1.0),
    fluid: Rgba::new(0.72549, 0.0, 0.427451, 1.0),
    fluid_soft: Rgba::new(1.0, 0.690196, 0.807843, 1.0),
    fluid_fg: Rgba::new(1.0, 1.0, 1.0, 1.0),
    zone: Rgba::new(0.72549, 0.0, 0.427451, 0.08),
    depth: Rgba::new(0.12549, 0.121569, 0.133333, 0.13),
    code_keyword: Rgba::new(0.72549, 0.0, 0.427451, 1.0),
    code_string: Rgba::new(0.109804, 0.419608, 0.27451, 1.0),
    code_number: Rgba::new(0.478431, 0.317647, 0.023529, 1.0),
    code_comment: Rgba::new(0.34902, 0.345098, 0.356863, 1.0),
    code_type: Rgba::new(0.576471, 0.0, 0.333333, 1.0),
};

pub const PULSE_DARK: Theme = Theme {
    name: "Pulse Dark",
    dark: true,
    bg: Rgba::new(0.07451, 0.07451, 0.082353, 1.0),
    surface: Rgba::new(0.113725, 0.109804, 0.121569, 1.0),
    surface_raised: Rgba::new(0.156863, 0.152941, 0.164706, 1.0),
    surface_sunken: Rgba::new(0.090196, 0.086275, 0.098039, 1.0),
    fg: Rgba::new(0.941176, 0.937255, 0.956863, 1.0),
    fg_muted: Rgba::new(0.733333, 0.729412, 0.745098, 1.0),
    fg_subtle: Rgba::new(0.635294, 0.631373, 0.647059, 1.0),
    border: Rgba::new(0.215686, 0.211765, 0.227451, 1.0),
    border_strong: Rgba::new(0.435294, 0.431373, 0.443137, 1.0),
    accent: Rgba::new(1.0, 0.647059, 0.784314, 1.0),
    accent_hover: Rgba::new(1.0, 0.768627, 0.858824, 1.0),
    accent_fg: Rgba::new(0.164706, 0.0, 0.086275, 1.0),
    accent_soft: Rgba::new(0.227451, 0.101961, 0.160784, 1.0),
    accent_line: Rgba::new(0.419608, 0.172549, 0.282353, 1.0),
    success: Rgba::new(0.333333, 0.819608, 0.603922, 1.0),
    success_soft: Rgba::new(0.078431, 0.14902, 0.117647, 1.0),
    warning: Rgba::new(0.909804, 0.705882, 0.360784, 1.0),
    warning_soft: Rgba::new(0.164706, 0.129412, 0.078431, 1.0),
    danger: Rgba::new(1.0, 0.541176, 0.501961, 1.0),
    danger_soft: Rgba::new(0.172549, 0.090196, 0.082353, 1.0),
    fluid: Rgba::new(1.0, 0.647059, 0.784314, 1.0),
    fluid_soft: Rgba::new(0.419608, 0.172549, 0.282353, 1.0),
    fluid_fg: Rgba::new(0.164706, 0.0, 0.086275, 1.0),
    zone: Rgba::new(1.0, 0.647059, 0.784314, 0.12),
    depth: Rgba::new(0.0, 0.0, 0.0, 0.6),
    code_keyword: Rgba::new(1.0, 0.647059, 0.784314, 1.0),
    code_string: Rgba::new(0.333333, 0.819608, 0.603922, 1.0),
    code_number: Rgba::new(0.909804, 0.705882, 0.360784, 1.0),
    code_comment: Rgba::new(0.733333, 0.729412, 0.745098, 1.0),
    code_type: Rgba::new(1.0, 0.768627, 0.858824, 1.0),
};

pub const MONOCHROME_INK: Theme = Theme {
    name: "Monochrome Ink",
    dark: false,
    bg: Rgba::new(1.0, 1.0, 1.0, 1.0),
    surface: Rgba::new(0.980392, 0.980392, 0.976471, 1.0),
    surface_raised: Rgba::new(1.0, 1.0, 1.0, 1.0),
    surface_sunken: Rgba::new(0.945098, 0.945098, 0.937255, 1.0),
    fg: Rgba::new(0.05098, 0.05098, 0.05098, 1.0),
    fg_muted: Rgba::new(0.333333, 0.333333, 0.333333, 1.0),
    fg_subtle: Rgba::new(0.4, 0.4, 0.4, 1.0),
    border: Rgba::new(0.862745, 0.862745, 0.847059, 1.0),
    border_strong: Rgba::new(0.603922, 0.603922, 0.588235, 1.0),
    accent: Rgba::new(0.05098, 0.05098, 0.05098, 1.0),
    accent_hover: Rgba::new(0.2, 0.2, 0.2, 1.0),
    accent_fg: Rgba::new(1.0, 1.0, 1.0, 1.0),
    accent_soft: Rgba::new(0.92549, 0.92549, 0.917647, 1.0),
    accent_line: Rgba::new(0.741176, 0.741176, 0.721569, 1.0),
    success: Rgba::new(0.109804, 0.419608, 0.27451, 1.0),
    success_soft: Rgba::new(0.862745, 0.92549, 0.890196, 1.0),
    warning: Rgba::new(0.541176, 0.360784, 0.027451, 1.0),
    warning_soft: Rgba::new(0.960784, 0.913725, 0.811765, 1.0),
    danger: Rgba::new(0.647059, 0.141176, 0.094118, 1.0),
    danger_soft: Rgba::new(0.964706, 0.870588, 0.858824, 1.0),
    fluid: Rgba::new(0.05098, 0.05098, 0.05098, 1.0),
    fluid_soft: Rgba::new(0.811765, 0.811765, 0.796078, 1.0),
    fluid_fg: Rgba::new(1.0, 1.0, 1.0, 1.0),
    zone: Rgba::new(0.05098, 0.05098, 0.05098, 0.06),
    depth: Rgba::new(0.0, 0.0, 0.0, 0.12),
    code_keyword: Rgba::new(0.05098, 0.05098, 0.05098, 1.0),
    code_string: Rgba::new(0.109804, 0.419608, 0.27451, 1.0),
    code_number: Rgba::new(0.478431, 0.317647, 0.023529, 1.0),
    code_comment: Rgba::new(0.333333, 0.333333, 0.333333, 1.0),
    code_type: Rgba::new(0.2, 0.2, 0.2, 1.0),
};

pub const CHROMATIC_FLUID: Theme = Theme {
    name: "Chromatic Fluid",
    dark: true,
    bg: Rgba::new(0.058824, 0.062745, 0.141176, 1.0),
    surface: Rgba::new(0.090196, 0.094118, 0.2, 1.0),
    surface_raised: Rgba::new(0.121569, 0.129412, 0.258824, 1.0),
    surface_sunken: Rgba::new(0.043137, 0.047059, 0.109804, 1.0),
    fg: Rgba::new(0.956863, 0.945098, 1.0, 1.0),
    fg_muted: Rgba::new(0.698039, 0.67451, 0.839216, 1.0),
    fg_subtle: Rgba::new(0.623529, 0.6, 0.788235, 1.0),
    border: Rgba::new(0.164706, 0.168627, 0.321569, 1.0),
    border_strong: Rgba::new(0.270588, 0.278431, 0.458824, 1.0),
    accent: Rgba::new(1.0, 0.478431, 0.388235, 1.0),
    accent_hover: Rgba::new(1.0, 0.603922, 0.533333, 1.0),
    accent_fg: Rgba::new(0.105882, 0.039216, 0.023529, 1.0),
    accent_soft: Rgba::new(0.180392, 0.101961, 0.164706, 1.0),
    accent_line: Rgba::new(0.352941, 0.184314, 0.227451, 1.0),
    success: Rgba::new(0.333333, 0.819608, 0.603922, 1.0),
    success_soft: Rgba::new(0.078431, 0.14902, 0.117647, 1.0),
    warning: Rgba::new(0.909804, 0.705882, 0.360784, 1.0),
    warning_soft: Rgba::new(0.164706, 0.129412, 0.078431, 1.0),
    danger: Rgba::new(1.0, 0.541176, 0.501961, 1.0),
    danger_soft: Rgba::new(0.172549, 0.090196, 0.082353, 1.0),
    fluid: Rgba::new(0.521569, 0.466667, 1.0, 1.0),
    fluid_soft: Rgba::new(1.0, 0.478431, 0.388235, 1.0),
    fluid_fg: Rgba::new(0.043137, 0.031373, 0.12549, 1.0),
    zone: Rgba::new(0.521569, 0.466667, 1.0, 0.14),
    depth: Rgba::new(0.0, 0.0, 0.0, 0.55),
    code_keyword: Rgba::new(1.0, 0.478431, 0.388235, 1.0),
    code_string: Rgba::new(0.333333, 0.819608, 0.603922, 1.0),
    code_number: Rgba::new(0.909804, 0.705882, 0.360784, 1.0),
    code_comment: Rgba::new(0.698039, 0.67451, 0.839216, 1.0),
    code_type: Rgba::new(0.662745, 0.623529, 1.0, 1.0),
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShapeId { Fluid, Membrane, Capsule, Morph, Editorial }

impl ShapeId {
    pub const fn shape(self) -> &'static Shape {
        match self {
            ShapeId::Fluid => &Shape { radius: Radius::Px(28.0), smoothing: 1.0, attract: 7.0, press: 0.018 },
            ShapeId::Membrane => &Shape { radius: Radius::Px(20.0), smoothing: 0.85, attract: 4.0, press: 0.012 },
            ShapeId::Capsule => &Shape { radius: Radius::Pill, smoothing: 1.0, attract: 3.0, press: 0.045 },
            ShapeId::Morph => &Shape { radius: Radius::Px(22.0), smoothing: 0.9, attract: 4.0, press: 0.012 },
            ShapeId::Editorial => &Shape { radius: Radius::Px(6.0), smoothing: 0.3, attract: 0.0, press: 0.0 },
        }
    }
}

/// Escala de espacio en px (índice 0..=11).
pub const SPACE: [f32; 12] = [0.0, 2.0, 4.0, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0, 64.0, 96.0, 128.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Density { pub control: f32, pub pad_x: f32, pub gap: f32, pub card_pad: f32, pub font_rem: f32 }

pub const DENSITY_COMPACT: Density = Density { control: 34.0, pad_x: 14.0, gap: 8.0, card_pad: 16.0, font_rem: 0.8125 };
pub const DENSITY_COMFORTABLE: Density = Density { control: 44.0, pad_x: 20.0, gap: 14.0, card_pad: 24.0, font_rem: 0.9375 };
pub const DENSITY_SPACIOUS: Density = Density { control: 52.0, pad_x: 26.0, gap: 20.0, card_pad: 32.0, font_rem: 1.0 };

/// Pilas de fuentes (CSS). El compositor usa la primera familia instalada.
pub mod fonts {
    pub const DISPLAY: &str = "'Bricolage Grotesque Variable', 'Bricolage Grotesque', ui-sans-serif, system-ui, sans-serif";
    pub const TEXT: &str = "'Geist Variable', Geist, ui-sans-serif, system-ui, -apple-system, 'Segoe UI', sans-serif";
    pub const MONO: &str = "'Geist Mono Variable', 'Geist Mono', ui-monospace, 'SF Mono', Consolas, monospace";
    pub const SERIF: &str = "'Instrument Serif', 'Iowan Old Style', Georgia, serif";
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MotionPreset { Calm, Flow, Elastic, Viscous, Magnetic, Morph, Spring, Ambient }

impl MotionPreset {
    pub const fn params(self) -> Motion {
        match self {
            MotionPreset::Calm => Motion { spring: Spring { stiffness: 120.0, damping: 26.0, mass: 1.0 }, viscosity: 0.08, deform: 0.04 },
            MotionPreset::Flow => Motion { spring: Spring { stiffness: 170.0, damping: 22.0, mass: 1.0 }, viscosity: 0.04, deform: 0.06 },
            MotionPreset::Elastic => Motion { spring: Spring { stiffness: 380.0, damping: 17.0, mass: 1.0 }, viscosity: 0.0, deform: 0.1 },
            MotionPreset::Viscous => Motion { spring: Spring { stiffness: 90.0, damping: 24.0, mass: 1.0 }, viscosity: 0.18, deform: 0.08 },
            MotionPreset::Magnetic => Motion { spring: Spring { stiffness: 260.0, damping: 26.0, mass: 1.0 }, viscosity: 0.02, deform: 0.12 },
            MotionPreset::Morph => Motion { spring: Spring { stiffness: 140.0, damping: 20.0, mass: 1.0 }, viscosity: 0.06, deform: 0.14 },
            MotionPreset::Spring => Motion { spring: Spring { stiffness: 300.0, damping: 18.0, mass: 1.0 }, viscosity: 0.0, deform: 0.08 },
            MotionPreset::Ambient => Motion { spring: Spring { stiffness: 40.0, damping: 14.0, mass: 1.0 }, viscosity: 0.3, deform: 0.05 },
        }
    }
}

/// Familias de interacción → preset de física.
pub mod motion_family {
    use super::MotionPreset;
    pub const SURFACE: MotionPreset = MotionPreset::Viscous;
    pub const CONTROL: MotionPreset = MotionPreset::Elastic;
    pub const INDICATOR: MotionPreset = MotionPreset::Magnetic;
    pub const CONTENT: MotionPreset = MotionPreset::Calm;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DirectionId { FluidEditorial, LivingMatter, KineticMinimal, Native }

impl DirectionId {
    pub const ALL: [DirectionId; 4] = [DirectionId::FluidEditorial, DirectionId::LivingMatter, DirectionId::KineticMinimal, DirectionId::Native];
    pub const fn slug(self) -> &'static str { match self { DirectionId::FluidEditorial => "fluid-editorial", DirectionId::LivingMatter => "living-matter", DirectionId::KineticMinimal => "kinetic-minimal", DirectionId::Native => "native" } }
    pub const fn direction(self) -> &'static Direction {
        match self {
            DirectionId::FluidEditorial => &Direction { name: "A · Fluid Editorial", surface_shape: ShapeId::Editorial, control_shape: ShapeId::Capsule, content_shape: ShapeId::Editorial, attract: 2.0, press: 0.01, edge: 1.0, edge_active: 1.5, meniscus: 0.0, glow: 0.0, zone: 0.4, gap: 2.0, amplitude: 0.7 },
            DirectionId::LivingMatter => &Direction { name: "B · Living Matter", surface_shape: ShapeId::Fluid, control_shape: ShapeId::Capsule, content_shape: ShapeId::Membrane, attract: 9.0, press: 0.03, edge: 1.25, edge_active: 2.5, meniscus: 0.9, glow: 1.0, zone: 1.0, gap: 14.0, amplitude: 1.3 },
            DirectionId::KineticMinimal => &Direction { name: "C · Kinetic Minimalism", surface_shape: ShapeId::Membrane, control_shape: ShapeId::Capsule, content_shape: ShapeId::Membrane, attract: 5.0, press: 0.02, edge: 0.0, edge_active: 1.0, meniscus: 0.0, glow: 0.0, zone: 0.6, gap: 8.0, amplitude: 1.1 },
            DirectionId::Native => &Direction { name: "NexFluid Native", surface_shape: ShapeId::Membrane, control_shape: ShapeId::Capsule, content_shape: ShapeId::Editorial, attract: 5.0, press: 0.015, edge: 1.0, edge_active: 1.75, meniscus: 0.45, glow: 0.45, zone: 0.75, gap: 10.0, amplitude: 1.0 },
        }
    }
}
