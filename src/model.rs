use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const PAN_PRESETS: &[&str] = &[
    "夸克网盘",
    "百度网盘",
    "光鸭云盘",
    "115网盘",
    "阿里云盘",
    "迅雷云盘",
    "自定义",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppTab {
    Studio,
    Dashboard,
    History,
    Wallpaper,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TemplateStyle {
    #[default]
    Kuakeq,
    KuakeqNarrow,
    Mdb,
    Fusion,
}

impl TemplateStyle {
    pub const ALL: [TemplateStyle; 4] = [
        TemplateStyle::Kuakeq,
        TemplateStyle::KuakeqNarrow,
        TemplateStyle::Mdb,
        TemplateStyle::Fusion,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TemplateStyle::Kuakeq => "夸克圈原版",
            TemplateStyle::KuakeqNarrow => "夸克圈窄版",
            TemplateStyle::Mdb => "阳光亚克力",
            TemplateStyle::Fusion => "融合美学版",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ImgProxy {
    #[default]
    Wsrv,
    Weserv,
    Direct,
}

impl ImgProxy {
    pub const ALL: [ImgProxy; 3] = [ImgProxy::Wsrv, ImgProxy::Weserv, ImgProxy::Direct];

    pub fn label(self) -> &'static str {
        match self {
            ImgProxy::Wsrv => "wsrv.nl 代理",
            ImgProxy::Weserv => "weserv.nl 代理",
            ImgProxy::Direct => "豆瓣原图直连",
        }
    }

    pub fn prefix(self) -> &'static str {
        match self {
            ImgProxy::Wsrv => "https://wsrv.nl/?url=",
            ImgProxy::Weserv => "https://images.weserv.nl/?url=",
            ImgProxy::Direct => "",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AccentColor {
    #[default]
    Prism,
    Cyan,
    Emerald,
    Amber,
    Rose,
    Graphite,
}

impl AccentColor {
    pub const ALL: [AccentColor; 6] = [
        AccentColor::Prism,
        AccentColor::Cyan,
        AccentColor::Emerald,
        AccentColor::Amber,
        AccentColor::Rose,
        AccentColor::Graphite,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AccentColor::Prism => "棱镜紫蓝",
            AccentColor::Cyan => "极光青",
            AccentColor::Emerald => "翡翠绿",
            AccentColor::Amber => "琥珀金",
            AccentColor::Rose => "蔷薇粉",
            AccentColor::Graphite => "石墨极简",
        }
    }

    pub fn next(self) -> Self {
        match self {
            AccentColor::Prism => AccentColor::Cyan,
            AccentColor::Cyan => AccentColor::Emerald,
            AccentColor::Emerald => AccentColor::Amber,
            AccentColor::Amber => AccentColor::Rose,
            AccentColor::Rose => AccentColor::Graphite,
            AccentColor::Graphite => AccentColor::Prism,
        }
    }

    pub fn preview_hex_rgb(self) -> (u8, u8, u8) {
        match self {
            AccentColor::Prism => (124, 120, 255),
            AccentColor::Cyan => (54, 197, 230),
            AccentColor::Emerald => (47, 196, 137),
            AccentColor::Amber => (242, 181, 74),
            AccentColor::Rose => (245, 92, 132),
            AccentColor::Graphite => (160, 166, 180),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DynamicPreset {
    #[default]
    ObsidianPrism,
    SunsetSilk,
    AuroraBorealis,
    MidnightObsidian,
    DaylightPrism,
    DynamicWave,
}

impl DynamicPreset {
    pub const ALL: [DynamicPreset; 6] = [
        DynamicPreset::ObsidianPrism,
        DynamicPreset::SunsetSilk,
        DynamicPreset::AuroraBorealis,
        DynamicPreset::MidnightObsidian,
        DynamicPreset::DaylightPrism,
        DynamicPreset::DynamicWave,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DynamicPreset::ObsidianPrism => "曜石棱镜 (Prism)",
            DynamicPreset::SunsetSilk => "落日流金 (Sedela)",
            DynamicPreset::AuroraBorealis => "极光幻境 (Aurora)",
            DynamicPreset::MidnightObsidian => "暗夜曜石 (Obsidian)",
            DynamicPreset::DaylightPrism => "晴空棱镜 (Daylight)",
            DynamicPreset::DynamicWave => "流光波纹 (SilkWave)",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            DynamicPreset::ObsidianPrism => "随当前强调色实时折射的三极柔光玻璃氛围场",
            DynamicPreset::SunsetSilk => "暖橙与深梅红漂浮光斑，质感层次分明",
            DynamicPreset::AuroraBorealis => "青绿与紫罗兰极光流动渐变",
            DynamicPreset::MidnightObsidian => "沉稳深炭与钴蓝微光，高对比度",
            DynamicPreset::DaylightPrism => "通透浅蓝与暖杏色光晕，适合浅色背景",
            DynamicPreset::DynamicWave => "实时 GPU 贝塞尔丝绸波浪曲线",
        }
    }

    pub fn next(self) -> Self {
        match self {
            DynamicPreset::ObsidianPrism => DynamicPreset::SunsetSilk,
            DynamicPreset::SunsetSilk => DynamicPreset::AuroraBorealis,
            DynamicPreset::AuroraBorealis => DynamicPreset::MidnightObsidian,
            DynamicPreset::MidnightObsidian => DynamicPreset::DaylightPrism,
            DynamicPreset::DaylightPrism => DynamicPreset::DynamicWave,
            DynamicPreset::DynamicWave => DynamicPreset::ObsidianPrism,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WallpaperMode {
    Dynamic(DynamicPreset),
    StaticFile(String),
}

impl Default for WallpaperMode {
    fn default() -> Self {
        Self::Dynamic(DynamicPreset::ObsidianPrism)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GlassSettings {
    pub blur_sigma: f32,
    pub glass_alpha: f32,
    pub border_alpha: f32,
    pub anim_speed: f32,
}

impl Default for GlassSettings {
    fn default() -> Self {
        Self {
            blur_sigma: 28.0,
            glass_alpha: 0.20,
            border_alpha: 0.18,
            anim_speed: 1.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanItem {
    pub provider: String,
    pub custom_name: String,
    pub url: String,
    pub text: String,
    pub title: String,
}

impl PanItem {
    pub fn new_default(provider: &str) -> Self {
        Self {
            provider: provider.to_string(),
            custom_name: String::new(),
            url: String::new(),
            text: String::new(),
            title: String::new(),
        }
    }

    pub fn effective_name(&self) -> &str {
        if self.provider == "自定义" {
            let trimmed = self.custom_name.trim();
            if trimmed.is_empty() { "网盘" } else { trimmed }
        } else {
            &self.provider
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchItem {
    pub id: String,
    pub title: String,
    pub sub_title: String,
    pub year: String,
    pub img: String,
    pub kind: String,
    pub episode: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovieDetail {
    pub vod_name: String,
    pub vod_original_title: String,
    pub vod_year: String,
    pub vod_score: String,
    pub vod_pic: String,
    pub vod_content: String,
    pub vod_sub: String,
    pub vod_director: String,
    pub vod_writer: String,
    pub vod_actor: String,
    pub vod_class: String,
    pub vod_area: String,
    pub vod_pubdate: String,
    pub vod_lang: String,
    pub vod_duration: String,
    pub vod_episodes: String,
    #[serde(default)]
    pub is_tv: bool,
    #[serde(default)]
    pub vod_season: String,
    pub vod_doubanid: String,
    pub vod_doubanid_url: String,
    pub vod_imdbid: String,
    pub vod_imdbid_url: String,
    pub vod_yinping: Vec<String>,
    pub maoyan_score: String,
    pub maoyan_url: String,
    pub imdb_score: String,
    pub rt_score: String,
    pub mc_score: String,
    pub tmdb_score: String,
    pub tmdb_url: String,
}

impl MovieDetail {
    pub fn score_f32(&self) -> f32 {
        self.vod_score.trim().parse::<f32>().unwrap_or(0.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub detail: MovieDetail,
    pub template_style: TemplateStyle,
    pub pan_count: usize,
    pub size_text: String,
    pub timestamp: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub dark_bg: bool,
    #[serde(default)]
    pub accent: AccentColor,
    pub wallpaper: WallpaperMode,
    pub glass: GlassSettings,
    pub omdb_key: String,
    pub tmdb_key: String,
    pub default_style: TemplateStyle,
    pub default_proxy: ImgProxy,
    pub history: Vec<HistoryEntry>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            dark_bg: true,
            accent: AccentColor::Prism,
            wallpaper: WallpaperMode::default(),
            glass: GlassSettings::default(),
            omdb_key: String::new(),
            tmdb_key: String::new(),
            default_style: TemplateStyle::Kuakeq,
            default_proxy: ImgProxy::Wsrv,
            history: sample_history(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        #[cfg(target_os = "windows")]
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA")
            && !local_app_data.trim().is_empty()
        {
            return PathBuf::from(local_app_data)
                .join("DoubanGlass")
                .join("douban_glass_config.json");
        }
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("douban_glass_config.json")))
            .unwrap_or_else(|| PathBuf::from("douban_glass_config.json"))
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = std::fs::read_to_string(&path)
            && let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw)
        {
            if cfg.history.is_empty() {
                cfg.history = sample_history();
            }
            return cfg;
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {e}"))?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&path, json).map_err(|e| format!("保存配置失败: {e}"))
    }
}

pub fn sample_history() -> Vec<HistoryEntry> {
    vec![
        HistoryEntry {
            detail: MovieDetail {
                vod_name: "肖申克的救赎".into(),
                vod_original_title: "The Shawshank Redemption".into(),
                vod_year: "1994".into(),
                vod_score: "9.7".into(),
                vod_pic: "https://img3.doubanio.com/view/photo/s_ratio_poster/public/p480747492.jpg".into(),
                vod_content: "一场谋杀案使银行家安迪蒙冤入狱，谋杀妻子及其情人的指控将囚禁他终生。在肖申克监狱的希望与绝望之间，安迪用二十年时间在墙后掘出一条通往自由的隧道。".into(),
                vod_sub: "月黑高飞(港) / 刺激1995(台)".into(),
                vod_director: "弗兰克·德拉邦特".into(),
                vod_writer: "弗兰克·德拉邦特 / 斯蒂芬·金".into(),
                vod_actor: "蒂姆·罗宾斯 / 摩根·弗里曼 / 鲍勃·冈顿".into(),
                vod_class: "剧情 / 犯罪".into(),
                vod_area: "美国".into(),
                vod_pubdate: "1994-09-10(多伦多电影节)".into(),
                vod_lang: "英语".into(),
                vod_duration: "142分钟".into(),
                vod_episodes: String::new(),
                is_tv: false,
                vod_season: String::new(),
                vod_doubanid: "1292052".into(),
                vod_doubanid_url: "https://movie.douban.com/subject/1292052/".into(),
                vod_imdbid: "tt0111161".into(),
                vod_imdbid_url: "https://www.imdb.com/title/tt0111161/".into(),
                vod_yinping: vec![
                    "希望让人自由。".into(),
                    "有的人的羽毛是如此光鲜，他注定不会被关在笼子里。".into(),
                ],
                maoyan_score: "9.5".into(),
                maoyan_url: String::new(),
                imdb_score: "9.3".into(),
                rt_score: "91%".into(),
                mc_score: "82/100".into(),
                tmdb_score: "8.7".into(),
                tmdb_url: String::new(),
            },
            template_style: TemplateStyle::Mdb,
            pan_count: 2,
            size_text: "4K REMUX 62.4G".into(),
            timestamp: "今天 15:40".into(),
        },
        HistoryEntry {
            detail: MovieDetail {
                vod_name: "漫长的季节".into(),
                vod_original_title: "漫长的季节".into(),
                vod_year: "2023".into(),
                vod_score: "9.4".into(),
                vod_pic: String::new(),
                vod_content: "小城桦林，此时，出租车司机王响做梦也没想到，他还有机会遇到一个本该死去的人。横跨二十年的东北往事在秋天的金色玉米地里缓缓铺陈。".into(),
                vod_sub: "The Long Season".into(),
                vod_director: "辛爽".into(),
                vod_writer: "于小千 / 潘依然 / 陈骥".into(),
                vod_actor: "范伟 / 秦昊 / 陈明昊 / 李庚希".into(),
                vod_class: "剧情 / 悬疑 / 犯罪".into(),
                vod_area: "中国大陆".into(),
                vod_pubdate: "2023-04-22(中国大陆)".into(),
                vod_lang: "汉语普通话 / 东北话".into(),
                vod_duration: "65分钟".into(),
                vod_episodes: "12".into(),
                is_tv: true,
                vod_season: String::new(),
                vod_doubanid: "35448643".into(),
                vod_doubanid_url: "https://movie.douban.com/subject/35448643/".into(),
                vod_imdbid: "tt27564552".into(),
                vod_imdbid_url: "https://www.imdb.com/title/tt27564552/".into(),
                vod_yinping: vec!["往前看，别回头。".into()],
                maoyan_score: String::new(),
                maoyan_url: String::new(),
                imdb_score: "8.8".into(),
                rt_score: String::new(),
                mc_score: String::new(),
                tmdb_score: "8.9".into(),
                tmdb_url: String::new(),
            },
            template_style: TemplateStyle::Fusion,
            pan_count: 3,
            size_text: "4K 杜比视界 48.2G".into(),
            timestamp: "今天 14:12".into(),
        },
        HistoryEntry {
            detail: MovieDetail {
                vod_name: "沙丘2".into(),
                vod_original_title: "Dune: Part Two".into(),
                vod_year: "2024".into(),
                vod_score: "8.2".into(),
                vod_pic: String::new(),
                vod_content: "保罗·厄崔迪与契妮和弗雷曼人联手，踏上对毁灭他家族的阴谋者的复仇之路。面对一生所爱与宇宙命运之间的抉择，他必须阻止只有他能预见的可怕未来。".into(),
                vod_sub: "沙丘瀚战：第二章(港) / 沙丘：第二部(台)".into(),
                vod_director: "丹尼斯·维伦纽瓦".into(),
                vod_writer: "丹尼斯·维伦纽瓦 / 乔·斯派茨".into(),
                vod_actor: "提莫西·查拉梅 / 赞达亚 / 丽贝卡·弗格森".into(),
                vod_class: "剧情 / 动作 / 科幻 / 冒险".into(),
                vod_area: "美国 / 加拿大".into(),
                vod_pubdate: "2024-03-08(中国大陆)".into(),
                vod_lang: "英语".into(),
                vod_duration: "166分钟".into(),
                vod_episodes: String::new(),
                is_tv: false,
                vod_season: String::new(),
                vod_doubanid: "30181250".into(),
                vod_doubanid_url: "https://movie.douban.com/subject/30181250/".into(),
                vod_imdbid: "tt15239678".into(),
                vod_imdbid_url: "https://www.imdb.com/title/tt15239678/".into(),
                vod_yinping: vec!["IMAX厅震耳欲聋的视听奇观。".into()],
                maoyan_score: "9.1".into(),
                maoyan_url: String::new(),
                imdb_score: "8.5".into(),
                rt_score: "92%".into(),
                mc_score: "79/100".into(),
                tmdb_score: "8.2".into(),
                tmdb_url: String::new(),
            },
            template_style: TemplateStyle::Kuakeq,
            pan_count: 2,
            size_text: "IMAX 4K 31.8G".into(),
            timestamp: "昨天 21:05".into(),
        },
        HistoryEntry {
            detail: MovieDetail {
                vod_name: "繁花".into(),
                vod_original_title: "繁花".into(),
                vod_year: "2023".into(),
                vod_score: "8.7".into(),
                vod_pic: String::new(),
                vod_content: "九十年代的上海处处是机遇与希望。青年阿宝凭借改革开放的春风和自己的打拼跻身成为商界后起之秀，黄河路上无人不晓的宝总。".into(),
                vod_sub: "Blossoms Shanghai".into(),
                vod_director: "王家卫".into(),
                vod_writer: "秦雯 / 金宇澄".into(),
                vod_actor: "胡歌 / 马伊琍 / 唐嫣 / 辛芷蕾".into(),
                vod_class: "剧情 / 爱情".into(),
                vod_area: "中国大陆".into(),
                vod_pubdate: "2023-12-27(中国大陆)".into(),
                vod_lang: "沪语 / 汉语普通话".into(),
                vod_duration: "45分钟".into(),
                vod_episodes: "30".into(),
                is_tv: true,
                vod_season: String::new(),
                vod_doubanid: "34874432".into(),
                vod_doubanid_url: "https://movie.douban.com/subject/34874432/".into(),
                vod_imdbid: "tt13729472".into(),
                vod_imdbid_url: "https://www.imdb.com/title/tt13729472/".into(),
                vod_yinping: vec!["王家卫镜头下的黄河路夜色流光溢彩。".into()],
                maoyan_score: String::new(),
                maoyan_url: String::new(),
                imdb_score: "8.1".into(),
                rt_score: String::new(),
                mc_score: String::new(),
                tmdb_score: "8.4".into(),
                tmdb_url: String::new(),
            },
            template_style: TemplateStyle::Mdb,
            pan_count: 1,
            size_text: "4K 沪语原声 84.0G".into(),
            timestamp: "昨天 18:30".into(),
        },
        HistoryEntry {
            detail: MovieDetail {
                vod_name: "星际穿越".into(),
                vod_original_title: "Interstellar".into(),
                vod_year: "2014".into(),
                vod_score: "9.4".into(),
                vod_pic: String::new(),
                vod_content: "近未来的地球黄沙遍野，小麦、秋葵等基础农作物相继因枯萎病灭绝，人类不再像从前那样仰望星空，放纵想象力和灵感的迸发，而是每日在沙尘暴的肆虐下倒数着所剩不多的光景。".into(),
                vod_sub: "星际启示录(港) / 星际效应(台)".into(),
                vod_director: "克里斯托弗·诺兰".into(),
                vod_writer: "乔纳森·诺兰 / 克里斯托弗·诺兰".into(),
                vod_actor: "马修·麦康纳 / 安妮·海瑟薇 / 杰西卡·查斯坦".into(),
                vod_class: "剧情 / 科幻 / 冒险".into(),
                vod_area: "美国 / 英国 / 加拿大".into(),
                vod_pubdate: "2014-11-12(中国大陆)".into(),
                vod_lang: "英语".into(),
                vod_duration: "169分钟".into(),
                vod_episodes: String::new(),
                is_tv: false,
                vod_season: String::new(),
                vod_doubanid: "1889243".into(),
                vod_doubanid_url: "https://movie.douban.com/subject/1889243/".into(),
                vod_imdbid: "tt0816692".into(),
                vod_imdbid_url: "https://www.imdb.com/title/tt0816692/".into(),
                vod_yinping: vec!["爱是唯一可以超越时间与空间的事物。".into()],
                maoyan_score: "9.3".into(),
                maoyan_url: String::new(),
                imdb_score: "8.7".into(),
                rt_score: "73%".into(),
                mc_score: "74/100".into(),
                tmdb_score: "8.4".into(),
                tmdb_url: String::new(),
            },
            template_style: TemplateStyle::Fusion,
            pan_count: 2,
            size_text: "IMAX 原盘 76.5G".into(),
            timestamp: "3天前".into(),
        },
        HistoryEntry {
            detail: MovieDetail {
                vod_name: "好东西".into(),
                vod_original_title: "Her Story".into(),
                vod_year: "2024".into(),
                vod_score: "9.1".into(),
                vod_pic: String::new(),
                vod_content: "爱逞强的单亲妈妈王铁梅带小孩王茉莉搬到新家，结识了所谓清醒恋爱脑的邻居小叶。两位性格迥异的女性在日常相处中互相慰藉、共同成长。".into(),
                vod_sub: "Her Story".into(),
                vod_director: "邵艺辉".into(),
                vod_writer: "邵艺辉".into(),
                vod_actor: "宋佳 / 钟楚曦 / 曾慕梅 / 章宇".into(),
                vod_class: "剧情 / 喜剧 / 爱情".into(),
                vod_area: "中国大陆".into(),
                vod_pubdate: "2024-11-22(中国大陆)".into(),
                vod_lang: "汉语普通话".into(),
                vod_duration: "123分钟".into(),
                vod_episodes: String::new(),
                is_tv: false,
                vod_season: String::new(),
                vod_doubanid: "36154853".into(),
                vod_doubanid_url: "https://movie.douban.com/subject/36154853/".into(),
                vod_imdbid: "tt33368635".into(),
                vod_imdbid_url: "https://www.imdb.com/title/tt33368635/".into(),
                vod_yinping: vec!["轻盈又犀利的当代都市喜剧。".into()],
                maoyan_score: "9.5".into(),
                maoyan_url: String::new(),
                imdb_score: "8.0".into(),
                rt_score: String::new(),
                mc_score: String::new(),
                tmdb_score: "8.1".into(),
                tmdb_url: String::new(),
            },
            template_style: TemplateStyle::Kuakeq,
            pan_count: 1,
            size_text: "4K 高码 14.2G".into(),
            timestamp: "4天前".into(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_history_has_valid_scores() {
        let h = sample_history();
        assert_eq!(h.len(), 6);
        assert!((h[0].detail.score_f32() - 9.7).abs() < 0.01);
    }

    #[test]
    fn config_roundtrip() {
        let cfg = AppConfig::default();
        let json = serde_json::to_string(&cfg).expect("serialize");
        let parsed: AppConfig = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed.dark_bg, cfg.dark_bg);
        assert_eq!(parsed.history.len(), cfg.history.len());
    }
}
