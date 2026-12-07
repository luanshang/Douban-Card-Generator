use crate::charts::ChartRange;
use crate::model::{AppTab, TemplateStyle};
use crate::state::AppState;
use crate::theme::{
    GlassTheme, font_num, font_ui, kbd_chip, prism_btn, prism_segmented, tb_icon_btn,
};
use rune::{ChromeInsets, El, Spring, Tx, col, el, row, text, text_input};

pub fn toolbar_view(s: &AppState, t: &GlassTheme, insets: ChromeInsets) -> El {
    let fetch_cta = prism_btn("toolbar-fetch-btn", "✦ 一键获取", true, t)
        .on_press(|st: &mut AppState| st.trigger_search());

    let search_box = row()
        .key("search-input-shell")
        .w(290.0)
        .h(30.0)
        .px(10.0)
        .gap(7.0)
        .center_y()
        .radius(8.0)
        .continuous_corners()
        .fill(t.input_bg)
        .border(1.0, t.input_border)
        .child(text("⌕").font(font_ui(13.0, 600.0)).color(t.ink_muted))
        .child(
            text_input(&s.query_edit, font_ui(12.5, 450.0))
                .key("query-input")
                .single_line()
                .grow(1.0)
                .min_w(0.0)
                .placeholder("搜索片名 / 豆瓣ID / 链接...", t.ink_muted)
                .color(t.ink)
                .caret(t.accent, t.accent_soft)
                .on_edit(|st: &mut AppState| &mut st.query_edit)
                .on_submit(|st: &mut AppState, _| st.trigger_search()),
        )
        .child(kbd_chip("Enter", t));

    row()
        .key("sheet-toolbar")
        .w_full()
        .h(52.0)
        .pl(12.0)
        .pr(insets.trailing.max(142.0) + 12.0)
        .center_y()
        .gap(6.0)
        .window_drag()
        .border_sides([0.0, 0.0, 1.0, 0.0], t.divider)
        .child(fetch_cta)
        .child(el().size(1.0, 18.0).mx(4.0).fill(t.border_default))
        .child(
            prism_btn("tb-copy-html", "复制源码", false, t)
                .on_press_tx(|st: &mut AppState, tx: &mut Tx| st.copy_html(tx)),
        )
        .child(
            tb_icon_btn("tb-save-poster", "↓", "保存豆瓣海报到本地", false, t)
                .on_press_tx(|st: &mut AppState, tx: &mut Tx| st.save_poster(tx)),
        )
        .child(
            tb_icon_btn(
                "tb-toggle-src",
                "◧",
                "显示或隐藏 HTML 源码面板",
                s.show_html_source,
                t,
            )
            .on_press(|st: &mut AppState| st.show_html_source = !st.show_html_source),
        )
        .child(
            tb_icon_btn("tb-cycle-wp", "✦", "切换动态壁纸预设", false, t).on_press_tx(
                |st: &mut AppState, tx: &mut Tx| {
                    tx.color_motion(Spring::new(0.45, 0.0));
                    st.cycle_dynamic_preset();
                },
            ),
        )
        .child(el().grow(1.0))
        .child(search_box)
}

pub fn title_row_view(s: &AppState, t: &GlassTheme) -> El {
    let (title, subtitle) = match s.active_tab {
        AppTab::Studio => (
            "模板工作台",
            format!(
                "当前模板：{} · 一键生成论坛卡片 HTML 源码",
                s.selected_style.label()
            ),
        ),
        AppTab::Dashboard => (
            "数据看板",
            format!("共收录 {} 部影视 · 评分分布与类型统计", s.config.history.len()),
        ),
        AppTab::History => (
            "历史记录",
            format!("共 {} 条本地生成模板记录，点击可重新载入编辑", s.config.history.len()),
        ),
        AppTab::Wallpaper => (
            "壁纸与主题",
            format!(
                "{} · 强调色：{}",
                if t.dark { "Obsidian 深色" } else { "Porcelain 浅色" },
                t.accent_kind.label()
            ),
        ),
        AppTab::Settings => (
            "多站设置",
            "配置 OMDb / TMDB API 密钥与默认生成器偏好".to_string(),
        ),
    };

    let right_ctrl = match s.active_tab {
        AppTab::Studio => prism_segmented(
            "title-style-seg",
            t,
            TemplateStyle::ALL.into_iter().map(|style| {
                let active = s.selected_style == style;
                (
                    format!("title-style-{style:?}"),
                    style.label(),
                    active,
                    Box::new(move |st: &mut AppState| {
                        st.selected_style = style;
                        st.refresh_outputs();
                    }) as Box<dyn Fn(&mut AppState) + 'static>,
                )
            }),
        ),
        AppTab::Dashboard => prism_segmented(
            "title-range-seg",
            t,
            [ChartRange::All, ChartRange::Recent6, ChartRange::HighOnly]
                .into_iter()
                .map(|r| {
                    let active = s.chart_range == r;
                    (
                        format!("title-range-{:?}", r as u8),
                        r.label(),
                        active,
                        Box::new(move |st: &mut AppState| {
                            st.chart_range = r;
                            st.chart_selected_idx = 0;
                        }) as Box<dyn Fn(&mut AppState) + 'static>,
                    )
                }),
        ),
        AppTab::Wallpaper => prism_segmented(
            "title-theme-seg",
            t,
            [(true, "Obsidian 深色"), (false, "Porcelain 浅色")]
                .into_iter()
                .map(|(dark, label)| {
                    let active = s.config.dark_bg == dark;
                    (
                        format!("title-theme-{dark}"),
                        label,
                        active,
                        Box::new(move |st: &mut AppState| {
                            if st.config.dark_bg != dark {
                                st.toggle_dark_bg();
                            }
                        }) as Box<dyn Fn(&mut AppState) + 'static>,
                    )
                }),
        ),
        AppTab::History => row()
            .key("title-history-filter-shell")
            .w(230.0)
            .h(30.0)
            .px(10.0)
            .gap(6.0)
            .center_y()
            .radius(8.0)
            .fill(t.input_bg)
            .border(1.0, t.input_border)
            .child(text("⌕").font(font_ui(12.5, 600.0)).color(t.ink_muted))
            .child(
                text_input(&s.history_filter_edit, font_ui(12.0, 450.0))
                    .key("history-filter-input")
                    .single_line()
                    .w_full()
                    .placeholder("筛选片名 / 类型 / ID...", t.ink_muted)
                    .color(t.ink)
                    .caret(t.accent, t.accent_soft)
                    .on_edit(|st: &mut AppState| &mut st.history_filter_edit),
            ),
        AppTab::Settings => prism_btn("title-save-settings", "保存配置 ✓", true, t)
            .on_press(|st: &mut AppState| st.save_settings()),
    };

    row()
        .key("sheet-title-row")
        .w_full()
        .h(58.0)
        .px(20.0)
        .center_y()
        .gap(12.0)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(2.0)
                .child(text(title).font(font_ui(19.0, 650.0)).color(t.ink))
                .child(
                    text(subtitle)
                        .font(font_ui(12.0, 450.0))
                        .color(t.ink_muted)
                        .truncate(),
                ),
        )
        .child(right_ctrl)
}

pub fn status_bar_view(s: &AppState, t: &GlassTheme) -> El {
    let movie_info = s
        .current_detail
        .as_ref()
        .map(|d| format!("{} · 豆瓣 {}", d.vod_name, d.vod_score))
        .unwrap_or_else(|| "尚未加载影视详情".to_string());
    let active_pans = s
        .pan_rows
        .iter()
        .filter(|r| !r.url.text.trim().is_empty())
        .count();
    let mode_label = if t.dark { "Obsidian" } else { "Porcelain" };

    row()
        .key("sheet-status-bar")
        .w_full()
        .h(30.0)
        .px(16.0)
        .gap(12.0)
        .center_y()
        .border_sides([1.0, 0.0, 0.0, 0.0], t.divider)
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(el().size(6.0, 6.0).radius(3.0).fill(t.accent))
                .child(text(movie_info).font(font_ui(11.5, 500.0)).color(t.ink_secondary)),
        )
        .child(text("·").font(font_ui(11.5, 500.0)).color(t.ink_muted))
        .child(
            text(format!("{} · 网盘 {} 条", s.selected_style.label(), active_pans))
                .font(font_num(11.5, 450.0))
                .color(t.ink_muted),
        )
        .child(el().grow(1.0))
        .child(
            row()
                .gap(6.0)
                .center_y()
                .child(el().size(7.0, 7.0).radius(3.5).fill(t.accent_solid))
                .child(
                    text(format!("{mode_label} · {}", t.accent_kind.label()))
                        .font(font_ui(11.5, 500.0))
                        .color(t.ink_secondary),
                ),
        )
        .child(text("·").font(font_ui(11.5, 500.0)).color(t.ink_muted))
        .child(
            text(format!("历史 {} 条", s.config.history.len()))
                .font(font_num(11.5, 450.0))
                .color(t.ink_muted),
        )
        .child(text("·").font(font_ui(11.5, 500.0)).color(t.ink_muted))
        .child(
            text("API 就绪")
                .font(font_ui(11.5, 550.0))
                .color(t.success),
        )
}
