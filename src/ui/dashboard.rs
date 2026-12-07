use crate::charts::{ChartRange, curved_tab_card, genre_donut_chart, notched_kpi_card, score_trend_chart};
use crate::model::AppTab;
use crate::state::AppState;
use crate::theme::{
    GlassTheme, font_num, font_ui, panel_card, prism_btn, staggered_card, with_alpha,
};
use rune::tok::type_;
use rune::{El, Spring, col, el, row, text};

pub fn dashboard_view(s: &AppState, t: &GlassTheme) -> El {
    let entries = &s.config.history;
    let total_count = entries.len();
    let high_count = entries.iter().filter(|e| e.detail.score_f32() >= 9.0).count();
    let scored: Vec<f32> = entries
        .iter()
        .map(|e| e.detail.score_f32())
        .filter(|&sc| sc > 0.0)
        .collect();
    let avg_score = if !scored.is_empty() {
        scored.iter().sum::<f32>() / scored.len() as f32
    } else {
        0.0
    };
    let total_pan: usize = entries.iter().map(|e| e.pan_count).sum();
    let tv_count = entries
        .iter()
        .filter(|e| !e.detail.vod_episodes.is_empty())
        .count();
    let movie_count = total_count.saturating_sub(tv_count);
    let high_pct = if total_count > 0 {
        ((high_count as f32 / total_count as f32) * 100.0).round() as usize
    } else {
        0
    };

    // Row 1: 4 notched KPI cards tinted from the Prism accent/spectrum palette
    let kpi_row = row()
        .key("dash-kpi-row")
        .w_full()
        .gap(12.0)
        .child(staggered_card(
            notched_kpi_card(
                "kpi-total",
                "▤",
                "已生成模板",
                total_count.to_string(),
                "电影作品",
                movie_count.to_string(),
                "剧集作品",
                tv_count.to_string(),
                t.accent,
                t,
                |st: &mut AppState| st.active_tab = AppTab::History,
            ),
            0.0,
            t,
        ))
        .child(staggered_card(
            notched_kpi_card(
                "kpi-avg",
                "★",
                "片单均分",
                format!("{avg_score:.2}"),
                "9.0+ 高分",
                format!("{high_count} 部"),
                "高分占比",
                format!("{high_pct}%"),
                t.warning,
                t,
                |st: &mut AppState| st.active_tab = AppTab::Studio,
            ),
            0.03,
            t,
        ))
        .child(staggered_card(
            notched_kpi_card(
                "kpi-pan",
                "☁",
                "网盘资源数",
                total_pan.to_string(),
                "当前默认",
                st_style_short(s.selected_style),
                "当前代理",
                s.selected_proxy.label().to_string(),
                t.info,
                t,
                |st: &mut AppState| st.active_tab = AppTab::Studio,
            ),
            0.06,
            t,
        ))
        .child(staggered_card(
            notched_kpi_card(
                "kpi-theme",
                "◐",
                "Prism 视觉引擎",
                format!("{:.0}pt", t.blur_sigma),
                "外观主题",
                if s.config.dark_bg {
                    "Obsidian 深色"
                } else {
                    "Porcelain 浅色"
                }
                .to_string(),
                "强调色",
                t.accent_kind.label().to_string(),
                t.success,
                t,
                |st: &mut AppState| st.active_tab = AppTab::Wallpaper,
            ),
            0.09,
            t,
        ));

    // Row 2: Score Trend Area Chart (left) + Recent Activity / Quick Load card (right)
    let trend = staggered_card(
        score_trend_chart(
            entries,
            s.chart_selected_idx,
            s.chart_range,
            t,
            |st: &mut AppState, idx| st.chart_selected_idx = idx,
            |st: &mut AppState| {
                st.chart_range = st.chart_range.next();
                st.chart_selected_idx = 0;
            },
            |st: &mut AppState| st.active_tab = AppTab::Studio,
        ),
        0.10,
        t,
    );

    let recent_card = staggered_card(
        panel_card("dash-recent-card", t, 12.0)
            .grow(1.0)
            .padding(16.0)
            .gap(8.0)
            .child(
                row()
                    .w_full()
                    .center_y()
                    .child(text("最近影视模板").font(font_ui(14.0, 620.0)).color(t.ink))
                    .child(el().grow(1.0))
                    .child(
                        prism_btn("recent-all-btn", "全部记录 ↗", false, t)
                            .h(26.0)
                            .px(10.0)
                            .on_press(|st: &mut AppState| st.active_tab = AppTab::History),
                    ),
            )
            .children(entries.iter().enumerate().take(4).map(|(idx, item)| {
                let is_top = idx == 0;
                let tint = t.spectrum[idx % t.spectrum.len()];
                row()
                    .key(format!("dash-recent-row-{idx}"))
                    .role("button")
                    .w_full()
                    .h(46.0)
                    .px(10.0)
                    .radius(8.0)
                    .continuous_corners()
                    .fill(t.surface_sunken)
                    .border(1.0, t.border_subtle)
                    .hover_fill(t.control_hover)
                    .hover_border(t.accent_border)
                    .press_scale(0.985)
                    .motion(Spring::new(0.22, 0.2))
                    .on_press(move |st: &mut AppState| st.load_history_entry(idx))
                    .child(
                        row()
                            .w_full()
                            .h_full()
                            .center_y()
                            .gap(10.0)
                            .child(
                                row()
                                    .size(30.0, 30.0)
                                    .center()
                                    .radius(8.0)
                                    .fill(if is_top {
                                        t.accent_soft
                                    } else {
                                        with_alpha(tint, 0.14)
                                    })
                                    .child(
                                        text(
                                            item.detail
                                                .vod_name
                                                .chars()
                                                .next()
                                                .unwrap_or('影')
                                                .to_string(),
                                        )
                                        .font(font_ui(13.0, 680.0))
                                        .color(if is_top { t.accent } else { tint }),
                                    ),
                            )
                            .child(
                                col()
                                    .grow(1.0)
                                    .shrink()
                                    .gap(2.0)
                                    .child(
                                        text(item.detail.vod_name.clone())
                                            .font(font_ui(12.5, 600.0))
                                            .color(t.ink)
                                            .truncate(),
                                    )
                                    .child(
                                        text(format!(
                                            "{} · {}",
                                            item.detail.vod_year, item.timestamp
                                        ))
                                        .font(font_ui(11.0, 450.0))
                                        .color(t.ink_muted)
                                        .truncate(),
                                    ),
                            )
                            .child(
                                col()
                                    .gap(1.0)
                                    .child(
                                        text("豆瓣评分")
                                            .font(font_ui(10.0, 450.0))
                                            .color(t.ink_muted),
                                    )
                                    .child(
                                        text(item.detail.vod_score.clone())
                                            .font(font_num(12.5, 650.0))
                                            .color(t.ink),
                                    ),
                            )
                            .child(
                                row()
                                    .size(26.0, 26.0)
                                    .center()
                                    .radius(7.0)
                                    .fill(if is_top { t.accent_solid } else { t.control_bg })
                                    .child(
                                        text("→").font(type_::LABEL).color(if is_top {
                                            t.accent_contrast
                                        } else {
                                            t.ink_secondary
                                        }),
                                    ),
                            ),
                    )
            })),
        0.13,
        t,
    );

    let mid_row = row().w_full().gap(12.0).child(trend).child(recent_card);

    // Row 3: Ranked/Recent Card (left) + Genre Donut Chart (right)
    let folder_card = staggered_card(
        curved_tab_card(
            entries,
            s.folder_tab_idx,
            t,
            |st: &mut AppState, tab| st.folder_tab_idx = tab,
            |st: &mut AppState, idx| st.load_history_entry(idx),
            |st: &mut AppState| st.active_tab = AppTab::History,
        ),
        0.16,
        t,
    );

    let donut_card = staggered_card(
        genre_donut_chart(entries, s.donut_selected_idx, t, |st: &mut AppState, idx| {
            st.donut_selected_idx = idx
        }),
        0.19,
        t,
    );

    let bottom_row = row().w_full().gap(12.0).child(folder_card).child(donut_card);

    col()
        .key("dashboard-page")
        .w_full()
        .gap(12.0)
        .child(kpi_row)
        .child(mid_row)
        .child(bottom_row)
}

fn st_style_short(style: crate::model::TemplateStyle) -> String {
    style.label().to_string()
}

#[allow(dead_code)]
pub fn _chart_range_hint(_: ChartRange) {}
