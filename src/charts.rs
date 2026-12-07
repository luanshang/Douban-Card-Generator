use crate::model::{AppTab, HistoryEntry};
use crate::theme::{
    GlassTheme, font_num, font_ui, panel_card, prism_btn, sunken_well, with_alpha,
};
use rune::{Color, El, LineCap, Path, Shape, Spring, Transition, canvas_with, col, el, row, text};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChartRange {
    All,
    Recent6,
    HighOnly,
}

impl ChartRange {
    pub fn label(self) -> &'static str {
        match self {
            ChartRange::All => "全部记录",
            ChartRange::Recent6 => "近 6 部",
            ChartRange::HighOnly => "9.0+ 高分",
        }
    }

    pub fn next(self) -> Self {
        match self {
            ChartRange::All => ChartRange::Recent6,
            ChartRange::Recent6 => ChartRange::HighOnly,
            ChartRange::HighOnly => ChartRange::All,
        }
    }
}

/// Top KPI panel card with Prism icon tile and notched circular `↗` button.
pub fn notched_kpi_card<S: 'static>(
    key: &'static str,
    icon_glyph: &'static str,
    title: &'static str,
    big_val: String,
    sub1_label: &'static str,
    sub1_val: String,
    sub2_label: &'static str,
    sub2_val: String,
    accent_color: Color,
    t: &GlassTheme,
    on_open: impl Fn(&mut S) + 'static,
) -> El {
    let icon_box = row()
        .size(38.0, 38.0)
        .center()
        .radius(10.0)
        .continuous_corners()
        .fill(with_alpha(accent_color, 0.14))
        .border(1.0, with_alpha(accent_color, 0.28))
        .child(text(icon_glyph).font(font_ui(15.0, 650.0)).color(accent_color));

    let arrow_btn = row()
        .key(format!("{key}-arrow"))
        .role("button")
        .label(format!("打开{title}"))
        .focusable(true)
        .size(28.0, 28.0)
        .center()
        .radius(8.0)
        .continuous_corners()
        .fill(t.control_bg)
        .border(1.0, t.border_default)
        .hover_fill(t.accent_soft)
        .press_scale(0.92)
        .on_press(on_open)
        .child(text("↗").font(font_ui(12.5, 700.0)).color(t.ink_secondary));

    let header = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(icon_box)
        .child(
            col()
                .grow(1.0)
                .gap(2.0)
                .child(text(title).font(font_ui(12.0, 500.0)).color(t.ink_secondary))
                .child(text(big_val).font(font_num(23.0, 650.0)).color(t.ink)),
        )
        .child(arrow_btn);

    let sub_row = row()
        .w_full()
        .pt(8.0)
        .gap(14.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.divider)
        .child(
            col()
                .grow(1.0)
                .gap(2.0)
                .child(text(sub1_label).font(font_ui(11.0, 450.0)).color(t.ink_muted))
                .child(text(sub1_val).font(font_num(13.5, 600.0)).color(t.ink)),
        )
        .child(
            col()
                .grow(1.0)
                .gap(2.0)
                .child(text(sub2_label).font(font_ui(11.0, 450.0)).color(t.ink_muted))
                .child(text(sub2_val).font(font_num(13.5, 600.0)).color(t.ink)),
        );

    panel_card(key, t, 12.0)
        .grow(1.0)
        .padding(14.0)
        .gap(10.0)
        .hover_fill(t.surface_overlay)
        .hover_border(t.accent_border)
        .hover_motion(t.spring_snappy(), t.spring_smooth())
        .child(header)
        .child(sub_row)
}

/// Interactive smooth area/spline chart using active Prism accent & subtle column guides.
pub fn score_trend_chart<S: 'static>(
    entries: &[HistoryEntry],
    selected_idx: usize,
    range: ChartRange,
    t: &GlassTheme,
    on_select: impl Fn(&mut S, usize) + Clone + 'static,
    on_cycle_range: impl Fn(&mut S) + 'static,
    on_open_studio: impl Fn(&mut S) + 'static,
) -> El {
    let filtered: Vec<(usize, String, f32)> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| match range {
            ChartRange::HighOnly => e.detail.score_f32() >= 9.0,
            _ => true,
        })
        .take(if range == ChartRange::Recent6 { 6 } else { 12 })
        .map(|(i, e)| (i, e.detail.vod_name.clone(), e.detail.score_f32().clamp(5.0, 10.0)))
        .collect();

    let count = filtered.len().max(1);
    let sel_pos = selected_idx.min(count - 1);
    let sel_title = filtered
        .get(sel_pos)
        .map(|(_, name, _)| name.clone())
        .unwrap_or_else(|| "暂无数据".to_string());
    let sel_score = filtered.get(sel_pos).map(|(_, _, sc)| *sc).unwrap_or(8.5);

    let points_norm: Vec<f32> = if filtered.is_empty() {
        vec![8.2, 8.8, 8.4, 9.2, 9.0, 9.5]
    } else {
        filtered.iter().map(|(_, _, s)| *s).collect()
    };

    let accent = t.accent;
    let accent_solid = t.accent_solid;
    let line_col = accent;
    let bar_col = t.divider;
    let area_col = with_alpha(accent, if t.dark { 0.16 } else { 0.12 });

    let chart_canvas = canvas_with(move |[w, h], _| {
        if w < 20.0 || h < 20.0 {
            return Shape::new();
        }
        let pad_x = 18.0;
        let pad_top = 34.0;
        let pad_bot = 16.0;
        let usable_w = (w - pad_x * 2.0).max(1.0);
        let usable_h = (h - pad_top - pad_bot).max(1.0);
        let n = points_norm.len().max(2);

        let coords: Vec<[f32; 2]> = points_norm
            .iter()
            .enumerate()
            .map(|(i, &val)| {
                let x = pad_x + usable_w * (i as f32 / (n - 1) as f32);
                let norm = ((val - 6.5) / 3.5).clamp(0.08, 0.96);
                let y = pad_top + usable_h * (1.0 - norm);
                [x, y]
            })
            .collect();

        let mut line_path = Path::new().move_to(coords[0]);
        let mut area_path = Path::new().move_to([coords[0][0], h - pad_bot]).line_to(coords[0]);
        for i in 0..coords.len() - 1 {
            let p0 = coords[i];
            let p1 = coords[i + 1];
            let mid_x = (p0[0] + p1[0]) * 0.5;
            line_path = line_path.cubic_to([mid_x, p0[1]], [mid_x, p1[1]], p1);
            area_path = area_path.cubic_to([mid_x, p0[1]], [mid_x, p1[1]], p1);
        }
        area_path = area_path
            .line_to([coords[coords.len() - 1][0], h - pad_bot])
            .close();

        let mut shape = Shape::new().fill_path(&area_path, area_col);

        let cols = 36usize;
        for c in 0..=cols {
            let fx = c as f32 / cols as f32;
            let x = pad_x + usable_w * fx;
            let seg_f = fx * (coords.len() - 1) as f32;
            let idx = (seg_f.floor() as usize).min(coords.len() - 2);
            let frac = seg_f - idx as f32;
            let y_top = coords[idx][1] + (coords[idx + 1][1] - coords[idx][1]) * frac;
            shape = shape.line([x, y_top + 2.0], [x, h - pad_bot], 1.0, LineCap::Butt, bar_col);
        }

        shape = shape.stroke_path(&line_path, 2.2, LineCap::Round, line_col);

        let target = coords[sel_pos.min(coords.len() - 1)];
        let mut dash_y = target[1] + 6.0;
        while dash_y < h - pad_bot - 4.0 {
            shape = shape.line(
                [target[0], dash_y],
                [target[0], (dash_y + 4.0).min(h - pad_bot)],
                1.5,
                LineCap::Round,
                with_alpha(accent, 0.72),
            );
            dash_y += 9.0;
        }
        shape = shape.line(target, target, 12.0, LineCap::Round, with_alpha(accent, 0.28));
        shape = shape.line(target, target, 6.5, LineCap::Round, accent_solid);
        shape.view_box(w, h)
    })
    .key("trend-canvas")
    .w_full()
    .h(148.0);

    let tooltip_left = 18.0 + (sel_pos as f32 / (count.max(2) - 1) as f32) * 320.0;
    let tooltip = row()
        .key("trend-tooltip")
        .absolute(tooltip_left.min(340.0), 4.0)
        .gap(6.0)
        .center_y()
        .px(8.0)
        .h(24.0)
        .radius(8.0)
        .continuous_corners()
        .fill(t.surface_overlay)
        .border(1.0, t.border_default)
        .motion(t.spring_bouncy())
        .child(
            text(sel_title.clone())
                .key(format!("tip-title-{sel_title}"))
                .font(font_ui(11.5, 550.0))
                .color(t.ink)
                .transition(Transition::blur_replace()),
        )
        .child(
            row()
                .px(7.0)
                .h(18.0)
                .center()
                .radius(5.0)
                .fill(t.accent_solid)
                .child(
                    text(format!("{sel_score:.1} 分"))
                        .key(format!("tip-score-{sel_pos}-{sel_score:.1}"))
                        .font(font_num(10.5, 650.0))
                        .color(t.accent_contrast)
                        .transition(Transition::blur_replace()),
                ),
        );

    let on_prev = {
        let cb = on_select.clone();
        move |s: &mut S| cb(s, sel_pos.saturating_sub(1))
    };
    let on_next = {
        let cb = on_select.clone();
        move |s: &mut S| cb(s, (sel_pos + 1).min(count - 1))
    };

    let scrubber = row()
        .w_full()
        .center_y()
        .gap(6.0)
        .child(
            row()
                .key("scrub-controls")
                .h(24.0)
                .px(6.0)
                .gap(6.0)
                .center_y()
                .radius(7.0)
                .fill(t.control_bg)
                .border(1.0, t.border_subtle)
                .child(
                    row()
                        .key("scrub-prev")
                        .role("button")
                        .px(4.0)
                        .on_press(on_prev)
                        .child(text("‹").font(font_ui(14.0, 700.0)).color(t.ink)),
                )
                .child(el().size(7.0, 7.0).radius(3.5).fill(t.accent_solid))
                .child(
                    row()
                        .key("scrub-next")
                        .role("button")
                        .px(4.0)
                        .on_press(on_next)
                        .child(text("›").font(font_ui(14.0, 700.0)).color(t.ink)),
                ),
        )
        .children((0..count).map(|idx| {
            let active = idx == sel_pos;
            let cb = on_select.clone();
            el().key(format!("scrub-tick-{idx}"))
                .role("button")
                .grow(1.0)
                .h(if active { 4.0 } else { 2.5 })
                .radius(2.0)
                .fill(if active { t.accent_solid } else { t.divider })
                .motion(t.spring_snappy())
                .on_press(move |s: &mut S| cb(s, idx))
        }));

    let header = row()
        .w_full()
        .center_y()
        .gap(8.0)
        .child(text("评分趋势与分布").font(font_ui(14.0, 620.0)).color(t.ink))
        .child(el().grow(1.0))
        .child(
            prism_btn("chart-open-studio", "工作台 ↗", false, t)
                .h(26.0)
                .px(10.0)
                .on_press(on_open_studio),
        )
        .child(
            prism_btn("chart-range-pill", range.label(), false, t)
                .h(26.0)
                .px(10.0)
                .on_press(on_cycle_range),
        );

    panel_card("score-trend-card", t, 12.0)
        .grow(1.35)
        .padding(16.0)
        .gap(10.0)
        .child(header)
        .child(
            el().key("chart-stage")
                .w_full()
                .h(152.0)
                .child(chart_canvas)
                .child(tooltip),
        )
        .child(scrubber)
}

/// Genre donut ring chart using Prism's 8-stop spectrum palette.
pub fn genre_donut_chart<S: 'static>(
    entries: &[HistoryEntry],
    selected_slice: usize,
    t: &GlassTheme,
    on_select_slice: impl Fn(&mut S, usize) + Clone + 'static,
) -> El {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for e in entries {
        for g in e
            .detail
            .vod_class
            .split('/')
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "暂无")
        {
            if let Some(pos) = counts.iter().position(|(k, _)| k == g) {
                counts[pos].1 += 1;
            } else {
                counts.push((g.to_string(), 1));
            }
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1));
    counts.truncate(6);
    if counts.is_empty() {
        counts = vec![
            ("剧情".into(), 6),
            ("科幻".into(), 4),
            ("悬疑".into(), 3),
            ("犯罪".into(), 3),
            ("爱情".into(), 2),
            ("动作".into(), 2),
        ];
    }

    let total: usize = counts.iter().map(|(_, c)| *c).sum::<usize>().max(1);
    let sel = selected_slice.min(counts.len() - 1);
    let palette = [
        t.spectrum[0],
        t.spectrum[2],
        t.spectrum[3],
        t.spectrum[5],
        t.spectrum[6],
        t.spectrum[7],
    ];

    let sel_name = counts[sel].0.clone();
    let sel_count = counts[sel].1;
    let sel_pct = ((sel_count as f32 / total as f32) * 100.0).round() as usize;

    let slices_for_draw: Vec<(f32, Color)> = counts
        .iter()
        .enumerate()
        .map(|(i, (_, c))| (*c as f32 / total as f32, palette[i % palette.len()]))
        .collect();

    let hatch_ink = t.accent;
    let hatch_bg = with_alpha(t.accent, if t.dark { 0.22 } else { 0.16 });

    let donut = canvas_with(move |[w, h], _| {
        let size = w.min(h);
        if size < 20.0 {
            return Shape::new();
        }
        let cx = w * 0.5;
        let cy = h * 0.5;
        let r_outer = size * 0.44;
        let r_inner = size * 0.27;
        let gap = 0.045_f32;
        let mut angle = -std::f32::consts::FRAC_PI_2;
        let mut shape = Shape::new();

        for (i, &(frac, col)) in slices_for_draw.iter().enumerate() {
            let span = (frac * std::f32::consts::TAU - gap).max(0.08);
            let a0 = angle;
            let steps = ((span * 18.0).ceil() as usize).max(6);
            let mut path = Path::new();
            for s in 0..=steps {
                let a = a0 + span * (s as f32 / steps as f32);
                let pt = [cx + a.cos() * r_outer, cy + a.sin() * r_outer];
                path = if s == 0 { path.move_to(pt) } else { path.line_to(pt) };
            }
            for s in (0..=steps).rev() {
                let a = a0 + span * (s as f32 / steps as f32);
                let pt = [cx + a.cos() * r_inner, cy + a.sin() * r_inner];
                path = path.line_to(pt);
            }
            path = path.close();

            if i == sel {
                shape = shape.fill_path(&path, hatch_bg);
                let hatch_count = 14usize;
                for h_idx in 0..hatch_count {
                    let frac_h = (h_idx as f32 + 0.5) / hatch_count as f32;
                    let ah = a0 + span * frac_h;
                    let p_in = [
                        cx + ah.cos() * (r_inner + 2.0),
                        cy + ah.sin() * (r_inner + 2.0),
                    ];
                    let p_out = [
                        cx + (ah + 0.08).cos() * (r_outer - 2.0),
                        cy + (ah + 0.08).sin() * (r_outer - 2.0),
                    ];
                    shape = shape.line(p_in, p_out, 2.4, LineCap::Round, hatch_ink);
                }
            } else {
                shape = shape.fill_path(&path, col);
            }
            angle += frac * std::f32::consts::TAU;
        }

        shape.view_box(w, h)
    })
    .key("genre-donut-canvas")
    .size(144.0, 144.0);

    let donut_with_badge = el()
        .key("donut-wrap")
        .size(144.0, 144.0)
        .child(donut)
        .child(
            row()
                .key("donut-pct-badge")
                .absolute(82.0, 12.0)
                .h(22.0)
                .px(8.0)
                .center()
                .radius(6.0)
                .fill(t.accent_solid)
                .shadow(4.0, 12.0, t.accent_glow)
                .motion(t.spring_bouncy())
                .child(
                    text(format!("{sel_pct}%"))
                        .key(format!("donut-pct-{sel}-{sel_pct}"))
                        .font(font_num(11.0, 650.0))
                        .color(t.accent_contrast)
                        .transition(Transition::blur_replace()),
                ),
        );

    let left_stats = sunken_well("donut-left-stats", t, 10.0)
        .w(148.0)
        .padding(12.0)
        .gap(9.0)
        .child(text(format!("{sel_name} 类型")).font(font_ui(13.0, 620.0)).color(t.ink))
        .child(stat_mini_row("收录占比", format!("{sel_pct}%"), t))
        .child(stat_mini_row("片单数量", format!("{sel_count} 部"), t))
        .child(stat_mini_row("总计影片", format!("{} 部", entries.len()), t));

    let legend = col()
        .grow(1.0)
        .gap(5.0)
        .children(counts.iter().enumerate().map(|(i, (name, c))| {
            let active = i == sel;
            let cb = on_select_slice.clone();
            row()
                .key(format!("legend-{i}"))
                .role("button")
                .w_full()
                .px(8.0)
                .py(5.0)
                .radius(7.0)
                .center_y()
                .gap(8.0)
                .fill(if active { t.accent_soft } else { Color::TRANSPARENT })
                .hover_fill(if active { t.accent_soft } else { t.control_hover })
                .on_press(move |s: &mut S| cb(s, i))
                .child(el().size(10.0, 6.0).radius(3.0).fill(palette[i % palette.len()]))
                .child(
                    text(name.clone())
                        .font(font_ui(12.0, if active { 600.0 } else { 480.0 }))
                        .color(if active { t.ink } else { t.ink_secondary })
                        .grow(1.0),
                )
                .child(
                    text(format!("{c}"))
                        .font(font_num(11.5, 600.0))
                        .color(if active { t.accent } else { t.ink_muted }),
                )
        }));

    panel_card("genre-donut-card", t, 12.0)
        .grow(1.1)
        .padding(16.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .center_y()
                .child(text("片单类型分布").font(font_ui(14.0, 620.0)).color(t.ink))
                .child(el().grow(1.0))
                .child(
                    row()
                        .h(22.0)
                        .px(8.0)
                        .center()
                        .radius(5.0)
                        .fill(t.control_bg)
                        .border(1.0, t.border_subtle)
                        .child(text("全部片单").font(font_ui(11.0, 500.0)).color(t.ink_secondary)),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(14.0)
                .center_y()
                .child(left_stats)
                .child(donut_with_badge)
                .child(legend),
        )
}

fn stat_mini_row(label: &str, val: String, t: &GlassTheme) -> El {
    row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            row()
                .size(22.0, 22.0)
                .center()
                .radius(6.0)
                .fill(t.accent_soft)
                .child(text("•").font(font_ui(13.0, 700.0)).color(t.accent)),
        )
        .child(
            col()
                .gap(1.0)
                .child(text(label).font(font_ui(10.0, 450.0)).color(t.ink_muted))
                .child(text(val).font(font_num(12.5, 620.0)).color(t.ink)),
        )
}

/// Tabbed ranking & recent card inside the Obsidian / Porcelain dashboard.
pub fn curved_tab_card<S: 'static>(
    entries: &[HistoryEntry],
    active_tab: usize,
    t: &GlassTheme,
    on_switch_tab: impl Fn(&mut S, usize) + Clone + 'static,
    on_pick_movie: impl Fn(&mut S, usize) + Clone + 'static,
    on_open_history: impl Fn(&mut S) + 'static,
) -> El {
    let mut indexed: Vec<(usize, &HistoryEntry)> = entries.iter().enumerate().collect();
    if active_tab == 0 {
        indexed.sort_by(|a, b| b.1.detail.score_f32().total_cmp(&a.1.detail.score_f32()));
    }

    let tab_btn = |idx: usize, title: &'static str| {
        let on = active_tab == idx;
        let cb = on_switch_tab.clone();
        let mut btn = row()
            .key(format!("folder-tab-{idx}"))
            .role("button")
            .h_full()
            .px(12.0)
            .center()
            .radius(6.0)
            .continuous_corners()
            .fill(if on { t.surface_overlay } else { Color::TRANSPARENT })
            .hover_fill(if on { t.surface_overlay } else { t.control_hover })
            .press_scale(0.97)
            .motion(t.spring_snappy())
            .on_press(move |s: &mut S| cb(s, idx))
            .child(
                text(title)
                    .font(font_ui(12.0, if on { 600.0 } else { 500.0 }))
                    .color(if on { t.ink } else { t.ink_secondary }),
            );
        if on {
            btn = btn.border(1.0, t.border_subtle);
        }
        btn
    };

    let tab_bar = row()
        .w_full()
        .center_y()
        .child(
            row()
                .key("folder-tabs-track")
                .h(30.0)
                .padding(2.0)
                .gap(2.0)
                .radius(8.0)
                .fill(t.control_bg)
                .border(1.0, t.border_subtle)
                .child(tab_btn(0, "高分影视榜"))
                .child(tab_btn(1, "最近生成")),
        )
        .child(el().grow(1.0))
        .child(
            prism_btn("folder-expand-btn", "历史库 ↗", false, t)
                .h(26.0)
                .px(10.0)
                .on_press(on_open_history),
        );

    let rows = col()
        .w_full()
        .gap(6.0)
        .children(indexed.into_iter().take(4).enumerate().map(|(rank, (orig_idx, item))| {
            let cb = on_pick_movie.clone();
            let tint = t.spectrum[rank % t.spectrum.len()];
            row()
                .key(format!("folder-row-{orig_idx}"))
                .role("button")
                .w_full()
                .h(44.0)
                .px(10.0)
                .center_y()
                .gap(10.0)
                .radius(8.0)
                .continuous_corners()
                .fill(t.surface_sunken)
                .border(1.0, t.border_subtle)
                .hover_fill(t.control_hover)
                .press_scale(0.985)
                .motion(Spring::new(0.22, 0.2))
                .on_press(move |s: &mut S| cb(s, orig_idx))
                .child(
                    row()
                        .size(26.0, 26.0)
                        .center()
                        .radius(7.0)
                        .fill(with_alpha(tint, 0.14))
                        .child(
                            text(format!("#{}", rank + 1))
                                .font(font_num(10.5, 650.0))
                                .color(tint),
                        ),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(1.0)
                        .child(
                            text(format!("{} ({})", item.detail.vod_name, item.detail.vod_year))
                                .font(font_ui(12.5, 600.0))
                                .color(t.ink)
                                .truncate(),
                        )
                        .child(
                            text(format!("{} · {}", item.detail.vod_class, item.template_style.label()))
                                .font(font_ui(11.0, 450.0))
                                .color(t.ink_muted)
                                .truncate(),
                        ),
                )
                .child(
                    row()
                        .h(22.0)
                        .px(8.0)
                        .center()
                        .radius(6.0)
                        .fill(t.accent_soft)
                        .child(
                            text(format!("★ {}", item.detail.vod_score))
                                .font(font_num(11.0, 620.0))
                                .color(t.accent),
                        ),
                )
        }));

    panel_card("curved-tab-card", t, 12.0)
        .grow(1.0)
        .padding(16.0)
        .gap(10.0)
        .child(tab_bar)
        .child(rows)
}

#[allow(dead_code)]
pub fn _tab_hint(_: AppTab) {}
