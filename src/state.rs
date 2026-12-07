use crate::api::{
    extract_douban_id, fetch_douban_detail, fetch_image_rgba, load_local_image_rgba,
    parse_pan_smart_text, search_douban,
};
use crate::charts::ChartRange;
use crate::model::{
    AccentColor, AppConfig, AppTab, DynamicPreset, HistoryEntry, ImgProxy, MovieDetail,
    PAN_PRESETS, PanItem, SearchItem, TemplateStyle, WallpaperMode,
};
use crate::template::{TemplateOptions, build_template};
use rune::{FileDialogOptions, Latest, Pixels, TextEdit, Tx};
use std::collections::HashMap;
use std::path::Path;

pub struct PanRowEdit {
    pub provider: String,
    pub custom_name: TextEdit,
    pub url: TextEdit,
    pub text: TextEdit,
    pub title: TextEdit,
}

impl PanRowEdit {
    pub fn from_item(item: &PanItem) -> Self {
        Self {
            provider: item.provider.clone(),
            custom_name: TextEdit::new(&item.custom_name),
            url: TextEdit::new(&item.url),
            text: TextEdit::new(&item.text),
            title: TextEdit::new(&item.title),
        }
    }

    pub fn to_item(&self) -> PanItem {
        PanItem {
            provider: self.provider.clone(),
            custom_name: self.custom_name.text.clone(),
            url: self.url.text.clone(),
            text: self.text.text.clone(),
            title: self.title.text.clone(),
        }
    }
}

pub struct AppState {
    pub active_tab: AppTab,
    pub config: AppConfig,
    pub time_sec: f64,
    pub reduced_motion: bool,

    // Search & studio fields
    pub query_edit: TextEdit,
    pub custom_pic_edit: TextEdit,
    pub pan_smart_edit: TextEdit,
    pub pan_rows: Vec<PanRowEdit>,

    // Multi-site score overrides
    pub show_multisite_drawer: bool,
    pub douban_score_edit: TextEdit,
    pub imdb_score_edit: TextEdit,
    pub tmdb_score_edit: TextEdit,
    pub maoyan_score_edit: TextEdit,
    pub mtime_score_edit: TextEdit,
    pub rt_score_edit: TextEdit,

    // Settings edits
    pub omdb_key_edit: TextEdit,
    pub tmdb_key_edit: TextEdit,

    // History filter
    pub history_filter_edit: TextEdit,

    // Outputs
    pub selected_style: TemplateStyle,
    pub selected_proxy: ImgProxy,
    pub show_html_source: bool,
    pub html_output_edit: TextEdit,
    pub current_detail: Option<MovieDetail>,
    pub poster_pixels: Option<Pixels>,
    pub poster_url_loaded: String,
    pub poster_raw_bytes: Option<Vec<u8>>,

    // Search results modal
    pub search_results: Vec<SearchItem>,
    pub search_modal_open: bool,
    pub search_thumbs: HashMap<String, Pixels>,

    // Dashboard interactive states
    pub chart_selected_idx: usize,
    pub chart_range: ChartRange,
    pub donut_selected_idx: usize,
    pub folder_tab_idx: usize,

    // Wallpaper state
    pub static_wallpaper_pixels: Option<Pixels>,
    pub wallpaper_drop_hover: bool,

    // Workers
    pub search_worker: Latest<Result<Vec<SearchItem>, String>>,
    pub detail_worker: Latest<Result<MovieDetail, String>>,
    pub poster_worker: Latest<(String, Result<(u32, u32, Vec<u8>, Vec<u8>), String>)>,
    pub thumb_worker: Latest<(String, Result<(u32, u32, Vec<u8>, Vec<u8>), String>)>,
    pub wallpaper_worker: Latest<(String, Result<(u32, u32, Vec<u8>), String>)>,

    // Feedback
    pub loading_label: Option<String>,
    pub toast: Option<(String, bool)>,
    pub toast_until: f64,
}

impl AppState {
    pub fn new() -> Self {
        let config = AppConfig::load();
        let selected_style = config.default_style;
        let selected_proxy = config.default_proxy;
        let omdb_key_edit = TextEdit::new(&config.omdb_key);
        let tmdb_key_edit = TextEdit::new(&config.tmdb_key);
        let initial_detail = config.history.first().map(|h| h.detail.clone());

        let mut state = Self {
            active_tab: AppTab::Studio,
            config,
            time_sec: 0.0,
            reduced_motion: false,
            query_edit: TextEdit::new(""),
            custom_pic_edit: TextEdit::new(""),
            pan_smart_edit: TextEdit::new(""),
            pan_rows: vec![PanRowEdit::from_item(&PanItem::new_default("夸克网盘"))],
            show_multisite_drawer: false,
            douban_score_edit: TextEdit::new(""),
            imdb_score_edit: TextEdit::new(""),
            tmdb_score_edit: TextEdit::new(""),
            maoyan_score_edit: TextEdit::new(""),
            mtime_score_edit: TextEdit::new(""),
            rt_score_edit: TextEdit::new(""),
            omdb_key_edit,
            tmdb_key_edit,
            history_filter_edit: TextEdit::new(""),
            selected_style,
            selected_proxy,
            show_html_source: true,
            html_output_edit: TextEdit::new(""),
            current_detail: None,
            poster_pixels: None,
            poster_url_loaded: String::new(),
            poster_raw_bytes: None,
            search_results: Vec::new(),
            search_modal_open: false,
            search_thumbs: HashMap::new(),
            chart_selected_idx: 1,
            chart_range: ChartRange::All,
            donut_selected_idx: 0,
            folder_tab_idx: 0,
            static_wallpaper_pixels: None,
            wallpaper_drop_hover: false,
            search_worker: Latest::default(),
            detail_worker: Latest::default(),
            poster_worker: Latest::default(),
            thumb_worker: Latest::default(),
            wallpaper_worker: Latest::default(),
            loading_label: None,
            toast: None,
            toast_until: 0.0,
        };

        if let WallpaperMode::StaticFile(path) = &state.config.wallpaper.clone()
            && !path.is_empty()
        {
            if let Ok((w, h, rgba)) = load_local_image_rgba(Path::new(path)) {
                let px = Pixels::new();
                px.set(w, h, rgba);
                state.static_wallpaper_pixels = Some(px);
            }
        }

        if let Some(detail) = initial_detail {
            state.apply_detail(detail, false);
        }

        state
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, is_error: bool) {
        self.toast = Some((msg.into(), is_error));
        self.toast_until = self.time_sec + 2.8;
    }

    pub fn apply_detail(&mut self, detail: MovieDetail, record_history: bool) {
        self.douban_score_edit = TextEdit::new(&detail.vod_score);
        self.imdb_score_edit = TextEdit::new(&detail.imdb_score);
        self.tmdb_score_edit = TextEdit::new(&detail.tmdb_score);
        self.maoyan_score_edit = TextEdit::new(&detail.maoyan_score);
        self.rt_score_edit = TextEdit::new(&detail.rt_score);

        let pic_url = detail.vod_pic.clone();
        self.current_detail = Some(detail.clone());
        self.refresh_outputs();

        if record_history {
            let entry = HistoryEntry {
                detail,
                template_style: self.selected_style,
                pan_count: self
                    .pan_rows
                    .iter()
                    .filter(|r| !r.url.text.trim().is_empty())
                    .count(),
                size_text: String::new(),
                timestamp: "刚刚".to_string(),
            };
            self.config
                .history
                .retain(|h| h.detail.vod_doubanid != entry.detail.vod_doubanid);
            self.config.history.insert(0, entry);
            self.config.history.truncate(40);
            let _ = self.config.save();
        }

        if !pic_url.is_empty() && pic_url != self.poster_url_loaded {
            self.poster_url_loaded = pic_url.clone();
            self.poster_worker.request(pic_url.clone(), move |url| {
                let res = fetch_image_rgba(&url);
                (url, res)
            });
        }
    }

    pub fn refresh_outputs(&mut self) {
        let Some(detail) = &self.current_detail else {
            return;
        };
        let pan_items: Vec<PanItem> = self.pan_rows.iter().map(PanRowEdit::to_item).collect();
        let (html, _title) = build_template(
            detail,
            &TemplateOptions {
                style: self.selected_style,
                img_proxy: self.selected_proxy,
                custom_pic: &self.custom_pic_edit.text,
                size_text: "",
                pan_items: &pan_items,
                douban_override: &self.douban_score_edit.text,
                imdb_override: &self.imdb_score_edit.text,
                tmdb_override: &self.tmdb_score_edit.text,
                maoyan_override: &self.maoyan_score_edit.text,
                mtime_override: &self.mtime_score_edit.text,
                rt_override: &self.rt_score_edit.text,
            },
        );
        self.html_output_edit = TextEdit::new(&html);
    }

    pub fn trigger_search(&mut self) {
        let raw = self.query_edit.text.trim().to_string();
        if raw.is_empty() {
            self.show_toast("请输入剧名、电影名、豆瓣ID或链接", true);
            return;
        }
        if let Some(id) = extract_douban_id(&raw) {
            self.trigger_detail(&id);
            return;
        }
        self.loading_label = Some(format!("正在搜索「{raw}」..."));
        self.search_worker.request(raw, |q| search_douban(&q));
    }

    pub fn trigger_detail(&mut self, douban_id: &str) {
        self.search_modal_open = false;
        self.loading_label = Some(format!("正在获取豆瓣详情 ({douban_id})..."));
        let omdb = self.config.omdb_key.clone();
        let tmdb = self.config.tmdb_key.clone();
        self.detail_worker.request(douban_id.to_string(), move |id| {
            fetch_douban_detail(&id, &omdb, &tmdb)
        });
    }

    pub fn parse_smart_pan(&mut self) {
        let parsed = parse_pan_smart_text(&self.pan_smart_edit.text);
        if parsed.is_empty() {
            self.show_toast("未识别到有效的 http/https 网盘链接", true);
            return;
        }
        let count = parsed.len();
        self.pan_rows = parsed.iter().map(PanRowEdit::from_item).collect();
        self.refresh_outputs();
        self.show_toast(format!("已自动解析并填入 {count} 条网盘链接"), false);
    }

    pub fn add_pan_row(&mut self) {
        self.pan_rows
            .push(PanRowEdit::from_item(&PanItem::new_default("百度网盘")));
        self.refresh_outputs();
    }

    pub fn remove_pan_row(&mut self, idx: usize) {
        if self.pan_rows.len() > 1 && idx < self.pan_rows.len() {
            self.pan_rows.remove(idx);
            self.refresh_outputs();
        }
    }

    pub fn cycle_pan_provider(&mut self, idx: usize) {
        if let Some(row) = self.pan_rows.get_mut(idx) {
            let pos = PAN_PRESETS
                .iter()
                .position(|&p| p == row.provider)
                .unwrap_or(0);
            let next = PAN_PRESETS[(pos + 1) % PAN_PRESETS.len()];
            row.provider = next.to_string();
            self.refresh_outputs();
        }
    }

    pub fn copy_html(&mut self, tx: &mut Tx) {
        if self.html_output_edit.text.is_empty() {
            self.show_toast("请先获取影视信息", true);
            return;
        }
        tx.copy(self.html_output_edit.text.clone());
        self.show_toast("已复制 HTML 源码，可直接粘贴到编辑器「HTML源码」✓", false);
    }

    pub fn save_poster(&mut self, tx: &mut Tx) {
        let Some(bytes) = self.poster_raw_bytes.clone() else {
            self.show_toast("当前没有可保存的海报数据（请先获取在线海报）", true);
            return;
        };
        let default_name = self
            .current_detail
            .as_ref()
            .map(|d| format!("{}.jpg", d.vod_name.replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_")))
            .unwrap_or_else(|| "poster.jpg".to_string());
        let opts = FileDialogOptions {
            title: "保存豆瓣海报".into(),
            file_name: Some(default_name),
            ..Default::default()
        };
        tx.save_file(opts, move |s: &mut AppState, res, _| match res {
            Ok(Some(path)) => match std::fs::write(&path, &bytes) {
                Ok(()) => s.show_toast(format!("海报已保存至 {}", path.display()), false),
                Err(e) => s.show_toast(format!("写入海报失败: {e}"), true),
            },
            Ok(None) => {}
            Err(e) => s.show_toast(format!("保存对话框异常: {e}"), true),
        });
    }

    pub fn pick_static_wallpaper(&mut self, tx: &mut Tx) {
        let opts = FileDialogOptions {
            title: "选择自定义静态壁纸 (PNG / JPG / WEBP)".into(),
            ..Default::default()
        };
        tx.open_file(opts, |s: &mut AppState, res, _| match res {
            Ok(Some(path)) => s.load_static_wallpaper_path(&path),
            Ok(None) => {}
            Err(e) => s.show_toast(format!("打开文件失败: {e}"), true),
        });
    }

    pub fn load_static_wallpaper_path(&mut self, path: &Path) {
        let path_str = path.to_string_lossy().to_string();
        self.loading_label = Some("正在加载自定义壁纸...".to_string());
        self.wallpaper_worker.request(path_str.clone(), move |p| {
            let res = load_local_image_rgba(Path::new(&p));
            (p, res)
        });
    }

    pub fn set_dynamic_wallpaper(&mut self, preset: DynamicPreset) {
        self.config.wallpaper = WallpaperMode::Dynamic(preset);
        let _ = self.config.save();
        self.show_toast(format!("已切换壁纸：{}", preset.label()), false);
    }

    pub fn toggle_dark_bg(&mut self) {
        self.config.dark_bg = !self.config.dark_bg;
        let _ = self.config.save();
    }

    pub fn set_accent(&mut self, accent: AccentColor) {
        self.config.accent = accent;
        let _ = self.config.save();
        self.show_toast(format!("已切换强调色：{}", accent.label()), false);
    }

    pub fn cycle_accent(&mut self) {
        self.set_accent(self.config.accent.next());
    }

    pub fn cycle_dynamic_preset(&mut self) {
        let next = match &self.config.wallpaper {
            WallpaperMode::Dynamic(p) => p.next(),
            WallpaperMode::StaticFile(_) => DynamicPreset::ObsidianPrism,
        };
        self.set_dynamic_wallpaper(next);
    }

    pub fn save_settings(&mut self) {
        self.config.omdb_key = self.omdb_key_edit.text.trim().to_string();
        self.config.tmdb_key = self.tmdb_key_edit.text.trim().to_string();
        self.config.default_style = self.selected_style;
        self.config.default_proxy = self.selected_proxy;
        match self.config.save() {
            Ok(()) => self.show_toast("配置已保存至本地 ✓", false),
            Err(e) => self.show_toast(e, true),
        }
    }

    pub fn load_history_entry(&mut self, idx: usize) {
        if let Some(entry) = self.config.history.get(idx).cloned() {
            self.selected_style = entry.template_style;
            self.apply_detail(entry.detail, false);
            self.active_tab = AppTab::Studio;
            self.show_toast("已载入工作台", false);
        }
    }
}
