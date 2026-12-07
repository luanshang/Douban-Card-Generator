use crate::model::{AccentColor, GlassSettings};
use rune::tok::type_;
use rune::{Color, El, Spring, TextStyle, Transition, col, row, text};

#[derive(Clone, Copy)]
pub struct GlassTheme {
    pub dark: bool,
    pub accent_kind: AccentColor,
    pub bg_base: Color,
    pub bg_scrim: Color,

    // Solid sheet & card surfaces (Obsidian / Porcelain)
    pub surface_sunken: Color,
    pub surface_base: Color,
    pub surface_raised: Color,
    pub surface_overlay: Color,

    // Glass material surfaces (floating sidebar, modals, toasts)
    pub glass_surface: Color,
    pub glass_surface_elevated: Color,
    pub rim_top: Color,
    pub rim_bottom: Color,

    // Borders & dividers
    pub border_subtle: Color,
    pub border_default: Color,
    pub divider: Color,

    // Interactive states & inputs
    pub control_bg: Color,
    pub control_hover: Color,
    pub control_press: Color,
    pub input_bg: Color,
    pub input_border: Color,

    // Typography inks
    pub ink: Color,
    pub ink_secondary: Color,
    pub ink_muted: Color,
    pub shadow_color: Color,

    // Dynamic accent tokens (6 presets × Dark/Light)
    pub accent: Color,
    pub accent_2: Color,
    pub accent_solid: Color,
    pub accent_solid_hover: Color,
    pub accent_contrast: Color,
    pub accent_soft: Color,
    pub accent_border: Color,
    pub accent_glow: Color,
    pub accent_rgb: (u8, u8, u8),

    // Semantic status & Prism 8-color spectrum
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub info: Color,
    pub spectrum: [Color; 8],

    pub blur_sigma: f32,
    pub anim_speed: f32,
}

fn srgb_u8_to_linear(v: u8) -> f32 {
    let s = f32::from(v) / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

pub fn c_rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color {
        r: srgb_u8_to_linear(r),
        g: srgb_u8_to_linear(g),
        b: srgb_u8_to_linear(b),
        a: a.clamp(0.0, 1.0),
    }
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color {
        a: a.clamp(0.0, 1.0),
        ..c
    }
}

impl GlassTheme {
    pub fn new(dark: bool, accent_kind: AccentColor, glass: GlassSettings) -> Self {
        let alpha_scale = (glass.glass_alpha / 0.20).clamp(0.45, 1.85);
        let rim_scale = (glass.border_alpha / 0.18).clamp(0.35, 2.0);

        let (
            bg_base,
            bg_scrim,
            surface_sunken,
            surface_base,
            surface_raised,
            surface_overlay,
            glass_surface,
            glass_surface_elevated,
            rim_top,
            rim_bottom,
            border_subtle,
            border_default,
            divider,
            control_bg,
            control_hover,
            control_press,
            input_bg,
            input_border,
            ink,
            ink_secondary,
            ink_muted,
            shadow_color,
            success,
            warning,
            danger,
            info,
            spectrum,
        ) = if dark {
            (
                c_rgba(7, 8, 11, 1.0),
                c_rgba(3, 4, 8, 0.55),
                c_rgba(9, 10, 14, 1.0),
                c_rgba(13, 14, 19, 1.0),
                c_rgba(20, 21, 28, 1.0),
                c_rgba(26, 27, 35, 1.0),
                c_rgba(18, 19, 27, (0.68 * alpha_scale).min(0.90)),
                c_rgba(22, 23, 32, (0.88 * alpha_scale).min(0.96)),
                c_rgba(220, 226, 255, (0.12 * rim_scale).min(0.32)),
                c_rgba(200, 206, 235, (0.03 * rim_scale).min(0.12)),
                c_rgba(195, 200, 224, 0.055),
                c_rgba(205, 210, 232, 0.095),
                c_rgba(190, 196, 220, 0.045),
                c_rgba(195, 200, 224, 0.045),
                c_rgba(210, 215, 236, 0.08),
                c_rgba(220, 224, 242, 0.11),
                c_rgba(6, 7, 10, 0.58),
                c_rgba(205, 210, 232, 0.09),
                c_rgba(236, 238, 244, 0.98),
                c_rgba(163, 167, 181, 0.92),
                c_rgba(136, 141, 161, 0.88),
                c_rgba(0, 0, 0, 0.48),
                c_rgba(61, 214, 140, 1.0),
                c_rgba(245, 181, 68, 1.0),
                c_rgba(255, 107, 107, 1.0),
                c_rgba(92, 200, 240, 1.0),
                [
                    c_rgba(139, 123, 255, 1.0), // violet
                    c_rgba(106, 140, 255, 1.0), // indigo
                    c_rgba(70, 168, 255, 1.0),  // blue
                    c_rgba(47, 203, 230, 1.0),  // cyan
                    c_rgba(46, 211, 169, 1.0),  // teal
                    c_rgba(122, 214, 106, 1.0), // green
                    c_rgba(242, 193, 78, 1.0),  // amber
                    c_rgba(255, 127, 143, 1.0), // rose
                ],
            )
        } else {
            (
                c_rgba(230, 232, 238, 1.0),
                c_rgba(20, 24, 36, 0.28),
                c_rgba(240, 241, 245, 1.0),
                c_rgba(251, 251, 253, 1.0),
                c_rgba(255, 255, 255, 1.0),
                c_rgba(255, 255, 255, 1.0),
                c_rgba(248, 249, 252, (0.62 * alpha_scale).min(0.88)),
                c_rgba(250, 250, 253, (0.90 * alpha_scale).min(0.98)),
                c_rgba(255, 255, 255, (0.92 * rim_scale).min(0.99)),
                c_rgba(16, 20, 40, (0.08 * rim_scale).min(0.24)),
                c_rgba(16, 20, 40, 0.10),
                c_rgba(16, 20, 40, 0.16),
                c_rgba(16, 20, 40, 0.10),
                c_rgba(16, 20, 40, 0.075),
                c_rgba(16, 20, 40, 0.12),
                c_rgba(16, 20, 40, 0.17),
                c_rgba(255, 255, 255, 0.88),
                c_rgba(16, 20, 40, 0.18),
                c_rgba(17, 19, 24, 0.96),
                c_rgba(74, 79, 92, 0.92),
                c_rgba(94, 99, 115, 0.88),
                c_rgba(16, 20, 40, 0.16),
                c_rgba(10, 125, 80, 1.0),
                c_rgba(154, 88, 0, 1.0),
                c_rgba(196, 47, 53, 1.0),
                c_rgba(10, 112, 160, 1.0),
                [
                    c_rgba(122, 104, 245, 1.0),
                    c_rgba(82, 119, 245, 1.0),
                    c_rgba(42, 143, 240, 1.0),
                    c_rgba(18, 172, 208, 1.0),
                    c_rgba(16, 180, 141, 1.0),
                    c_rgba(76, 180, 60, 1.0),
                    c_rgba(224, 162, 28, 1.0),
                    c_rgba(240, 93, 114, 1.0),
                ],
            )
        };

        let (accent, accent_2, accent_solid, accent_solid_hover, accent_contrast, accent_rgb) =
            match (accent_kind, dark) {
                (AccentColor::Prism, true) => (
                    c_rgba(142, 140, 255, 1.0),
                    c_rgba(95, 180, 255, 1.0),
                    c_rgba(100, 97, 242, 1.0),
                    c_rgba(111, 108, 248, 1.0),
                    Color::WHITE,
                    (124u8, 120u8, 255u8),
                ),
                (AccentColor::Prism, false) => (
                    c_rgba(79, 75, 224, 1.0),
                    c_rgba(47, 143, 240, 1.0),
                    c_rgba(86, 83, 234, 1.0),
                    c_rgba(74, 71, 220, 1.0),
                    Color::WHITE,
                    (86u8, 83u8, 234u8),
                ),
                (AccentColor::Cyan, true) => (
                    c_rgba(79, 211, 238, 1.0),
                    c_rgba(106, 140, 255, 1.0),
                    c_rgba(54, 197, 230, 1.0),
                    c_rgba(82, 208, 236, 1.0),
                    c_rgba(3, 20, 27, 1.0),
                    (54u8, 197u8, 230u8),
                ),
                (AccentColor::Cyan, false) => (
                    c_rgba(10, 120, 153, 1.0),
                    c_rgba(79, 111, 240, 1.0),
                    c_rgba(11, 127, 160, 1.0),
                    c_rgba(9, 113, 144, 1.0),
                    Color::WHITE,
                    (11u8, 127u8, 160u8),
                ),
                (AccentColor::Emerald, true) => (
                    c_rgba(70, 217, 156, 1.0),
                    c_rgba(47, 203, 230, 1.0),
                    c_rgba(47, 196, 137, 1.0),
                    c_rgba(69, 207, 151, 1.0),
                    c_rgba(4, 21, 14, 1.0),
                    (47u8, 196u8, 137u8),
                ),
                (AccentColor::Emerald, false) => (
                    c_rgba(8, 127, 83, 1.0),
                    c_rgba(11, 143, 176, 1.0),
                    c_rgba(8, 127, 83, 1.0),
                    c_rgba(6, 112, 74, 1.0),
                    Color::WHITE,
                    (8u8, 127u8, 83u8),
                ),
                (AccentColor::Amber, true) => (
                    c_rgba(245, 189, 85, 1.0),
                    c_rgba(255, 143, 107, 1.0),
                    c_rgba(242, 181, 74, 1.0),
                    c_rgba(246, 192, 98, 1.0),
                    c_rgba(26, 18, 3, 1.0),
                    (242u8, 181u8, 74u8),
                ),
                (AccentColor::Amber, false) => (
                    c_rgba(163, 95, 0, 1.0),
                    c_rgba(208, 80, 58, 1.0),
                    c_rgba(168, 98, 0, 1.0),
                    c_rgba(150, 87, 0, 1.0),
                    Color::WHITE,
                    (168u8, 98u8, 0u8),
                ),
                (AccentColor::Rose, true) => (
                    c_rgba(255, 138, 165, 1.0),
                    c_rgba(179, 123, 255, 1.0),
                    c_rgba(208, 58, 100, 1.0),
                    c_rgba(218, 74, 114, 1.0),
                    Color::WHITE,
                    (245u8, 92u8, 132u8),
                ),
                (AccentColor::Rose, false) => (
                    c_rgba(196, 45, 88, 1.0),
                    c_rgba(139, 92, 246, 1.0),
                    c_rgba(207, 55, 96, 1.0),
                    c_rgba(188, 44, 84, 1.0),
                    Color::WHITE,
                    (211u8, 58u8, 99u8),
                ),
                (AccentColor::Graphite, true) => (
                    c_rgba(214, 217, 226, 1.0),
                    c_rgba(154, 160, 176, 1.0),
                    c_rgba(230, 232, 238, 1.0),
                    c_rgba(243, 244, 247, 1.0),
                    c_rgba(17, 19, 24, 1.0),
                    (200u8, 204u8, 216u8),
                ),
                (AccentColor::Graphite, false) => (
                    c_rgba(43, 47, 56, 1.0),
                    c_rgba(91, 96, 112, 1.0),
                    c_rgba(31, 34, 41, 1.0),
                    c_rgba(45, 48, 57, 1.0),
                    Color::WHITE,
                    (43u8, 47u8, 56u8),
                ),
            };

        let (ar, ag, ab) = accent_rgb;
        let accent_soft = c_rgba(ar, ag, ab, if dark { 0.14 } else { 0.12 });
        let accent_border = c_rgba(ar, ag, ab, if dark { 0.32 } else { 0.28 });
        let accent_glow = c_rgba(ar, ag, ab, if dark { 0.45 } else { 0.34 });

        Self {
            dark,
            accent_kind,
            bg_base,
            bg_scrim,
            surface_sunken,
            surface_base,
            surface_raised,
            surface_overlay,
            glass_surface,
            glass_surface_elevated,
            rim_top,
            rim_bottom,
            border_subtle,
            border_default,
            divider,
            control_bg,
            control_hover,
            control_press,
            input_bg,
            input_border,
            ink,
            ink_secondary,
            ink_muted,
            shadow_color,
            accent,
            accent_2,
            accent_solid,
            accent_solid_hover,
            accent_contrast,
            accent_soft,
            accent_border,
            accent_glow,
            accent_rgb,
            success,
            warning,
            danger,
            info,
            spectrum,
            blur_sigma: glass.blur_sigma.clamp(0.0, 40.0),
            anim_speed: glass.anim_speed.clamp(0.3, 2.5),
        }
    }

    pub fn spring_snappy(&self) -> Spring {
        Spring::new((0.20 / self.anim_speed).clamp(0.08, 0.5), 0.20)
    }

    pub fn spring_smooth(&self) -> Spring {
        Spring::new((0.32 / self.anim_speed).clamp(0.10, 0.7), 0.14)
    }

    pub fn spring_bouncy(&self) -> Spring {
        Spring::new((0.36 / self.anim_speed).clamp(0.12, 0.8), 0.25)
    }
}

pub fn font_ui(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight)
}

pub fn font_num(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).features("'tnum' 1")
}

/// Solid elevated panel card inside the Obsidian / Porcelain Content Sheet.
pub fn panel_card(key: impl Into<String>, t: &GlassTheme, radius: f32) -> El {
    col()
        .key(key.into())
        .radius(radius)
        .continuous_corners()
        .fill(t.surface_raised)
        .border(1.0, t.border_subtle)
        .shadow(2.0, 10.0, with_alpha(t.shadow_color, if t.dark { 0.30 } else { 0.08 }))
        .motion(t.spring_smooth())
}

/// Recessed input / preview / telemetry well.
pub fn sunken_well(key: impl Into<String>, t: &GlassTheme, radius: f32) -> El {
    col()
        .key(key.into())
        .radius(radius)
        .continuous_corners()
        .fill(t.surface_sunken)
        .border(1.0, t.border_subtle)
        .motion(t.spring_snappy())
}

/// True translucent liquid-glass card (for floating sidebar, modals, toasts).
pub fn glass_card(key: impl Into<String>, t: &GlassTheme, radius: f32) -> El {
    col()
        .key(key.into())
        .radius(radius)
        .continuous_corners()
        .backdrop_blur(t.blur_sigma)
        .fill(t.glass_surface)
        .border_gradient(1.0, t.rim_top, t.rim_bottom)
        .shadow(12.0, 36.0, t.shadow_color)
        .motion(t.spring_smooth())
}

pub fn staggered_card(el: El, delay_sec: f32, t: &GlassTheme) -> El {
    let trans = Transition::opacity()
        .combined(Transition::offset(0.0, 10.0))
        .combined(Transition::scale(0.985));
    el.transition(trans)
        .transition_motion(t.spring_smooth(), t.spring_snappy())
        .enter_delay(delay_sec)
}

/// Prism primary / secondary button (`30px` height, `8px` radius).
pub fn prism_btn(key: impl Into<String>, label: &str, primary: bool, t: &GlassTheme) -> El {
    let fill = if primary { t.accent_solid } else { t.control_bg };
    let text_color = if primary { t.accent_contrast } else { t.ink };
    let hover = if primary {
        t.accent_solid_hover
    } else {
        t.control_hover
    };
    let press = if primary {
        t.accent_solid_hover
    } else {
        t.control_press
    };

    let mut btn = row()
        .key(key.into())
        .role("button")
        .label(label)
        .focusable(true)
        .h(30.0)
        .px(12.0)
        .center()
        .radius(8.0)
        .continuous_corners()
        .fill(fill)
        .hover_fill(hover)
        .press_fill(press)
        .press_scale(0.97)
        .hover_motion(t.spring_snappy(), t.spring_smooth())
        .press_motion(t.spring_snappy(), t.spring_bouncy())
        .motion(t.spring_snappy())
        .child(
            text(label)
                .font(font_ui(12.5, if primary { 620.0 } else { 520.0 }))
                .color(text_color),
        );

    if primary {
        btn = btn.shadow(4.0, 14.0, t.accent_glow);
    } else {
        btn = btn.border(1.0, t.border_default);
    }
    btn
}

/// Borderless square toolbar icon button (`32x32`, `8px` radius).
pub fn tb_icon_btn(
    key: impl Into<String>,
    glyph: &str,
    label: &str,
    active: bool,
    t: &GlassTheme,
) -> El {
    row()
        .key(key.into())
        .role("button")
        .label(label)
        .focusable(true)
        .size(32.0, 32.0)
        .center()
        .radius(8.0)
        .continuous_corners()
        .fill(if active { t.accent_soft } else { Color::TRANSPARENT })
        .hover_fill(if active { t.accent_soft } else { t.control_hover })
        .press_fill(t.control_press)
        .press_scale(0.94)
        .motion(t.spring_snappy())
        .child(
            text(glyph)
                .font(type_::LABEL)
                .color(if active { t.accent } else { t.ink_secondary }),
        )
}

/// Keyboard shortcut keycap badge.
pub fn kbd_chip(label: &str, t: &GlassTheme) -> El {
    row()
        .h(19.0)
        .px(6.0)
        .center()
        .radius(4.0)
        .fill(t.control_bg)
        .border(1.0, t.border_default)
        .child(text(label.to_string()).font(font_ui(10.0, 520.0)).color(t.ink_muted))
}

/// Prism segmented control (`30px` height, `8px` radius, elevated active tab).
pub fn prism_segmented<S: 'static>(
    track_key: &'static str,
    t: &GlassTheme,
    items: impl IntoIterator<Item = (String, &'static str, bool, Box<dyn Fn(&mut S) + 'static>)>,
) -> El {
    row()
        .key(track_key)
        .h(30.0)
        .padding(2.0)
        .gap(2.0)
        .center_y()
        .radius(8.0)
        .continuous_corners()
        .fill(t.control_bg)
        .border(1.0, t.border_subtle)
        .children(items.into_iter().map(|(key, label, active, cb)| {
            let mut item = row()
                .key(key)
                .role("button")
                .label(label)
                .focusable(true)
                .h_full()
                .px(10.0)
                .center()
                .radius(6.0)
                .continuous_corners()
                .fill(if active { t.surface_overlay } else { Color::TRANSPARENT })
                .hover_fill(if active { t.surface_overlay } else { t.control_hover })
                .press_scale(0.96)
                .motion(t.spring_snappy())
                .on_press(move |st: &mut S| cb(st))
                .child(
                    text(label)
                        .font(font_ui(12.0, if active { 620.0 } else { 500.0 }))
                        .color(if active { t.ink } else { t.ink_secondary }),
                );
            if active {
                item = item
                    .border(1.0, t.border_subtle)
                    .shadow(1.0, 4.0, with_alpha(t.shadow_color, if t.dark { 0.35 } else { 0.12 }));
            }
            item
        }))
}

pub fn badge_pill(label: &str, bg: Color, fg: Color) -> El {
    row()
        .h(20.0)
        .px(7.0)
        .center()
        .radius(5.0)
        .continuous_corners()
        .fill(bg)
        .child(text(label).font(font_num(11.0, 620.0)).color(fg))
}
