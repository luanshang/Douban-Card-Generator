use crate::model::{AccentColor, DynamicPreset, WallpaperMode};
use crate::state::AppState;
use crate::theme::{
    GlassTheme, c_rgba, font_num, font_ui, panel_card, prism_btn, staggered_card, sunken_well,
};
use rune::{Color, El, Spring, SurfaceFit, Tx, col, el, row, text};

pub fn wallpaper_view(s: &AppState, t: &GlassTheme) -> El {
    // 1. Appearance Mode (Obsidian Dark / Porcelain Light) + Prism 6-color Accent Swatches
    let accent_row = row()
        .w_full()
        .gap(8.0)
        .children(AccentColor::ALL.into_iter().map(|acc| {
            let active = s.config.accent == acc;
            let (r, g, b) = acc.preview_hex_rgb();
            let dot_col = c_rgba(r, g, b, 1.0);
            row()
                .key(format!("accent-chip-{acc:?}"))
                .role("button")
                .label(acc.label())
                .focusable(true)
                .grow(1.0)
                .h(34.0)
                .px(10.0)
                .gap(8.0)
                .center_y()
                .radius(8.0)
                .continuous_corners()
                .fill(if active { t.accent_soft } else { t.control_bg })
                .border(
                    if active { 1.5 } else { 1.0 },
                    if active { t.accent_border } else { t.border_subtle },
                )
                .hover_fill(if active { t.accent_soft } else { t.control_hover })
                .press_scale(0.97)
                .motion(t.spring_snappy())
                .on_press_tx(move |st: &mut AppState, tx: &mut Tx| {
                    tx.color_motion(Spring::new(0.45, 0.0));
                    st.set_accent(acc);
                })
                .child(el().size(12.0, 12.0).radius(6.0).fill(dot_col))
                .child(
                    text(acc.label())
                        .font(font_ui(12.0, if active { 620.0 } else { 500.0 }))
                        .color(if active { t.ink } else { t.ink_secondary }),
                )
        }));

    let theme_card = staggered_card(
        panel_card("wp-theme-card", t, 12.0)
            .w_full()
            .padding(18.0)
            .gap(14.0)
            .child(
                row()
                    .w_full()
                    .center_y()
                    .child(
                        col()
                            .grow(1.0)
                            .gap(3.0)
                            .child(
                                text("Obsidian 深色 / Porcelain 浅色与强调色主题")
                                    .font(font_ui(15.0, 620.0))
                                    .color(t.ink),
                            )
                            .child(
                                text("双外观体系搭配 6 套强调色语义令牌，主内容区保持实底清晰对比度，侧栏呈现液态磨砂玻璃质感。")
                                    .font(font_ui(12.0, 450.0))
                                    .color(t.ink_secondary),
                            ),
                    )
                    .child(
                        row()
                            .gap(8.0)
                            .child(
                                prism_btn("set-dark-bg", "☾ Obsidian 深色", s.config.dark_bg, t)
                                    .on_press_tx(|st: &mut AppState, tx: &mut Tx| {
                                        tx.color_motion(Spring::new(0.45, 0.0));
                                        st.config.dark_bg = true;
                                        let _ = st.config.save();
                                    }),
                            )
                            .child(
                                prism_btn("set-light-bg", "☀ Porcelain 浅色", !s.config.dark_bg, t)
                                    .on_press_tx(|st: &mut AppState, tx: &mut Tx| {
                                        tx.color_motion(Spring::new(0.45, 0.0));
                                        st.config.dark_bg = false;
                                        let _ = st.config.save();
                                    }),
                            ),
                    ),
            )
            .child(
                col()
                    .w_full()
                    .gap(6.0)
                    .child(text("强调色（Accent Theme）").font(font_ui(11.5, 580.0)).color(t.ink_muted))
                    .child(accent_row),
            ),
        0.0,
        t,
    );

    // 2. Dynamic GPU Wallpapers (6 presets laid out in clean 2 rows × 3 columns)
    let preset_card = |i: usize, preset: DynamicPreset| {
        let active = matches!(&s.config.wallpaper, WallpaperMode::Dynamic(p) if *p == preset);
        let (c1, c2) = preset_swatch_colors(preset, t);
        staggered_card(
            sunken_well(format!("preset-{preset:?}"), t, 10.0)
                .role("button")
                .grow(1.0)
                .padding(12.0)
                .gap(8.0)
                .border(
                    if active { 1.5 } else { 1.0 },
                    if active { t.accent } else { t.border_subtle },
                )
                .hover_fill(t.control_hover)
                .hover_border(t.accent_border)
                .press_scale(0.97)
                .hover_motion(t.spring_snappy(), t.spring_smooth())
                .on_press_tx(move |st: &mut AppState, tx: &mut Tx| {
                    tx.color_motion(Spring::new(0.45, 0.0));
                    st.set_dynamic_wallpaper(preset);
                })
                .child(
                    el().w_full()
                        .h(62.0)
                        .radius(8.0)
                        .continuous_corners()
                        .gradient(c1, c2)
                        .child(
                            row()
                                .pin(None, Some(8.0), Some(8.0), None)
                                .h(20.0)
                                .px(8.0)
                                .center()
                                .radius(6.0)
                                .fill(if active {
                                    t.accent_solid
                                } else {
                                    c_rgba(0, 0, 0, 0.42)
                                })
                                .child(
                                    text(if active { "使用中" } else { "动态" })
                                        .font(font_ui(10.5, 620.0))
                                        .color(if active {
                                            t.accent_contrast
                                        } else {
                                            Color::WHITE
                                        }),
                                ),
                        ),
                )
                .child(text(preset.label()).font(font_ui(12.5, 620.0)).color(t.ink))
                .child(
                    text(preset.subtitle())
                        .w_full()
                        .wrap()
                        .font(font_ui(11.0, 450.0))
                        .color(t.ink_muted),
                ),
            i as f32 * 0.03,
            t,
        )
    };

    let grid_row1 = row()
        .w_full()
        .gap(10.0)
        .children(
            DynamicPreset::ALL[0..3]
                .iter()
                .enumerate()
                .map(|(i, &p)| preset_card(i, p)),
        );
    let grid_row2 = row()
        .w_full()
        .gap(10.0)
        .children(
            DynamicPreset::ALL[3..6]
                .iter()
                .enumerate()
                .map(|(i, &p)| preset_card(i + 3, p)),
        );

    let dynamic_card = staggered_card(
        panel_card("wp-dynamic-card", t, 12.0)
            .w_full()
            .padding(18.0)
            .gap(12.0)
            .child(text("实时 GPU 动态背景氛围场").font(font_ui(15.0, 620.0)).color(t.ink))
            .child(grid_row1)
            .child(grid_row2),
        0.04,
        t,
    );

    // 3. Static Custom Wallpaper & Glass Parameters
    let static_path_label = match &s.config.wallpaper {
        WallpaperMode::StaticFile(p) => format!("当前静态壁纸：{p}"),
        WallpaperMode::Dynamic(_) => {
            "支持直接将 PNG / JPG / WEBP 图片拖入窗口，或点击下方按钮选择本地壁纸".to_string()
        }
    };

    let static_preview = if let Some(px) = &s.static_wallpaper_pixels {
        el().size(128.0, 76.0)
            .radius(8.0)
            .clip_rounded(8.0)
            .border(1.0, t.border_default)
            .pixels_fit(px, SurfaceFit::Fill)
    } else {
        row()
            .size(128.0, 76.0)
            .center()
            .radius(8.0)
            .fill(t.surface_sunken)
            .border(1.0, t.border_default)
            .child(text("拖拽图片到此处").font(font_ui(11.0, 500.0)).color(t.ink_muted))
    };

    let static_card = staggered_card(
        panel_card("wp-static-card", t, 12.0)
            .grow(1.1)
            .padding(18.0)
            .gap(12.0)
            .child(text("自定义静态壁纸").font(font_ui(15.0, 620.0)).color(t.ink))
            .child(
                row()
                    .w_full()
                    .gap(14.0)
                    .center_y()
                    .child(static_preview)
                    .child(
                        col()
                            .grow(1.0)
                            .gap(10.0)
                            .child(
                                text(static_path_label)
                                    .w_full()
                                    .wrap()
                                    .font(font_ui(12.0, 450.0))
                                    .color(t.ink_secondary),
                            )
                            .child(
                                row()
                                    .gap(8.0)
                                    .child(
                                        prism_btn("pick-wp-btn", "选择本地图片...", true, t)
                                            .on_press_tx(|st: &mut AppState, tx: &mut Tx| {
                                                st.pick_static_wallpaper(tx)
                                            }),
                                    )
                                    .child(
                                        prism_btn("reset-dyn-wp", "切回曜石棱镜", false, t)
                                            .on_press(|st: &mut AppState| {
                                                st.set_dynamic_wallpaper(DynamicPreset::ObsidianPrism)
                                            }),
                                    ),
                            ),
                    ),
            ),
        0.08,
        t,
    );

    let glass_card_controls = staggered_card(
        panel_card("wp-glass-knobs", t, 12.0)
            .grow(1.0)
            .padding(18.0)
            .gap(10.0)
            .child(text("侧栏磨砂玻璃与动效参数").font(font_ui(15.0, 620.0)).color(t.ink))
            .child(knob_stepper(
                "侧栏模糊半径 (σ)",
                format!("{:.0} pt", s.config.glass.blur_sigma),
                t,
                |st: &mut AppState| {
                    st.config.glass.blur_sigma = (st.config.glass.blur_sigma - 2.0).max(0.0);
                    let _ = st.config.save();
                },
                |st: &mut AppState| {
                    st.config.glass.blur_sigma = (st.config.glass.blur_sigma + 2.0).min(40.0);
                    let _ = st.config.save();
                },
            ))
            .child(knob_stepper(
                "玻璃通透度 (Alpha)",
                format!("{:.0}%", s.config.glass.glass_alpha * 100.0),
                t,
                |st: &mut AppState| {
                    st.config.glass.glass_alpha = (st.config.glass.glass_alpha - 0.02).max(0.10);
                    let _ = st.config.save();
                },
                |st: &mut AppState| {
                    st.config.glass.glass_alpha = (st.config.glass.glass_alpha + 0.02).min(0.36);
                    let _ = st.config.save();
                },
            ))
            .child(knob_stepper(
                "弹簧与壁纸动效速度",
                format!("{:.1}x", s.config.glass.anim_speed),
                t,
                |st: &mut AppState| {
                    st.config.glass.anim_speed = (st.config.glass.anim_speed - 0.2).max(0.4);
                    let _ = st.config.save();
                },
                |st: &mut AppState| {
                    st.config.glass.anim_speed = (st.config.glass.anim_speed + 0.2).min(2.4);
                    let _ = st.config.save();
                },
            )),
        0.10,
        t,
    );

    col()
        .key("wallpaper-page")
        .w_full()
        .gap(12.0)
        .child(theme_card)
        .child(dynamic_card)
        .child(row().w_full().gap(12.0).child(static_card).child(glass_card_controls))
}

fn preset_swatch_colors(preset: DynamicPreset, t: &GlassTheme) -> (Color, Color) {
    match preset {
        DynamicPreset::ObsidianPrism => (t.accent_solid, t.accent_2),
        DynamicPreset::SunsetSilk => (c_rgba(235, 92, 34, 1.0), c_rgba(110, 38, 66, 1.0)),
        DynamicPreset::AuroraBorealis => (c_rgba(32, 210, 178, 1.0), c_rgba(116, 86, 245, 1.0)),
        DynamicPreset::MidnightObsidian => (c_rgba(30, 41, 59, 1.0), c_rgba(210, 250, 82, 0.75)),
        DynamicPreset::DaylightPrism => (c_rgba(138, 192, 255, 1.0), c_rgba(255, 176, 124, 1.0)),
        DynamicPreset::DynamicWave => (c_rgba(255, 107, 26, 1.0), c_rgba(56, 189, 248, 1.0)),
    }
}

fn knob_stepper(
    label: &str,
    val_text: String,
    t: &GlassTheme,
    on_dec: impl Fn(&mut AppState) + 'static,
    on_inc: impl Fn(&mut AppState) + 'static,
) -> El {
    sunken_well(format!("knob-row-{label}"), t, 8.0)
        .w_full()
        .h(36.0)
        .px(12.0)
        .child(
            row()
                .w_full()
                .h_full()
                .center_y()
                .child(text(label).font(font_ui(12.0, 520.0)).color(t.ink).grow(1.0))
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(
                            row()
                                .key(format!("dec-{label}"))
                                .role("button")
                                .size(26.0, 26.0)
                                .center()
                                .radius(6.0)
                                .fill(t.control_bg)
                                .border(1.0, t.border_default)
                                .hover_fill(t.control_hover)
                                .on_press(on_dec)
                                .child(text("−").font(font_ui(13.0, 700.0)).color(t.ink)),
                        )
                        .child(text(val_text).w(52.0).font(font_num(12.0, 620.0)).color(t.accent))
                        .child(
                            row()
                                .key(format!("inc-{label}"))
                                .role("button")
                                .size(26.0, 26.0)
                                .center()
                                .radius(6.0)
                                .fill(t.control_bg)
                                .border(1.0, t.border_default)
                                .hover_fill(t.control_hover)
                                .on_press(on_inc)
                                .child(text("+").font(font_ui(13.0, 700.0)).color(t.ink)),
                        ),
                ),
        )
}
