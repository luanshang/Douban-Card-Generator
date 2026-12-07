pub mod dashboard;
pub mod history;
pub mod modals;
pub mod settings;
pub mod sidebar;
pub mod studio;
pub mod topbar;
pub mod wallpaper_view;

use crate::model::AppTab;
use crate::state::AppState;
use crate::theme::{GlassTheme, font_ui, with_alpha};
use crate::wallpaper::wallpaper_layer;
use rune::tok::type_;
use rune::{Cx, El, ScrollSpec, Transition, col, el, row, text};

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let t = GlassTheme::new(s.config.dark_bg, s.config.accent, s.config.glass);
    cx.caption_color(t.ink);
    cx.titlebar_height(60.0);
    let insets = cx.chrome_insets();

    let bg = wallpaper_layer(
        &s.config.wallpaper,
        s.static_wallpaper_pixels.as_ref(),
        &t,
        s.time_sec,
        s.reduced_motion,
    );

    let main_body = match s.active_tab {
        AppTab::Studio => studio::studio_view(s, &t),
        AppTab::Dashboard => dashboard::dashboard_view(s, &t),
        AppTab::History => history::history_view(s, &t),
        AppTab::Wallpaper => wallpaper_view::wallpaper_view(s, &t),
        AppTab::Settings => settings::settings_view(s, &t),
    };

    let page_transition = Transition::opacity()
        .combined(Transition::offset(0.0, 12.0))
        .combined(Transition::scale(0.99));

    let animated_page = col()
        .key(format!("page-{:?}", s.active_tab))
        .w_full()
        .transition(page_transition)
        .transition_motion(t.spring_smooth(), t.spring_snappy())
        .child(main_body);

    let content_scroll = col()
        .key("main-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(20.0)
        .pt(6.0)
        .pb(16.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .scroll_edge_fade(10.0)
        .child(animated_page);

    let content_sheet = col()
        .key("content-sheet")
        .grow(1.0)
        .h_full()
        .radius(12.0)
        .continuous_corners()
        .clip_rounded(12.0)
        .fill(t.surface_base)
        .border(1.0, t.border_subtle)
        .shadow(10.0, 30.0, with_alpha(t.shadow_color, if t.dark { 0.55 } else { 0.14 }))
        .child(topbar::toolbar_view(s, &t, insets))
        .child(topbar::title_row_view(s, &t))
        .child(content_scroll)
        .child(topbar::status_bar_view(s, &t));

    let shell = row()
        .key("shell")
        .w_full()
        .h_full()
        .padding(8.0)
        .gap(8.0)
        .child(sidebar::sidebar_view(s, &t))
        .child(content_sheet);

    let mut root = el()
        .key("app-root")
        .w_full()
        .h_full()
        .on_drop_files(|s: &mut AppState, files, _| {
            if let Some(first) = files.iter().find(|p| {
                p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|ext| {
                        matches!(
                            ext.to_ascii_lowercase().as_str(),
                            "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp"
                        )
                    })
            }) {
                s.load_static_wallpaper_path(first);
            } else {
                s.show_toast("请拖入 PNG / JPG / WEBP 图片文件以更换壁纸", true);
            }
        })
        .on_drop_hover(|s: &mut AppState, over, _| {
            s.wallpaper_drop_hover = over;
        })
        .child(bg)
        .child(shell);

    if s.search_modal_open {
        root = root.child(modals::search_modal(s, &t));
    }

    if let Some((msg, is_err)) = &s.toast {
        root = root.child(modals::toast_banner(msg, *is_err, &t));
    }

    if s.wallpaper_drop_hover {
        root = root.child(
            row()
                .key("drop-overlay")
                .pin(Some(16.0), Some(16.0), Some(16.0), Some(16.0))
                .center()
                .radius(18.0)
                .backdrop_blur(14.0)
                .fill(t.accent_soft)
                .border(2.0, t.accent)
                .transition(Transition::opacity().combined(Transition::scale(0.96)))
                .child(
                    text("松开鼠标，立即将此图片设为自定义背景壁纸")
                        .font(font_ui(18.0, 650.0))
                        .color(t.ink),
                ),
        );
    }

    if let Some(loading) = &s.loading_label {
        root = root.child(
            row()
                .key("loading-chip")
                .pin(None, Some(68.0), Some(20.0), None)
                .h(30.0)
                .px(12.0)
                .center()
                .gap(8.0)
                .radius(10.0)
                .backdrop_blur(12.0)
                .fill(t.glass_surface_elevated)
                .border(1.0, t.border_default)
                .transition(Transition::opacity().combined(Transition::scale(0.92)))
                .child(el().size(7.0, 7.0).radius(3.5).fill(t.accent))
                .child(text(loading.clone()).font(type_::LABEL).color(t.ink)),
        );
    }

    root
}
