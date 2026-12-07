use crate::model::{DynamicPreset, WallpaperMode};
use crate::theme::{GlassTheme, c_rgba};
use rune::{Color, El, LoopSpec, Path, Pixels, Shape, SurfaceFit, canvas_with, el, oklch};

pub fn wallpaper_layer(
    mode: &WallpaperMode,
    static_pixels: Option<&Pixels>,
    t: &GlassTheme,
    time_sec: f64,
    reduced_motion: bool,
) -> El {
    let phase = if reduced_motion {
        0.0
    } else {
        (time_sec as f32) * t.anim_speed
    };

    let mut root = el()
        .key("wallpaper-root")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(t.bg_base)
        .motion(t.spring_smooth());

    match mode {
        WallpaperMode::StaticFile(_) => {
            if let Some(px) = static_pixels {
                root = root
                    .child(
                        el().key("wallpaper-static-img")
                            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                            .pixels_fit(px, SurfaceFit::Fill),
                    )
                    .child(
                        el().key("wallpaper-static-scrim")
                            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                            .fill(t.bg_scrim),
                    );
                return root;
            }
            // Fallback to dynamic if static file failed or isn't loaded yet
            root = build_dynamic_wallpaper(DynamicPreset::ObsidianPrism, t, phase, reduced_motion);
        }
        WallpaperMode::Dynamic(preset) => {
            root = build_dynamic_wallpaper(*preset, t, phase, reduced_motion);
        }
    }

    root
}

fn build_dynamic_wallpaper(
    preset: DynamicPreset,
    t: &GlassTheme,
    phase: f32,
    reduced_motion: bool,
) -> El {
    let dark = t.dark;

    if preset == DynamicPreset::ObsidianPrism {
        let (ar, ag, ab) = t.accent_rgb;
        let canvas = if dark {
            c_rgba(7, 8, 11, 1.0)
        } else {
            c_rgba(230, 232, 238, 1.0)
        };
        let ambient_1 = c_rgba(ar, ag, ab, if dark { 0.24 } else { 0.18 });
        let ambient_2 = c_rgba(47, 203, 230, if dark { 0.12 } else { 0.14 });
        let ambient_3 = c_rgba(255, 127, 143, if dark { 0.06 } else { 0.08 });

        let p1 = [
            0.04 + 0.05 * (phase * 0.27).sin(),
            0.05 + 0.05 * (phase * 0.21).cos(),
        ];
        let p2 = [
            0.06 + 0.05 * (phase * 0.23 + 1.1).cos(),
            0.94 + 0.04 * (phase * 0.19 + 0.6).sin(),
        ];
        let p3 = [
            0.54 + 0.08 * (phase * 0.17 + 2.0).sin(),
            1.02 + 0.04 * (phase * 0.25 + 1.4).cos(),
        ];

        let mut bg = el()
            .key("wallpaper-obsidian-prism")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(canvas)
            .child(
                el().key("prism-orb-1")
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radial_gradient(p1, [640.0, 500.0], [(0.0, ambient_1), (1.0, Color::TRANSPARENT)]),
            )
            .child(
                el().key("prism-orb-2")
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radial_gradient(p2, [500.0, 460.0], [(0.0, ambient_2), (1.0, Color::TRANSPARENT)]),
            )
            .child(
                el().key("prism-orb-3")
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radial_gradient(p3, [460.0, 380.0], [(0.0, ambient_3), (1.0, Color::TRANSPARENT)]),
            );

        if !reduced_motion {
            bg = bg.child(
                el().key("wallpaper-clock-tick")
                    .absolute(-10.0, -10.0)
                    .size(2.0, 2.0)
                    .opacity(0.01)
                    .looping(LoopSpec::rotation(12.0)),
            );
        }
        return bg;
    }

    // Select harmonic palette tuned for dark vs light background while keeping dynamic glow alive
    let (base_top, base_bot, orb_a, orb_b, orb_c, orb_d) = match (preset, dark) {
        (DynamicPreset::ObsidianPrism, _) => unreachable!(),
        (DynamicPreset::SunsetSilk, true) => (
            c_rgba(18, 14, 22, 1.0),
            c_rgba(26, 16, 14, 1.0),
            c_rgba(235, 92, 34, 0.42),
            c_rgba(128, 42, 68, 0.38),
            c_rgba(44, 72, 74, 0.36),
            c_rgba(255, 138, 61, 0.24),
        ),
        (DynamicPreset::SunsetSilk, false) => (
            c_rgba(244, 236, 232, 1.0),
            c_rgba(232, 236, 246, 1.0),
            c_rgba(255, 148, 92, 0.42),
            c_rgba(244, 168, 192, 0.36),
            c_rgba(148, 198, 226, 0.38),
            c_rgba(255, 206, 152, 0.40),
        ),
        (DynamicPreset::AuroraBorealis, true) => (
            c_rgba(10, 18, 28, 1.0),
            c_rgba(14, 14, 30, 1.0),
            c_rgba(32, 210, 178, 0.36),
            c_rgba(116, 86, 245, 0.38),
            c_rgba(56, 189, 248, 0.32),
            c_rgba(255, 107, 26, 0.16),
        ),
        (DynamicPreset::AuroraBorealis, false) => (
            c_rgba(226, 246, 244, 1.0),
            c_rgba(236, 234, 252, 1.0),
            c_rgba(92, 224, 196, 0.40),
            c_rgba(164, 144, 250, 0.36),
            c_rgba(116, 204, 252, 0.40),
            c_rgba(255, 178, 128, 0.24),
        ),
        (DynamicPreset::MidnightObsidian, true) => (
            c_rgba(12, 14, 20, 1.0),
            c_rgba(18, 20, 28, 1.0),
            c_rgba(59, 130, 246, 0.24),
            c_rgba(210, 250, 82, 0.14),
            c_rgba(100, 116, 139, 0.20),
            c_rgba(255, 107, 26, 0.12),
        ),
        (DynamicPreset::MidnightObsidian, false) => (
            c_rgba(234, 238, 246, 1.0),
            c_rgba(224, 230, 242, 1.0),
            c_rgba(124, 172, 248, 0.36),
            c_rgba(196, 236, 120, 0.28),
            c_rgba(176, 190, 214, 0.36),
            c_rgba(255, 168, 118, 0.22),
        ),
        (DynamicPreset::DaylightPrism, true) => (
            c_rgba(20, 24, 36, 1.0),
            c_rgba(28, 22, 34, 1.0),
            c_rgba(96, 165, 250, 0.34),
            c_rgba(251, 146, 60, 0.30),
            c_rgba(192, 132, 252, 0.28),
            c_rgba(45, 212, 191, 0.22),
        ),
        (DynamicPreset::DaylightPrism, false) => (
            c_rgba(242, 246, 254, 1.0),
            c_rgba(252, 244, 238, 1.0),
            c_rgba(138, 192, 255, 0.45),
            c_rgba(255, 176, 124, 0.42),
            c_rgba(212, 176, 252, 0.36),
            c_rgba(116, 228, 212, 0.32),
        ),
        (DynamicPreset::DynamicWave, true) => (
            c_rgba(15, 16, 24, 1.0),
            c_rgba(24, 18, 28, 1.0),
            c_rgba(255, 107, 26, 0.32),
            c_rgba(56, 189, 248, 0.28),
            c_rgba(168, 85, 247, 0.24),
            c_rgba(251, 191, 36, 0.16),
        ),
        (DynamicPreset::DynamicWave, false) => (
            c_rgba(238, 242, 250, 1.0),
            c_rgba(248, 238, 234, 1.0),
            c_rgba(255, 152, 92, 0.38),
            c_rgba(122, 206, 252, 0.38),
            c_rgba(198, 156, 248, 0.30),
            c_rgba(252, 214, 128, 0.30),
        ),
    };

    // Smooth sinusoidal orbital coordinates in [0.0..1.0]
    let p1 = [
        0.18 + 0.10 * (phase * 0.37).sin(),
        0.24 + 0.11 * (phase * 0.29).cos(),
    ];
    let p2 = [
        0.82 + 0.09 * (phase * 0.31 + 1.4).cos(),
        0.28 + 0.12 * (phase * 0.23 + 0.7).sin(),
    ];
    let p3 = [
        0.52 + 0.14 * (phase * 0.21 + 2.3).sin(),
        0.78 + 0.09 * (phase * 0.33 + 1.1).cos(),
    ];
    let p4 = [
        0.86 + 0.08 * (phase * 0.41 + 3.1).sin(),
        0.76 + 0.10 * (phase * 0.27 + 2.0).cos(),
    ];

    let mut bg = el()
        .key("wallpaper-dynamic-bg")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .gradient(base_top, base_bot)
        .child(
            el().key("orb-1")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radial_gradient(p1, [480.0, 380.0], [(0.0, orb_a), (1.0, Color::TRANSPARENT)]),
        )
        .child(
            el().key("orb-2")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radial_gradient(p2, [520.0, 420.0], [(0.0, orb_b), (1.0, Color::TRANSPARENT)]),
        )
        .child(
            el().key("orb-3")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radial_gradient(p3, [540.0, 360.0], [(0.0, orb_c), (1.0, Color::TRANSPARENT)]),
        )
        .child(
            el().key("orb-4")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radial_gradient(p4, [420.0, 340.0], [(0.0, orb_d), (1.0, Color::TRANSPARENT)]),
        );

    if preset == DynamicPreset::DynamicWave || preset == DynamicPreset::SunsetSilk {
        let wave_color_1 = oklch(if dark { 0.66 } else { 0.72 }, 0.16, 34.0);
        let wave_color_2 = oklch(if dark { 0.62 } else { 0.68 }, 0.14, 215.0);
        let wave_a = Color { a: if dark { 0.18 } else { 0.22 }, ..wave_color_1 };
        let wave_b = Color { a: if dark { 0.14 } else { 0.18 }, ..wave_color_2 };

        bg = bg.child(
            canvas_with(move |[w, h], _| {
                if w <= 1.0 || h <= 1.0 {
                    return Shape::new();
                }
                let s1 = (phase * 0.7).sin() * 48.0;
                let c1 = (phase * 0.55).cos() * 42.0;
                let ribbon1 = Path::new()
                    .move_to([0.0, h * 0.68 + s1])
                    .cubic_to(
                        [w * 0.30, h * 0.48 - c1],
                        [w * 0.68, h * 0.86 + s1],
                        [w, h * 0.54 - c1],
                    )
                    .line_to([w, h])
                    .line_to([0.0, h])
                    .close();

                let ribbon2 = Path::new()
                    .move_to([0.0, h * 0.78 - c1])
                    .cubic_to(
                        [w * 0.38, h * 0.92 + s1],
                        [w * 0.70, h * 0.52 - s1],
                        [w, h * 0.72 + c1],
                    )
                    .line_to([w, h])
                    .line_to([0.0, h])
                    .close();

                Shape::new()
                    .fill_path(&ribbon1, wave_a)
                    .fill_path(&ribbon2, wave_b)
                    .view_box(w, h)
            })
            .key("wallpaper-waves")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)),
        );
    }

    // Subtle 1px ticker loop keeps frames animating smoothly for dynamic wallpaper
    if !reduced_motion {
        bg = bg.child(
            el().key("wallpaper-clock-tick")
                .absolute(-10.0, -10.0)
                .size(2.0, 2.0)
                .opacity(0.01)
                .looping(LoopSpec::rotation(12.0)),
        );
    }

    bg
}
