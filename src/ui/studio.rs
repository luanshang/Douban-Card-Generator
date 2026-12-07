use crate::model::{ImgProxy, MovieDetail};
use crate::state::AppState;
use crate::theme::{
    GlassTheme, badge_pill, font_num, font_ui, panel_card, prism_btn, prism_segmented,
    staggered_card, sunken_well, with_alpha,
};
use rune::tok::type_;
use rune::{El, SurfaceFit, TextEdit, Transition, Tx, auto_grow, col, el, row, text, text_input};

fn input_shell(key: impl Into<String>, t: &GlassTheme, height: f32, child: El) -> El {
    row()
        .key(key.into())
        .w_full()
        .h(height)
        .px(10.0)
        .center_y()
        .radius(8.0)
        .continuous_corners()
        .fill(t.input_bg)
        .border(1.0, t.input_border)
        .child(child)
}

fn single_field(
    key: &'static str,
    edit: &TextEdit,
    placeholder: &str,
    t: &GlassTheme,
    accessor: impl for<'a> Fn(&'a mut AppState) -> &'a mut TextEdit + 'static,
) -> El {
    input_shell(
        format!("{key}-shell"),
        t,
        30.0,
        text_input(edit, font_ui(12.5, 450.0))
            .key(key)
            .single_line()
            .w_full()
            .placeholder(placeholder, t.ink_muted)
            .color(t.ink)
            .caret(t.accent, t.accent_soft)
            .on_edit(accessor)
            .on_input_change(|st: &mut AppState, _| st.refresh_outputs()),
    )
}

pub fn studio_view(s: &AppState, t: &GlassTheme) -> El {
    // 1. Left column: Image/Proxy options, Pan links, Multi-site score overrides
    let proxy_seg = prism_segmented(
        "proxy-seg",
        t,
        ImgProxy::ALL.into_iter().map(|proxy| {
            let active = s.selected_proxy == proxy;
            (
                format!("proxy-btn-{proxy:?}"),
                proxy.label(),
                active,
                Box::new(move |st: &mut AppState| {
                    st.selected_proxy = proxy;
                    st.refresh_outputs();
                }) as Box<dyn Fn(&mut AppState) + 'static>,
            )
        }),
    );

    let basic_options_card = staggered_card(
        panel_card("studio-options-card", t, 12.0)
            .w_full()
            .padding(16.0)
            .gap(12.0)
            .child(text("图片与防盗链选项").font(font_ui(14.0, 620.0)).color(t.ink))
            .child(
                col()
                    .w_full()
                    .gap(5.0)
                    .child(
                        text("自定义海报链接（支持整段 <img>）")
                            .font(font_ui(11.5, 500.0))
                            .color(t.ink_secondary),
                    )
                    .child(single_field(
                        "custom-pic-input",
                        &s.custom_pic_edit,
                        "贴入本地化地址或 <img> 标签",
                        t,
                        |st| &mut st.custom_pic_edit,
                    )),
            )
            .child(
                col()
                    .w_full()
                    .gap(6.0)
                    .child(
                        text("海报图片防盗链代理")
                            .font(font_ui(11.5, 500.0))
                            .color(t.ink_secondary),
                    )
                    .child(proxy_seg),
            ),
        0.0,
        t,
    );

    // Smart Pan Paste + Pan rows
    let smart_pan_area = row()
        .w_full()
        .gap(8.0)
        .child(
            sunken_well("pan-smart-well", t, 8.0)
                .grow(1.0)
                .px(10.0)
                .py(7.0)
                .fill(t.input_bg)
                .border(1.0, t.input_border)
                .child(auto_grow(
                    text_input(&s.pan_smart_edit, font_ui(12.0, 450.0))
                        .key("pan-smart-input")
                        .w_full()
                        .placeholder(
                            "智能粘贴解析：如\n两京十五日 (2026) 4K 杜比视界\n夸克：https://pan.quark.cn/s/...",
                            t.ink_muted,
                        )
                        .color(t.ink)
                        .caret(t.accent, t.accent_soft)
                        .on_edit(|st: &mut AppState| &mut st.pan_smart_edit),
                    2,
                    4,
                )),
        )
        .child(
            prism_btn("parse-pan-btn", "解析填入", true, t)
                .h(48.0)
                .on_press(|st: &mut AppState| st.parse_smart_pan()),
        );

    let pan_rows_el = col()
        .w_full()
        .gap(8.0)
        .children(s.pan_rows.iter().enumerate().map(|(idx, row_edit)| {
            let provider_label = row_edit.provider.clone();
            let can_remove = s.pan_rows.len() > 1;
            let mut line1 = row()
                .w_full()
                .gap(6.0)
                .center_y()
                .child(
                    row()
                        .key(format!("pan-provider-{idx}"))
                        .role("button")
                        .h(30.0)
                        .px(10.0)
                        .center()
                        .radius(8.0)
                        .fill(t.control_bg)
                        .border(1.0, t.border_default)
                        .hover_fill(t.control_hover)
                        .on_press(move |st: &mut AppState| st.cycle_pan_provider(idx))
                        .child(
                            text(format!("{provider_label} ⌄"))
                                .font(font_ui(12.0, 580.0))
                                .color(t.ink),
                        ),
                )
                .child(
                    input_shell(
                        format!("pan-url-shell-{idx}"),
                        t,
                        30.0,
                        text_input(&row_edit.url, font_ui(12.0, 450.0))
                            .key(format!("pan-url-{idx}"))
                            .single_line()
                            .w_full()
                            .placeholder("网盘链接地址 https://...", t.ink_muted)
                            .color(t.ink)
                            .caret(t.accent, t.accent_soft)
                            .on_edit(move |st: &mut AppState| &mut st.pan_rows[idx].url)
                            .on_input_change(|st: &mut AppState, _| st.refresh_outputs()),
                    )
                    .grow(1.0),
                );
            if can_remove {
                line1 = line1.child(
                    row()
                        .key(format!("pan-del-{idx}"))
                        .role("button")
                        .size(30.0, 30.0)
                        .center()
                        .radius(8.0)
                        .fill(t.control_bg)
                        .hover_fill(with_alpha(t.danger, 0.16))
                        .on_press(move |st: &mut AppState| st.remove_pan_row(idx))
                        .child(text("✕").font(font_ui(11.5, 700.0)).color(t.danger)),
                );
            }

            let line2 = row()
                .w_full()
                .gap(6.0)
                .child(
                    input_shell(
                        format!("pan-text-shell-{idx}"),
                        t,
                        30.0,
                        text_input(&row_edit.text, font_ui(11.5, 450.0))
                            .key(format!("pan-text-{idx}"))
                            .single_line()
                            .w_full()
                            .placeholder("显示文字（留空显示链接）", t.ink_muted)
                            .color(t.ink)
                            .caret(t.accent, t.accent_soft)
                            .on_edit(move |st: &mut AppState| &mut st.pan_rows[idx].text)
                            .on_input_change(|st: &mut AppState, _| st.refresh_outputs()),
                    )
                    .grow(1.3),
                )
                .child(
                    input_shell(
                        format!("pan-title-shell-{idx}"),
                        t,
                        30.0,
                        text_input(&row_edit.title, font_ui(11.5, 450.0))
                            .key(format!("pan-title-{idx}"))
                            .single_line()
                            .w_full()
                            .placeholder("title提示（留空用网盘名）", t.ink_muted)
                            .color(t.ink)
                            .caret(t.accent, t.accent_soft)
                            .on_edit(move |st: &mut AppState| &mut st.pan_rows[idx].title)
                            .on_input_change(|st: &mut AppState, _| st.refresh_outputs()),
                    )
                    .grow(0.9),
                );

            sunken_well(format!("pan-row-{idx}"), t, 10.0)
                .w_full()
                .padding(10.0)
                .gap(6.0)
                .child(line1)
                .child(line2)
        }));

    let pan_card = staggered_card(
        panel_card("studio-pan-card", t, 12.0)
            .w_full()
            .padding(16.0)
            .gap(10.0)
            .child(
                row()
                    .w_full()
                    .center_y()
                    .child(text("网盘下载链接 ([ttreply])").font(font_ui(14.0, 620.0)).color(t.ink))
                    .child(el().grow(1.0))
                    .child(
                        prism_btn("add-pan-btn", "+ 添加网盘", false, t)
                            .h(26.0)
                            .px(10.0)
                            .on_press(|st: &mut AppState| st.add_pan_row()),
                    ),
            )
            .child(smart_pan_area)
            .child(pan_rows_el),
        0.04,
        t,
    );

    // Multi-site score override collapsible card
    let mut multisite_card = panel_card("studio-multisite-card", t, 12.0)
        .w_full()
        .padding(16.0)
        .gap(10.0)
        .child(
            row()
                .key("multisite-toggle")
                .role("button")
                .w_full()
                .center_y()
                .on_press(|st: &mut AppState| st.show_multisite_drawer = !st.show_multisite_drawer)
                .child(text("多站评分手动微调").font(font_ui(13.5, 600.0)).color(t.ink))
                .child(el().grow(1.0))
                .child(
                    text(if s.show_multisite_drawer { "收起 ▴" } else { "展开 ▾" })
                        .font(font_ui(12.0, 600.0))
                        .color(t.accent),
                ),
        );

    if s.show_multisite_drawer {
        multisite_card = multisite_card.child(
            col()
                .key("multisite-drawer")
                .w_full()
                .gap(8.0)
                .transition(Transition::opacity().combined(Transition::offset(0.0, -6.0)))
                .transition_motion(t.spring_snappy(), t.spring_snappy())
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .child(score_override_col(
                            "豆瓣",
                            "douban-ov",
                            &s.douban_score_edit,
                            t,
                            |st| &mut st.douban_score_edit,
                        ))
                        .child(score_override_col(
                            "IMDb",
                            "imdb-ov",
                            &s.imdb_score_edit,
                            t,
                            |st| &mut st.imdb_score_edit,
                        ))
                        .child(score_override_col(
                            "TMDB",
                            "tmdb-ov",
                            &s.tmdb_score_edit,
                            t,
                            |st| &mut st.tmdb_score_edit,
                        )),
                )
                .child(
                    row()
                        .w_full()
                        .gap(8.0)
                        .child(score_override_col(
                            "猫眼",
                            "maoyan-ov",
                            &s.maoyan_score_edit,
                            t,
                            |st| &mut st.maoyan_score_edit,
                        ))
                        .child(score_override_col(
                            "时光网",
                            "mtime-ov",
                            &s.mtime_score_edit,
                            t,
                            |st| &mut st.mtime_score_edit,
                        ))
                        .child(score_override_col(
                            "烂番茄",
                            "rt-ov",
                            &s.rt_score_edit,
                            t,
                            |st| &mut st.rt_score_edit,
                        )),
                ),
        );
    }

    let left_col = col()
        .key("studio-left")
        .grow(1.0)
        .min_w(340.0)
        .gap(12.0)
        .child(basic_options_card)
        .child(pan_card)
        .child(staggered_card(multisite_card, 0.08, t));

    // 2. Right column: Native Rich Movie Preview + HTML Source
    let preview_card = movie_preview_card(s, t);

    let mut html_card = panel_card("studio-html-card", t, 12.0)
        .w_full()
        .padding(16.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(8.0)
                .child(text("生成 HTML 源码").font(font_ui(14.0, 620.0)).color(t.ink))
                .child(el().grow(1.0))
                .child(
                    prism_btn("download-poster-btn", "下载海报", false, t)
                        .on_press_tx(|st: &mut AppState, tx: &mut Tx| st.save_poster(tx)),
                )
                .child(
                    prism_btn("copy-html-btn", "一键复制 HTML 源码", true, t)
                        .on_press_tx(|st: &mut AppState, tx: &mut Tx| st.copy_html(tx)),
                ),
        );

    if s.show_html_source {
        html_card = html_card.child(
            sunken_well("html-output-well", t, 8.0)
                .w_full()
                .px(12.0)
                .py(10.0)
                .child(auto_grow(
                    text_input(&s.html_output_edit, font_ui(11.5, 420.0).mono())
                        .key("html-output")
                        .read_only(true)
                        .w_full()
                        .color(t.ink_secondary)
                        .on_edit(|st: &mut AppState| &mut st.html_output_edit),
                    4,
                    8,
                )),
        );
    }

    let right_col = col()
        .key("studio-right")
        .grow(1.3)
        .min_w(400.0)
        .gap(12.0)
        .child(staggered_card(preview_card, 0.04, t))
        .child(staggered_card(html_card, 0.08, t));

    row()
        .key("studio-page")
        .w_full()
        .gap(12.0)
        .child(left_col)
        .child(right_col)
}

fn score_override_col(
    label: &str,
    key: &'static str,
    edit: &TextEdit,
    t: &GlassTheme,
    accessor: impl for<'a> Fn(&'a mut AppState) -> &'a mut TextEdit + 'static,
) -> El {
    col()
        .grow(1.0)
        .gap(4.0)
        .child(text(label).font(font_ui(11.0, 500.0)).color(t.ink_secondary))
        .child(single_field(key, edit, "自动/手填", t, accessor))
}

fn movie_preview_card(s: &AppState, t: &GlassTheme) -> El {
    let Some(d) = &s.current_detail else {
        return panel_card("preview-empty", t, 12.0)
            .w_full()
            .padding(28.0)
            .center()
            .child(
                text("在顶部搜索框输入剧名或豆瓣ID，点击「一键获取」以预览")
                    .font(font_ui(13.5, 500.0))
                    .color(t.ink_muted),
            );
    };

    let douban_score = if s.douban_score_edit.text.trim().is_empty() {
        d.vod_score.as_str()
    } else {
        s.douban_score_edit.text.trim()
    };

    let poster_box = if let Some(px) = &s.poster_pixels {
        el().key("preview-poster-img")
            .size(132.0, 192.0)
            .radius(10.0)
            .clip_rounded(10.0)
            .border(1.0, t.border_default)
            .pixels_fit(px, SurfaceFit::Fill)
    } else {
        col()
            .key("preview-poster-placeholder")
            .size(132.0, 192.0)
            .padding(12.0)
            .center()
            .gap(6.0)
            .radius(10.0)
            .gradient(with_alpha(t.accent, 0.24), with_alpha(t.accent_2, 0.18))
            .border(1.0, t.accent_border)
            .child(text("🎬").font(type_::TITLE).color(t.ink))
            .child(
                text(d.vod_name.clone())
                    .font(font_ui(13.0, 620.0))
                    .color(t.ink)
                    .wrap(),
            )
            .child(
                text(format!("豆瓣 {douban_score}"))
                    .font(font_num(11.5, 600.0))
                    .color(t.accent),
            )
    };

    let rating_badges = build_rating_pills(s, d, douban_score, t);
    let comment_preview = d
        .vod_yinping
        .first()
        .cloned()
        .unwrap_or_else(|| "暂无热评".to_string());

    let is_tv = d.is_tv || (!d.vod_episodes.is_empty() && d.vod_episodes != "未知");
    let pub_label = if is_tv { "首播" } else { "上映" };
    let spec_label = if is_tv { "规格" } else { "片长" };
    let mut spec_parts = Vec::new();
    if !d.vod_season.trim().is_empty() {
        spec_parts.push(format!("第{}季", d.vod_season.trim()));
    }
    if !d.vod_episodes.trim().is_empty() && d.vod_episodes != "未知" {
        spec_parts.push(format!("{}集", d.vod_episodes.trim()));
    }
    if !d.vod_duration.trim().is_empty() {
        spec_parts.push(d.vod_duration.trim().to_string());
    }
    let spec_val = if spec_parts.is_empty() {
        "暂无".to_string()
    } else {
        spec_parts.join(" · ")
    };
    let area_lang = format!("{} · {}", d.vod_area, d.vod_lang);

    let is_narrow = s.selected_style == crate::model::TemplateStyle::KuakeqNarrow;
    let preview_body = if is_narrow {
        sunken_well("preview-narrow-shell", t, 10.0)
            .w_full()
            .padding(16.0)
            .gap(12.0)
            .child(row().w_full().center().child(poster_box))
            .child(
                row()
                    .w_full()
                    .center()
                    .gap(8.0)
                    .child(text(d.vod_name.clone()).font(font_ui(18.0, 680.0)).color(t.ink))
                    .child(
                        text(format!("({})", d.vod_year))
                            .font(font_num(13.0, 500.0))
                            .color(t.ink_secondary),
                    )
                    .child(badge_pill(
                        &format!("★ 豆瓣 {douban_score}"),
                        t.accent_solid,
                        t.accent_contrast,
                    )),
            )
            .child(el().w_full().h(1.0).fill(t.divider))
            .child(
                col()
                    .w_full()
                    .gap(4.0)
                    .child(meta_line("导演", &d.vod_director, t))
                    .child(meta_line("编剧", &d.vod_writer, t))
                    .child(meta_line("主演", &d.vod_actor, t))
                    .child(meta_line("类型", &d.vod_class, t))
                    .child(meta_line("地区", &area_lang, t))
                    .child(meta_line(pub_label, &d.vod_pubdate, t))
                    .child(meta_line(spec_label, &spec_val, t))
                    .child(meta_line("又名", &d.vod_sub, t)),
            )
            .child(row().w_full().center().child(rating_badges))
    } else {
        let meta = col()
            .grow(1.0)
            .shrink()
            .gap(4.0)
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .center_y()
                    .child(text(d.vod_name.clone()).font(font_ui(18.0, 680.0)).color(t.ink))
                    .child(
                        text(format!("({})", d.vod_year))
                            .font(font_num(13.5, 500.0))
                            .color(t.ink_secondary),
                    )
                    .child(badge_pill(
                        &format!("★ 豆瓣 {douban_score}"),
                        t.accent_solid,
                        t.accent_contrast,
                    )),
            )
            .child(meta_line("导演", &d.vod_director, t))
            .child(meta_line("编剧", &d.vod_writer, t))
            .child(meta_line("主演", &d.vod_actor, t))
            .child(meta_line("类型", &d.vod_class, t))
            .child(meta_line("地区", &area_lang, t))
            .child(meta_line(pub_label, &d.vod_pubdate, t))
            .child(meta_line(spec_label, &spec_val, t))
            .child(meta_line("又名", &d.vod_sub, t))
            .child(rating_badges);
        row().w_full().gap(16.0).child(poster_box).child(meta)
    };

    panel_card("studio-preview-card", t, 12.0)
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .center_y()
                .child(text("实时视觉预览").font(font_ui(14.0, 620.0)).color(t.ink))
                .child(el().grow(1.0))
                .child(badge_pill(
                    s.selected_style.label(),
                    t.accent_soft,
                    t.accent,
                )),
        )
        .child(preview_body)
        .child(
            sunken_well("preview-quote", t, 8.0)
                .w_full()
                .padding(10.0)
                .child(
                    text(format!("“ {comment_preview} ”"))
                        .w_full()
                        .wrap()
                        .font(font_ui(12.5, 450.0))
                        .color(t.ink_secondary),
                ),
        )
        .child(
            text(d.vod_content.clone())
                .w_full()
                .wrap()
                .font(font_ui(12.5, 450.0))
                .color(t.ink_secondary),
        )
}

fn meta_line(label: &str, value: &str, t: &GlassTheme) -> El {
    row()
        .w_full()
        .gap(6.0)
        .child(text(format!("{label}：")).font(font_ui(12.0, 580.0)).color(t.ink_muted))
        .child(
            text(value.to_string())
                .grow(1.0)
                .shrink()
                .font(font_ui(12.0, 460.0))
                .color(t.ink_secondary)
                .truncate(),
        )
}

fn build_rating_pills(s: &AppState, d: &MovieDetail, douban_score: &str, t: &GlassTheme) -> El {
    let pick = |edit: &TextEdit, fallback: &str| -> String {
        let e = edit.text.trim();
        if !e.is_empty() {
            e.to_string()
        } else {
            fallback.trim().to_string()
        }
    };
    let mut r = row().gap(6.0);
    r = r.child(badge_pill(
        &format!("豆瓣 {douban_score}"),
        with_alpha(t.success, 0.16),
        t.success,
    ));
    let imdb = pick(&s.imdb_score_edit, &d.imdb_score);
    if !imdb.is_empty() {
        r = r.child(badge_pill(
            &format!("IMDb {imdb}"),
            with_alpha(t.warning, 0.16),
            t.warning,
        ));
    }
    let tmdb = pick(&s.tmdb_score_edit, &d.tmdb_score);
    if !tmdb.is_empty() {
        r = r.child(badge_pill(
            &format!("TMDB {tmdb}"),
            with_alpha(t.info, 0.16),
            t.info,
        ));
    }
    let maoyan = pick(&s.maoyan_score_edit, &d.maoyan_score);
    if !maoyan.is_empty() {
        r = r.child(badge_pill(
            &format!("猫眼 {maoyan}"),
            with_alpha(t.danger, 0.16),
            t.danger,
        ));
    }
    let mtime = s.mtime_score_edit.text.trim();
    if !mtime.is_empty() {
        r = r.child(badge_pill(
            &format!("时光网 {mtime}"),
            t.accent_soft,
            t.accent,
        ));
    }
    let rt = pick(&s.rt_score_edit, &d.rt_score);
    if !rt.is_empty() {
        r = r.child(badge_pill(
            &format!("烂番茄 {rt}"),
            with_alpha(t.spectrum[7], 0.16),
            t.spectrum[7],
        ));
    }
    r
}
