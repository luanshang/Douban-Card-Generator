use crate::state::AppState;
use crate::theme::{
    GlassTheme, badge_pill, font_num, font_ui, panel_card, prism_btn, staggered_card, with_alpha,
};
use rune::{El, Tx, col, row, text};

pub fn history_view(s: &AppState, t: &GlassTheme) -> El {
    let filter = s.history_filter_edit.text.trim().to_lowercase();
    let items: Vec<(usize, &_)> = s
        .config
        .history
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            filter.is_empty()
                || e.detail.vod_name.to_lowercase().contains(&filter)
                || e.detail.vod_class.to_lowercase().contains(&filter)
                || e.detail.vod_doubanid.contains(&filter)
        })
        .collect();

    let thead = row()
        .key("history-thead")
        .w_full()
        .h(34.0)
        .px(16.0)
        .gap(12.0)
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], t.divider)
        .child(
            text("影视作品")
                .font(font_ui(11.0, 600.0))
                .color(t.ink_muted)
                .grow(1.0),
        )
        .child(
            text("模板风格")
                .w(96.0)
                .font(font_ui(11.0, 600.0))
                .color(t.ink_muted),
        )
        .child(
            text("豆瓣评分")
                .w(68.0)
                .font(font_ui(11.0, 600.0))
                .color(t.ink_muted),
        )
        .child(
            text("网盘")
                .w(54.0)
                .font(font_ui(11.0, 600.0))
                .color(t.ink_muted),
        )
        .child(
            text("记录时间")
                .w(84.0)
                .font(font_ui(11.0, 600.0))
                .color(t.ink_muted),
        )
        .child(
            text("操作")
                .w(122.0)
                .font(font_ui(11.0, 600.0))
                .color(t.ink_muted),
        );

    let body = if items.is_empty() {
        col()
            .w_full()
            .padding(36.0)
            .center()
            .gap(6.0)
            .child(
                text("未找到匹配的影视记录")
                    .font(font_ui(14.0, 600.0))
                    .color(t.ink_secondary),
            )
            .child(
                text("请尝试清空顶部筛选框关键词，或前往工作台检索新影视。")
                    .font(font_ui(12.0, 450.0))
                    .color(t.ink_muted),
            )
    } else {
        col()
            .w_full()
            .padding(6.0)
            .gap(2.0)
            .children(items.into_iter().enumerate().map(|(vis_idx, (idx, entry))| {
                let d = &entry.detail;
                let tile_tint = t.spectrum[vis_idx % t.spectrum.len()];

                let mut table_row = row()
                    .key(format!("hist-row-{idx}"))
                    .w_full()
                    .h(54.0)
                    .px(10.0)
                    .gap(12.0)
                    .center_y()
                    .radius(8.0)
                    .continuous_corners()
                    .hover_fill(t.control_hover)
                    .motion(t.spring_snappy())
                    .child(
                        row()
                            .grow(1.0)
                            .shrink()
                            .gap(12.0)
                            .center_y()
                            .child(
                                row()
                                    .size(34.0, 34.0)
                                    .center()
                                    .radius(8.0)
                                    .fill(with_alpha(tile_tint, 0.14))
                                    .border(1.0, with_alpha(tile_tint, 0.28))
                                    .child(
                                        text(d.vod_score.clone())
                                            .font(font_num(13.0, 650.0))
                                            .color(tile_tint),
                                    ),
                            )
                            .child(
                                col()
                                    .grow(1.0)
                                    .shrink()
                                    .gap(2.0)
                                    .child(
                                        text(format!("{} ({})", d.vod_name, d.vod_year))
                                            .font(font_ui(13.0, 580.0))
                                            .color(t.ink)
                                            .truncate(),
                                    )
                                    .child(
                                        text(format!(
                                            "{} · {} · ID {}",
                                            d.vod_class, d.vod_area, d.vod_doubanid
                                        ))
                                        .font(font_ui(11.5, 450.0))
                                        .color(t.ink_muted)
                                        .truncate(),
                                    ),
                            ),
                    )
                    .child(
                        row().w(96.0).child(badge_pill(
                            entry.template_style.label(),
                            t.control_bg,
                            t.ink_secondary,
                        )),
                    )
                    .child(
                        text(format!("★ {}", d.vod_score))
                            .w(68.0)
                            .font(font_num(12.5, 620.0))
                            .color(t.accent),
                    )
                    .child(
                        text(format!("{} 条", entry.pan_count))
                            .w(54.0)
                            .font(font_num(12.0, 480.0))
                            .color(t.ink_secondary),
                    )
                    .child(
                        text(entry.timestamp.clone())
                            .w(84.0)
                            .font(font_ui(11.5, 450.0))
                            .color(t.ink_muted),
                    )
                    .child(
                        row()
                            .w(122.0)
                            .gap(6.0)
                            .child(
                                prism_btn(format!("hist-load-{idx}"), "载入", true, t)
                                    .h(26.0)
                                    .px(10.0)
                                    .on_press(move |st: &mut AppState| st.load_history_entry(idx)),
                            )
                            .child(
                                prism_btn(format!("hist-del-{idx}"), "删除", false, t)
                                    .h(26.0)
                                    .px(10.0)
                                    .on_press_tx(move |st: &mut AppState, _: &mut Tx| {
                                        if idx < st.config.history.len() {
                                            st.config.history.remove(idx);
                                            let _ = st.config.save();
                                            st.show_toast("已删除该历史记录", false);
                                        }
                                    }),
                            ),
                    );

                if vis_idx > 0 {
                    table_row = table_row.border_sides([1.0, 0.0, 0.0, 0.0], t.divider);
                }
                staggered_card(table_row, (vis_idx.min(8) as f32) * 0.02, t)
            }))
    };

    col().key("history-page").w_full().child(
        panel_card("history-table-card", t, 12.0)
            .w_full()
            .child(thead)
            .child(body),
    )
}
