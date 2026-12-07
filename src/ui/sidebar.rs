use crate::model::{AppTab, TemplateStyle};
use crate::state::AppState;
use crate::theme::{GlassTheme, c_rgba, font_num, font_ui, kbd_chip, tb_icon_btn, with_alpha};
use rune::{Color, El, LineCap, Path, ScrollSpec, Shape, Spring, Tx, canvas_with, col, el, row, text};

pub fn sidebar_view(s: &AppState, t: &GlassTheme) -> El {
    let brand = row()
        .key("sidebar-brand")
        .w_full()
        .h(52.0)
        .px(12.0)
        .gap(10.0)
        .center_y()
        .window_drag()
        .child(
            row()
                .size(30.0, 30.0)
                .center()
                .radius(9.0)
                .continuous_corners()
                .gradient(c_rgba(42, 43, 58, 1.0), c_rgba(12, 13, 20, 1.0))
                .border(1.0, c_rgba(255, 255, 255, 0.14))
                .shadow(2.0, 8.0, c_rgba(0, 0, 0, 0.35))
                .child(text("豆").font(font_ui(15.0, 750.0)).color(t.accent)),
        )
        .child(
            text("Douban Glass")
                .font(font_ui(14.5, 680.0))
                .color(t.ink)
                .grow(1.0),
        )
        .child(kbd_chip("PRISM", t));

    let hist_count = s.config.history.len();

    let nav_list = col()
        .key("sidebar-nav")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(8.0)
        .py(2.0)
        .gap(2.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(side_nav_item(
            "nav-studio",
            "✦",
            "模板工作台",
            None,
            s.active_tab == AppTab::Studio,
            t,
            |st| st.active_tab = AppTab::Studio,
        ))
        .child(side_nav_item(
            "nav-dashboard",
            "◔",
            "数据看板",
            None,
            s.active_tab == AppTab::Dashboard,
            t,
            |st| st.active_tab = AppTab::Dashboard,
        ))
        .child(side_nav_item(
            "nav-history",
            "◷",
            "历史记录",
            Some(hist_count.to_string()),
            s.active_tab == AppTab::History,
            t,
            |st| st.active_tab = AppTab::History,
        ))
        .child(section_caption("模板风格", t))
        .children(TemplateStyle::ALL.into_iter().map(|style| {
            let active = s.selected_style == style;
            side_style_item(style, active, t)
        }))
        .child(section_caption("外观与配置", t))
        .child(side_nav_item_dot(
            "nav-wallpaper",
            "◈",
            "壁纸与主题",
            s.active_tab == AppTab::Wallpaper,
            t.accent_solid,
            t,
            |st| st.active_tab = AppTab::Wallpaper,
        ))
        .child(side_nav_item(
            "nav-settings",
            "⚙",
            "多站设置",
            None,
            s.active_tab == AppTab::Settings,
            t,
            |st| st.active_tab = AppTab::Settings,
        ));

    let speed_card = telemetry_card(s, t);

    let is_busy = s.loading_label.is_some();
    let status_label = s
        .loading_label
        .as_deref()
        .unwrap_or("豆瓣接口就绪");

    let footer = row()
        .key("sidebar-footer")
        .w_full()
        .h(40.0)
        .px(8.0)
        .pb(6.0)
        .gap(4.0)
        .center_y()
        .child(
            row()
                .grow(1.0)
                .shrink()
                .h(30.0)
                .px(8.0)
                .gap(7.0)
                .center_y()
                .radius(8.0)
                .child(
                    el().size(6.0, 6.0)
                        .radius(3.0)
                        .fill(if is_busy { t.accent } else { t.success }),
                )
                .child(
                    text(status_label)
                        .font(font_ui(11.5, 500.0))
                        .color(t.ink_secondary)
                        .truncate(),
                ),
        )
        .child(
            tb_icon_btn(
                "side-theme-btn",
                if t.dark { "☀" } else { "☾" },
                "切换深色或浅色背景",
                false,
                t,
            )
            .on_press_tx(|st: &mut AppState, tx: &mut Tx| {
                tx.color_motion(Spring::new(0.45, 0.0));
                st.toggle_dark_bg();
            }),
        )
        .child(
            tb_icon_btn("side-accent-btn", "◈", "切换强调色主题", false, t).on_press_tx(
                |st: &mut AppState, tx: &mut Tx| {
                    tx.color_motion(Spring::new(0.45, 0.0));
                    st.cycle_accent();
                },
            ),
        )
        .child(
            tb_icon_btn(
                "side-settings-btn",
                "⚙",
                "多站设置",
                s.active_tab == AppTab::Settings,
                t,
            )
            .on_press(|st: &mut AppState| st.active_tab = AppTab::Settings),
        );

    col()
        .key("prism-sidebar")
        .w(228.0)
        .h_full()
        .radius(14.0)
        .continuous_corners()
        .backdrop_blur(t.blur_sigma)
        .fill(t.glass_surface)
        .border_gradient(1.0, t.rim_top, t.rim_bottom)
        .shadow(12.0, 36.0, t.shadow_color)
        .child(brand)
        .child(nav_list)
        .child(speed_card)
        .child(footer)
}

fn section_caption(label: &'static str, t: &GlassTheme) -> El {
    row()
        .w_full()
        .pt(12.0)
        .pb(4.0)
        .px(10.0)
        .child(text(label).font(font_ui(10.5, 650.0)).color(t.ink_muted))
}

fn side_nav_item(
    key: &'static str,
    glyph: &'static str,
    label: &'static str,
    count_badge: Option<String>,
    active: bool,
    t: &GlassTheme,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    let mut item = row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .w_full()
        .h(30.0)
        .px(10.0)
        .gap(10.0)
        .center_y()
        .radius(8.0)
        .continuous_corners()
        .fill(if active { t.accent_soft } else { Color::TRANSPARENT })
        .hover_fill(if active { t.accent_soft } else { t.control_hover })
        .press_scale(0.98)
        .motion(t.spring_snappy())
        .on_press(on_press)
        .child(
            text(glyph)
                .font(font_ui(13.0, 600.0))
                .color(if active { t.accent } else { t.ink_muted }),
        )
        .child(
            text(label)
                .font(font_ui(13.0, if active { 600.0 } else { 500.0 }))
                .color(if active { t.ink } else { t.ink_secondary })
                .grow(1.0)
                .truncate(),
        );

    if active {
        item = item.border(1.0, t.accent_border);
    }
    if let Some(count) = count_badge {
        item = item.child(
            text(count)
                .font(font_num(11.0, 520.0))
                .color(if active { t.ink_secondary } else { t.ink_muted }),
        );
    }
    item
}

fn side_nav_item_dot(
    key: &'static str,
    glyph: &'static str,
    label: &'static str,
    active: bool,
    dot_color: Color,
    t: &GlassTheme,
    on_press: impl Fn(&mut AppState) + 'static,
) -> El {
    let mut item = row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .w_full()
        .h(30.0)
        .px(10.0)
        .gap(10.0)
        .center_y()
        .radius(8.0)
        .continuous_corners()
        .fill(if active { t.accent_soft } else { Color::TRANSPARENT })
        .hover_fill(if active { t.accent_soft } else { t.control_hover })
        .press_scale(0.98)
        .motion(t.spring_snappy())
        .on_press(on_press)
        .child(
            text(glyph)
                .font(font_ui(13.0, 600.0))
                .color(if active { t.accent } else { t.ink_muted }),
        )
        .child(
            text(label)
                .font(font_ui(13.0, if active { 600.0 } else { 500.0 }))
                .color(if active { t.ink } else { t.ink_secondary })
                .grow(1.0)
                .truncate(),
        )
        .child(el().size(8.0, 8.0).radius(4.0).fill(dot_color));

    if active {
        item = item.border(1.0, t.accent_border);
    }
    item
}

fn side_style_item(style: TemplateStyle, active: bool, t: &GlassTheme) -> El {
    let mut r = row()
        .key(format!("side-style-{style:?}"))
        .role("button")
        .label(style.label())
        .focusable(true)
        .w_full()
        .h(28.0)
        .px(10.0)
        .gap(10.0)
        .center_y()
        .radius(8.0)
        .continuous_corners()
        .fill(if active { t.accent_soft } else { Color::TRANSPARENT })
        .hover_fill(if active { t.accent_soft } else { t.control_hover })
        .press_scale(0.98)
        .motion(t.spring_snappy())
        .on_press(move |st: &mut AppState| {
            st.selected_style = style;
            st.refresh_outputs();
            st.active_tab = AppTab::Studio;
        })
        .child(
            el().size(6.0, 6.0)
                .radius(3.0)
                .fill(if active { t.accent } else { with_alpha(t.ink_muted, 0.55) }),
        )
        .child(
            text(style.label())
                .font(font_ui(12.5, if active { 600.0 } else { 500.0 }))
                .color(if active { t.ink } else { t.ink_secondary })
                .grow(1.0)
                .truncate(),
        );

    if active {
        r = r.border(1.0, t.accent_border);
    }
    r
}

fn telemetry_card(s: &AppState, t: &GlassTheme) -> El {
    let entries = &s.config.history;
    let total = entries.len();
    let high_count = entries.iter().filter(|e| e.detail.score_f32() >= 9.0).count();
    let pan_total: usize = entries.iter().map(|e| e.pan_count).sum();

    let scored: Vec<f32> = entries
        .iter()
        .map(|e| e.detail.score_f32())
        .filter(|&sc| sc > 0.0)
        .collect();

    let has_current_score = s
        .current_detail
        .as_ref()
        .is_some_and(|d| !d.vod_score.trim().is_empty() && d.vod_score.trim() != "暂无");
    let hero_label = if has_current_score {
        "当前豆瓣评分"
    } else {
        "片单平均评分"
    };

    let hero_score = if has_current_score {
        s.current_detail
            .as_ref()
            .map(|d| d.vod_score.trim().to_string())
            .unwrap_or_else(|| "—".to_string())
    } else if !scored.is_empty() {
        let avg = scored.iter().sum::<f32>() / scored.len() as f32;
        format!("{avg:.1}")
    } else {
        "—".to_string()
    };

    let mut scores: Vec<f32> = scored
        .into_iter()
        .take(10)
        .map(|sc| sc.clamp(5.5, 10.0))
        .collect();
    if scores.len() < 2 {
        scores = vec![8.2, 8.7, 8.4, 9.1, 8.8, 9.5, 9.2, 9.7];
    } else {
        scores.reverse();
    }

    let stroke_col = t.accent;
    let fill_col = with_alpha(t.accent, if t.dark { 0.16 } else { 0.13 });
    let sparkline = canvas_with(move |[w, h], _| {
        if w < 12.0 || h < 8.0 || scores.len() < 2 {
            return Shape::new();
        }
        let n = scores.len();
        let coords: Vec<[f32; 2]> = scores
            .iter()
            .enumerate()
            .map(|(i, &val)| {
                let x = w * (i as f32 / (n - 1) as f32);
                let norm = ((val - 6.0) / 4.0).clamp(0.10, 0.92);
                let y = h * (1.0 - norm);
                [x, y]
            })
            .collect();

        let mut line = Path::new().move_to(coords[0]);
        let mut area = Path::new().move_to([0.0, h]).line_to(coords[0]);
        for i in 0..coords.len() - 1 {
            let p0 = coords[i];
            let p1 = coords[i + 1];
            let mx = (p0[0] + p1[0]) * 0.5;
            line = line.cubic_to([mx, p0[1]], [mx, p1[1]], p1);
            area = area.cubic_to([mx, p0[1]], [mx, p1[1]], p1);
        }
        area = area.line_to([coords[coords.len() - 1][0], h]).close();

        Shape::new()
            .fill_path(&area, fill_col)
            .stroke_path(&line, 1.8, LineCap::Round, stroke_col)
            .view_box(w, h)
    })
    .key("sidebar-sparkline")
    .w_full()
    .h(28.0);

    let spectrum_bar = row()
        .w_full()
        .h(3.0)
        .gap(2.0)
        .children(t.spectrum.into_iter().map(|col| {
            el().grow(1.0).h(3.0).radius(1.5).fill(with_alpha(col, 0.85))
        }));

    let card_bg = if t.dark {
        c_rgba(0, 0, 0, 0.24)
    } else {
        c_rgba(255, 255, 255, 0.58)
    };

    col()
        .key("sidebar-telemetry")
        .mx(8.0)
        .mb(8.0)
        .padding(11.0)
        .gap(6.0)
        .radius(11.0)
        .continuous_corners()
        .fill(card_bg)
        .border(1.0, t.border_subtle)
        .child(
            row()
                .w_full()
                .center_y()
                .child(text(hero_label).font(font_ui(10.5, 600.0)).color(t.ink_muted))
                .child(el().grow(1.0))
                .child(
                    row()
                        .h(18.0)
                        .px(6.0)
                        .center()
                        .radius(5.0)
                        .fill(t.accent_soft)
                        .child(
                            text(format!("{high_count} 部 9.0+"))
                                .font(font_num(10.0, 620.0))
                                .color(t.accent),
                        ),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(4.0)
                .center_y()
                .child(text(hero_score).font(font_num(22.0, 650.0)).color(t.ink))
                .child(text("/ 10").font(font_num(11.5, 500.0)).color(t.ink_muted)),
        )
        .child(sparkline)
        .child(spectrum_bar)
        .child(
            row()
                .w_full()
                .child(
                    text(format!("片单 {total} 部"))
                        .font(font_num(10.5, 500.0))
                        .color(t.ink_muted),
                )
                .child(el().grow(1.0))
                .child(
                    text(format!("网盘 {pan_total} 条"))
                        .font(font_num(10.5, 500.0))
                        .color(t.ink_secondary),
                ),
        )
}
