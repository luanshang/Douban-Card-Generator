use crate::model::{ImgProxy, TemplateStyle};
use crate::state::AppState;
use crate::theme::{
    GlassTheme, font_ui, panel_card, prism_btn, prism_segmented, staggered_card, sunken_well,
};
use rune::tok::type_;
use rune::{El, col, el, row, text, text_input};

pub fn settings_view(s: &AppState, t: &GlassTheme) -> El {
    let api_card = staggered_card(
        panel_card("settings-api-card", t, 12.0)
            .w_full()
            .padding(18.0)
            .gap(14.0)
            .child(text("多站评分 API 密钥设置").font(font_ui(15.0, 620.0)).color(t.ink))
            .child(
                text("填入免费 OMDb / TMDB API Key 后，每次获取豆瓣详情时会自动并发抓取 IMDb、烂番茄、Metacritic 与 TMDB 评分。")
                    .w_full()
                    .wrap()
                    .font(font_ui(12.5, 450.0))
                    .color(t.ink_secondary),
            )
            .child(
                row()
                    .w_full()
                    .gap(14.0)
                    .child(
                        col()
                            .grow(1.0)
                            .gap(6.0)
                            .child(
                                text("OMDb API Key (IMDb / 烂番茄 / MC)")
                                    .font(font_ui(12.0, 580.0))
                                    .color(t.ink_secondary),
                            )
                            .child(
                                row()
                                    .w_full()
                                    .h(34.0)
                                    .px(10.0)
                                    .center_y()
                                    .radius(8.0)
                                    .fill(t.input_bg)
                                    .border(1.0, t.input_border)
                                    .child(
                                        text_input(&s.omdb_key_edit, type_::BODY)
                                            .key("omdb-key-input")
                                            .single_line()
                                            .w_full()
                                            .placeholder("可选：输入 OMDb Key", t.ink_muted)
                                            .color(t.ink)
                                            .caret(t.accent, t.accent_soft)
                                            .on_edit(|st: &mut AppState| &mut st.omdb_key_edit),
                                    ),
                            ),
                    )
                    .child(
                        col()
                            .grow(1.0)
                            .gap(6.0)
                            .child(
                                text("TMDB v3 API Key")
                                    .font(font_ui(12.0, 580.0))
                                    .color(t.ink_secondary),
                            )
                            .child(
                                row()
                                    .w_full()
                                    .h(34.0)
                                    .px(10.0)
                                    .center_y()
                                    .radius(8.0)
                                    .fill(t.input_bg)
                                    .border(1.0, t.input_border)
                                    .child(
                                        text_input(&s.tmdb_key_edit, type_::BODY)
                                            .key("tmdb-key-input")
                                            .single_line()
                                            .w_full()
                                            .placeholder("可选：输入 TMDB v3 Key", t.ink_muted)
                                            .color(t.ink)
                                            .caret(t.accent, t.accent_soft)
                                            .on_edit(|st: &mut AppState| &mut st.tmdb_key_edit),
                                    ),
                            ),
                    ),
            ),
        0.0,
        t,
    );

    let style_seg = prism_segmented(
        "settings-def-style-seg",
        t,
        TemplateStyle::ALL.into_iter().map(|style| {
            let active = s.selected_style == style;
            (
                format!("def-style-{style:?}"),
                style.label(),
                active,
                Box::new(move |st: &mut AppState| {
                    st.selected_style = style;
                    st.refresh_outputs();
                }) as Box<dyn Fn(&mut AppState) + 'static>,
            )
        }),
    );

    let proxy_seg = prism_segmented(
        "settings-def-proxy-seg",
        t,
        ImgProxy::ALL.into_iter().map(|proxy| {
            let active = s.selected_proxy == proxy;
            (
                format!("def-proxy-{proxy:?}"),
                proxy.label(),
                active,
                Box::new(move |st: &mut AppState| {
                    st.selected_proxy = proxy;
                    st.refresh_outputs();
                }) as Box<dyn Fn(&mut AppState) + 'static>,
            )
        }),
    );

    let defaults_card = staggered_card(
        panel_card("settings-defaults-card", t, 12.0)
            .w_full()
            .padding(18.0)
            .gap(14.0)
            .child(text("默认模板与图片代理偏好").font(font_ui(15.0, 620.0)).color(t.ink))
            .child(
                col()
                    .gap(8.0)
                    .child(text("默认模板风格").font(font_ui(12.0, 580.0)).color(t.ink_secondary))
                    .child(style_seg),
            )
            .child(
                col()
                    .gap(8.0)
                    .child(
                        text("默认海报防盗链代理")
                            .font(font_ui(12.0, 580.0))
                            .color(t.ink_secondary),
                    )
                    .child(proxy_seg),
            )
            .child(
                sunken_well("settings-save-row", t, 10.0)
                    .w_full()
                    .padding(12.0)
                    .child(
                        row()
                            .w_full()
                            .center_y()
                            .child(
                                text("所有设置、主题强调色与历史记录均保存在本地 douban_glass_config.json")
                                    .font(font_ui(12.0, 450.0))
                                    .color(t.ink_secondary),
                            )
                            .child(el().grow(1.0))
                            .child(
                                prism_btn("save-settings-btn", "保存全部配置 ✓", true, t)
                                    .on_press(|st: &mut AppState| st.save_settings()),
                            ),
                    ),
            ),
        0.04,
        t,
    );

    col()
        .key("settings-page")
        .w_full()
        .gap(12.0)
        .child(api_card)
        .child(defaults_card)
}
