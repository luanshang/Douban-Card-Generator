#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![cfg_attr(not(test), forbid(unsafe_code))]

mod api;
mod charts;
mod model;
mod state;
mod template;
mod theme;
mod ui;
mod wallpaper;

use crate::api::fetch_image_rgba;
use crate::model::{AccentColor, AppTab, DynamicPreset, WallpaperMode};
use crate::state::AppState;
use rune::{App, AppSpec, Key, KeyEvent, Pixels, Titlebar, Tx};

fn setup(s: &mut AppState, waker: rune::Waker) {
    s.search_worker.set_waker(waker.clone());
    s.detail_worker.set_waker(waker.clone());
    s.poster_worker.set_waker(waker.clone());
    s.thumb_worker.set_waker(waker.clone());
    s.wallpaper_worker.set_waker(waker);
}

fn poll(s: &mut AppState, now: f64, _tx: &mut Tx) -> bool {
    let mut changed = false;
    s.time_sec = now;

    if let Some((_, _)) = &s.toast
        && now >= s.toast_until
    {
        s.toast = None;
        changed = true;
    }

    if let Some(res) = s.search_worker.take() {
        s.loading_label = None;
        match res {
            Ok(items) => {
                if items.is_empty() {
                    s.show_toast("未找到相关影视，请尝试更换关键词或直接输入豆瓣ID", true);
                } else {
                    s.search_results = items;
                    s.search_modal_open = true;
                    // Prefetch first thumbnail asynchronously
                    if let Some(first) = s.search_results.first().filter(|x| !x.img.is_empty()) {
                        let id = first.id.clone();
                        let url = first.img.clone();
                        s.thumb_worker.request(id.clone(), move |item_id| {
                            (item_id, fetch_image_rgba(&url))
                        });
                    }
                }
            }
            Err(err) => s.show_toast(err, true),
        }
        changed = true;
    }

    if let Some(res) = s.detail_worker.take() {
        s.loading_label = None;
        match res {
            Ok(detail) => {
                let name = detail.vod_name.clone();
                s.apply_detail(detail, true);
                s.show_toast(format!("已获取「{name}」并生成模板 ✓"), false);
            }
            Err(err) => s.show_toast(err, true),
        }
        changed = true;
    }

    if let Some((url, res)) = s.poster_worker.take() {
        if url == s.poster_url_loaded {
            match res {
                Ok((w, h, rgba, raw)) => {
                    let px = Pixels::new();
                    px.set(w, h, rgba);
                    s.poster_pixels = Some(px);
                    s.poster_raw_bytes = Some(raw);
                    changed = true;
                }
                Err(_) => {
                    s.poster_pixels = None;
                }
            }
        }
    }

    if let Some((item_id, res)) = s.thumb_worker.take() {
        if let Ok((w, h, rgba, _)) = res {
            let px = Pixels::new();
            px.set(w, h, rgba);
            s.search_thumbs.insert(item_id, px);
            // Queue next uncached thumbnail if modal is open
            if s.search_modal_open {
                if let Some(next) = s
                    .search_results
                    .iter()
                    .find(|it| !it.img.is_empty() && !s.search_thumbs.contains_key(&it.id))
                {
                    let nid = next.id.clone();
                    let nurl = next.img.clone();
                    s.thumb_worker.request(nid, move |id| (id, fetch_image_rgba(&nurl)));
                }
            }
            changed = true;
        }
    }

    if let Some((path, res)) = s.wallpaper_worker.take() {
        s.loading_label = None;
        match res {
            Ok((w, h, rgba)) => {
                let px = Pixels::new();
                px.set(w, h, rgba);
                s.static_wallpaper_pixels = Some(px);
                s.config.wallpaper = WallpaperMode::StaticFile(path);
                let _ = s.config.save();
                s.show_toast("自定义静态壁纸已生效 ✓", false);
            }
            Err(err) => s.show_toast(err, true),
        }
        changed = true;
    }

    if matches!(s.config.wallpaper, WallpaperMode::Dynamic(_)) && !s.reduced_motion {
        changed = true;
    }

    changed
}

fn on_key(s: &mut AppState, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    match &ev.key {
        Key::Escape if s.search_modal_open => {
            s.search_modal_open = false;
            true
        }
        Key::Command('1') => {
            s.active_tab = AppTab::Studio;
            true
        }
        Key::Command('2') => {
            s.active_tab = AppTab::Dashboard;
            true
        }
        Key::Command('3') => {
            s.active_tab = AppTab::History;
            true
        }
        Key::Command('4') => {
            s.active_tab = AppTab::Wallpaper;
            true
        }
        Key::Command('5') => {
            s.active_tab = AppTab::Settings;
            true
        }
        _ => false,
    }
}

fn scene_dashboard(s: &mut AppState) {
    s.active_tab = AppTab::Dashboard;
    s.config.dark_bg = true;
    s.config.accent = AccentColor::Prism;
    s.config.wallpaper = WallpaperMode::Dynamic(DynamicPreset::ObsidianPrism);
    s.reduced_motion = true;
}

fn scene_dashboard_light(s: &mut AppState) {
    s.active_tab = AppTab::Dashboard;
    s.config.dark_bg = false;
    s.config.accent = AccentColor::Prism;
    s.config.wallpaper = WallpaperMode::Dynamic(DynamicPreset::ObsidianPrism);
    s.reduced_motion = true;
}

fn scene_studio(s: &mut AppState) {
    s.active_tab = AppTab::Studio;
    s.config.dark_bg = true;
    s.config.accent = AccentColor::Prism;
    s.config.wallpaper = WallpaperMode::Dynamic(DynamicPreset::ObsidianPrism);
    s.reduced_motion = true;
}

fn scene_studio_light(s: &mut AppState) {
    s.active_tab = AppTab::Studio;
    s.config.dark_bg = false;
    s.config.accent = AccentColor::Prism;
    s.config.wallpaper = WallpaperMode::Dynamic(DynamicPreset::ObsidianPrism);
    s.reduced_motion = true;
}

fn scene_studio_narrow(s: &mut AppState) {
    s.active_tab = AppTab::Studio;
    s.selected_style = crate::model::TemplateStyle::KuakeqNarrow;
    s.show_multisite_drawer = true;
    s.refresh_outputs();
    s.config.dark_bg = true;
    s.config.accent = AccentColor::Prism;
    s.config.wallpaper = WallpaperMode::Dynamic(DynamicPreset::ObsidianPrism);
    s.reduced_motion = true;
}

fn scene_wallpaper(s: &mut AppState) {
    s.active_tab = AppTab::Wallpaper;
    s.config.dark_bg = true;
    s.config.accent = AccentColor::Prism;
    s.config.wallpaper = WallpaperMode::Dynamic(DynamicPreset::ObsidianPrism);
    s.reduced_motion = true;
}

fn scene_static_demo(s: &mut AppState) {
    let (w, h) = (128u32, 80u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let fx = x as f32 / w as f32;
            let fy = y as f32 / h as f32;
            let r = (24.0 + 185.0 * (1.0 - fx) * fy + 45.0 * fx) as u8;
            let g = (26.0 + 86.0 * (1.0 - fy) + 64.0 * fx * (1.0 - fy)) as u8;
            let b = (42.0 + 120.0 * fx + 55.0 * (1.0 - fx) * (1.0 - fy)) as u8;
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
    }
    let px = Pixels::new();
    px.set(w, h, rgba);
    s.static_wallpaper_pixels = Some(px);
    s.config.wallpaper = WallpaperMode::StaticFile("procedural-demo.png".to_string());
    s.active_tab = AppTab::Dashboard;
    s.config.dark_bg = true;
    s.reduced_motion = true;
}

fn main() {
    App::new(AppSpec::<AppState> {
        setup: Some(setup),
        poll: Some(poll),
        on_key: Some(on_key),
        scenes: &[
            ("dashboard", scene_dashboard),
            ("dashboard-light", scene_dashboard_light),
            ("studio", scene_studio),
            ("studio-light", scene_studio_light),
            ("studio-narrow", scene_studio_narrow),
            ("wallpaper", scene_wallpaper),
            ("static-demo", scene_static_demo),
        ],
        ..AppSpec::new("Douban Glass · Prism Edition", (1280.0, 820.0), AppState::new, ui::view)
    })
    .titlebar(Titlebar::new(60.0))
    .prewarm_effects(true)
    .run();
}
