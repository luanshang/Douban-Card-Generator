use crate::state::AppState;
use crate::theme::{GlassTheme, font_ui, glass_card, prism_btn, tb_icon_btn, with_alpha};
use rune::tok::type_;
use rune::{El, ScrollSpec, SurfaceFit, Transition, col, el, row, text};

pub fn search_modal(s: &AppState, t: &GlassTheme) -> El {
    let enter_exit = Transition::opacity()
        .combined(Transition::scale(0.96))
        .combined(Transition::blur(4.0));

    let header = row()
        .w_full()
        .pb(12.0)
        .center_y()
        .border_sides([0.0, 0.0, 1.0, 0.0], t.divider)
        .child(
            col()
                .grow(1.0)
                .gap(2.0)
                .child(text("选择匹配的豆瓣影视").font(font_ui(16.0, 620.0)).color(t.ink))
                .child(
                    text(format!(
                        "共找到 {} 条结果，点击任意卡片即可一键抓取生成",
                        s.search_results.len()
                    ))
                    .font(font_ui(12.0, 450.0))
                    .color(t.ink_muted),
                ),
        )
        .child(
            tb_icon_btn("close-search-modal", "✕", "关闭搜索弹窗", false, t)
                .on_press(|st: &mut AppState| st.search_modal_open = false),
        );

    let list = col()
        .key("search-modal-list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .gap(6.0)
        .children(s.search_results.iter().enumerate().map(|(i, item)| {
            let id = item.id.clone();
            let kind_label = match item.kind.as_str() {
                "tv" => "剧集",
                "movie" => "电影",
                other if !other.is_empty() => other,
                _ => "影视",
            };
            let ep = if item.episode.is_empty() {
                String::new()
            } else {
                format!(" · {} 集", item.episode)
            };

            let thumb_box = if let Some(px) = s.search_thumbs.get(&item.id) {
                el().size(46.0, 64.0)
                    .radius(7.0)
                    .clip_rounded(7.0)
                    .border(1.0, t.border_subtle)
                    .pixels_fit(px, SurfaceFit::Fill)
            } else {
                row()
                    .size(46.0, 64.0)
                    .center()
                    .radius(7.0)
                    .fill(t.control_bg)
                    .border(1.0, t.border_subtle)
                    .child(text("🎬").font(type_::TITLE).color(t.ink_muted))
            };

            row()
                .key(format!("search-item-{i}"))
                .role("button")
                .w_full()
                .padding(10.0)
                .gap(12.0)
                .center_y()
                .radius(10.0)
                .continuous_corners()
                .fill(t.surface_raised)
                .border(1.0, t.border_subtle)
                .hover_fill(t.control_hover)
                .press_scale(0.99)
                .motion(t.spring_snappy())
                .on_press(move |st: &mut AppState| st.trigger_detail(&id))
                .child(thumb_box)
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(4.0)
                        .child(
                            text(item.title.clone())
                                .font(font_ui(14.0, 600.0))
                                .color(t.ink)
                                .truncate(),
                        )
                        .child(
                            text(if item.sub_title.is_empty() {
                                "—".to_string()
                            } else {
                                item.sub_title.clone()
                            })
                            .font(font_ui(12.0, 450.0))
                            .color(t.ink_secondary)
                            .truncate(),
                        )
                        .child(
                            row()
                                .h(18.0)
                                .px(7.0)
                                .center()
                                .radius(5.0)
                                .fill(t.accent_soft)
                                .child(
                                    text(format!(
                                        "{} · {}{}",
                                        if item.year.is_empty() {
                                            "未知年份"
                                        } else {
                                            &item.year
                                        },
                                        kind_label,
                                        ep
                                    ))
                                    .font(font_ui(10.5, 600.0))
                                    .color(t.accent),
                                ),
                        ),
                )
                .child(prism_btn(format!("pick-search-{i}"), "选择 →", true, t))
        }));

    let card = glass_card("search-modal-card", t, 16.0)
        .w(660.0)
        .h(500.0)
        .padding(18.0)
        .gap(12.0)
        .fill(t.glass_surface_elevated)
        .transition(enter_exit)
        .child(header)
        .child(list);

    row()
        .key("search-modal-backdrop")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .center()
        .backdrop_blur(8.0)
        .fill(t.bg_scrim)
        .child(card)
}

pub fn toast_banner(msg: &str, is_error: bool, t: &GlassTheme) -> El {
    let enter_exit = Transition::opacity()
        .combined(Transition::offset(0.0, 8.0))
        .combined(Transition::scale(0.96));
    let badge_color = if is_error { t.danger } else { t.success };
    let icon_glyph = if is_error { "!" } else { "✓" };

    row()
        .key("toast-banner")
        .pin(None, None, Some(20.0), Some(44.0))
        .w(340.0)
        .padding(10.0)
        .center_y()
        .gap(10.0)
        .radius(12.0)
        .continuous_corners()
        .backdrop_blur(18.0)
        .fill(t.glass_surface_elevated)
        .border_gradient(1.0, t.rim_top, t.rim_bottom)
        .shadow(10.0, 28.0, t.shadow_color)
        .transition(enter_exit)
        .child(
            row()
                .size(28.0, 28.0)
                .center()
                .radius(8.0)
                .fill(with_alpha(badge_color, 0.16))
                .child(text(icon_glyph).font(font_ui(13.0, 700.0)).color(badge_color)),
        )
        .child(
            text(msg.to_string())
                .grow(1.0)
                .wrap()
                .font(font_ui(12.5, 520.0))
                .color(t.ink),
        )
}
