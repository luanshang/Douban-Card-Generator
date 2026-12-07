use crate::model::{MovieDetail, PanItem, SearchItem};
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

fn agent_with_timeout(secs: u64) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(secs))
        .timeout_read(Duration::from_secs(secs))
        .build()
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{b:02X}"));
            }
        }
    }
    out
}

pub fn extract_douban_id(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if let Ok(re_url) = Regex::new(r"/subject/(\d+)")
        && let Some(caps) = re_url.captures(trimmed)
        && let Some(m) = caps.get(1)
    {
        return Some(m.as_str().to_string());
    }
    if let Ok(re_id) = Regex::new(r"^\d{6,}$")
        && re_id.is_match(trimmed)
    {
        return Some(trimmed.to_string());
    }
    None
}

fn fetch_json(url: &str, referer: &str, timeout_secs: u64) -> Result<Value, String> {
    let agent = agent_with_timeout(timeout_secs);
    let resp = agent
        .get(url)
        .set("User-Agent", UA)
        .set("Accept", "application/json, text/plain, */*")
        .set("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .set("Referer", referer)
        .call()
        .map_err(|e| format!("请求失败: {e}"))?;
    resp.into_json::<Value>()
        .map_err(|e| format!("JSON 解析失败: {e}"))
}

pub fn search_douban(query: &str) -> Result<Vec<SearchItem>, String> {
    let q = query.trim();
    if q.is_empty() {
        return Err("请输入剧名、电影名、豆瓣ID或链接".to_string());
    }
    let url = format!("https://movie.douban.com/j/subject_suggest?q={}", url_encode(q));
    let val = fetch_json(&url, "https://movie.douban.com/", 10)?;
    let arr = val.as_array().ok_or_else(|| "豆瓣搜索返回格式异常".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        out.push(SearchItem {
            id: item.get("id").and_then(Value::as_str).unwrap_or("").to_string(),
            title: item.get("title").and_then(Value::as_str).unwrap_or("").to_string(),
            sub_title: item.get("sub_title").and_then(Value::as_str).unwrap_or("").to_string(),
            year: item.get("year").and_then(Value::as_str).unwrap_or("").to_string(),
            img: item.get("img").and_then(Value::as_str).unwrap_or("").to_string(),
            kind: item.get("type").and_then(Value::as_str).unwrap_or("").to_string(),
            episode: item.get("episode").and_then(Value::as_str).unwrap_or("").to_string(),
        });
    }
    Ok(out)
}

fn fetch_maoyan_info(title: &str, year: &str) -> (String, String) {
    if title.is_empty() {
        return (String::new(), String::new());
    }
    let url = format!(
        "https://i.maoyan.com/apollo/ajax/search?kw={}&cityId=1&stype=-1",
        url_encode(title)
    );
    let Ok(val) = fetch_json(&url, "https://i.maoyan.com/", 4) else {
        return (String::new(), String::new());
    };
    let Some(list) = val.get("movies").and_then(|m| m.get("list")).and_then(Value::as_array) else {
        return (String::new(), String::new());
    };
    for m in list {
        let nm = m.get("nm").and_then(Value::as_str).unwrap_or("").trim();
        let pub_desc = m.get("pubDesc").and_then(Value::as_str).unwrap_or("");
        let sc = m.get("sc").and_then(Value::as_f64).unwrap_or(0.0);
        let mid = m.get("id").and_then(Value::as_i64).unwrap_or(0);
        if mid > 0 && sc > 0.0 && ((!year.is_empty() && pub_desc.contains(year)) || nm == title) {
            return (format!("{sc}"), format!("https://www.maoyan.com/films/{mid}"));
        }
    }
    for m in list {
        let sc = m.get("sc").and_then(Value::as_f64).unwrap_or(0.0);
        let mid = m.get("id").and_then(Value::as_i64).unwrap_or(0);
        if mid > 0 && sc > 0.0 {
            return (format!("{sc}"), format!("https://www.maoyan.com/films/{mid}"));
        }
    }
    (String::new(), String::new())
}

fn fetch_imdb_id_suggest(query: &str, year: &str) -> String {
    if query.is_empty() {
        return String::new();
    }
    let slug = Regex::new(r"[^a-zA-Z0-9]+")
        .map(|re| re.replace_all(query, "_").trim_matches('_').to_string())
        .unwrap_or_else(|_| query.to_string());
    let slug = if slug.is_empty() { query.to_string() } else { slug };
    let url = format!("https://v3.sg.media-imdb.com/suggestion/x/{}.json", url_encode(&slug));
    let Ok(val) = fetch_json(&url, "https://www.imdb.com/", 4) else {
        return String::new();
    };
    if let Some(items) = val.get("d").and_then(Value::as_array) {
        for item in items {
            let iid = item.get("id").and_then(Value::as_str).unwrap_or("");
            if !iid.starts_with("tt") {
                continue;
            }
            let iy = item
                .get("y")
                .map(|v| match v {
                    Value::Number(n) => n.to_string(),
                    Value::String(s) => s.clone(),
                    _ => String::new(),
                })
                .unwrap_or_default();
            if year.is_empty() || iy.is_empty() || iy == year {
                return iid.to_string();
            }
        }
    }
    String::new()
}

fn fetch_omdb_ratings(imdb_id: &str, omdb_key: &str) -> (String, String, String) {
    if imdb_id.is_empty() || omdb_key.is_empty() {
        return (String::new(), String::new(), String::new());
    }
    let url = format!(
        "https://www.omdbapi.com/?i={}&apikey={}",
        url_encode(imdb_id),
        url_encode(omdb_key)
    );
    let Ok(val) = fetch_json(&url, "https://www.omdbapi.com/", 5) else {
        return (String::new(), String::new(), String::new());
    };
    if val.get("Response").and_then(Value::as_str) != Some("True") {
        return (String::new(), String::new(), String::new());
    }
    let mut imdb_score = String::new();
    if let Some(ir) = val.get("imdbRating").and_then(Value::as_str)
        && ir != "N/A"
    {
        imdb_score = ir.to_string();
    }
    let mut rt_score = String::new();
    let mut mc_score = String::new();
    if let Some(ratings) = val.get("Ratings").and_then(Value::as_array) {
        for r in ratings {
            let src = r.get("Source").and_then(Value::as_str).unwrap_or("");
            let value = r.get("Value").and_then(Value::as_str).unwrap_or("");
            if src == "Rotten Tomatoes" && !value.is_empty() {
                rt_score = value.to_string();
            } else if src == "Metacritic" && !value.is_empty() {
                mc_score = value.to_string();
            }
        }
    }
    (imdb_score, rt_score, mc_score)
}

fn fetch_tmdb_rating(
    imdb_id: &str,
    title: &str,
    year: &str,
    tmdb_key: &str,
    is_tv: bool,
) -> (String, String) {
    if tmdb_key.is_empty() {
        return (String::new(), String::new());
    }
    if !imdb_id.is_empty() {
        let url = format!(
            "https://api.themoviedb.org/3/find/{}?api_key={}&external_source=imdb_id",
            url_encode(imdb_id),
            url_encode(tmdb_key)
        );
        if let Ok(val) = fetch_json(&url, "https://www.themoviedb.org/", 5) {
            let tv_arr = val.get("tv_results").and_then(Value::as_array);
            let mv_arr = val.get("movie_results").and_then(Value::as_array);
            let picked = if is_tv {
                tv_arr.filter(|a| !a.is_empty()).or(mv_arr)
            } else {
                mv_arr.filter(|a| !a.is_empty()).or(tv_arr)
            };
            if let Some(arr) = picked
                && let Some(item) = arr.first()
                && let Some(tid) = item.get("id").and_then(Value::as_i64)
            {
                let avg = item.get("vote_average").and_then(Value::as_f64).unwrap_or(0.0);
                let kind = if tv_arr.is_some_and(|t| t.contains(item)) {
                    "tv"
                } else {
                    "movie"
                };
                let score = if avg > 0.0 { format!("{avg:.1}") } else { String::new() };
                return (score, format!("https://www.themoviedb.org/{kind}/{tid}"));
            }
        }
    }
    if !title.is_empty() {
        let kind = if is_tv { "tv" } else { "movie" };
        let mut url = format!(
            "https://api.themoviedb.org/3/search/{kind}?api_key={}&query={}",
            url_encode(tmdb_key),
            url_encode(title)
        );
        if !year.is_empty() {
            url.push_str("&year=");
            url.push_str(&url_encode(year));
        }
        if let Ok(val) = fetch_json(&url, "https://www.themoviedb.org/", 5)
            && let Some(item) = val.get("results").and_then(Value::as_array).and_then(|a| a.first())
            && let Some(tid) = item.get("id").and_then(Value::as_i64)
        {
            let avg = item.get("vote_average").and_then(Value::as_f64).unwrap_or(0.0);
            let score = if avg > 0.0 { format!("{avg:.1}") } else { String::new() };
            return (score, format!("https://www.themoviedb.org/{kind}/{tid}"));
        }
    }
    (String::new(), String::new())
}

fn join_names(val: Option<&Value>, limit: usize) -> String {
    let Some(arr) = val.and_then(Value::as_array) else {
        return "暂无".to_string();
    };
    let names: Vec<String> = arr
        .iter()
        .take(limit)
        .filter_map(|item| item.get("name").and_then(Value::as_str))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if names.is_empty() { "暂无".to_string() } else { names.join(" / ") }
}

fn join_strings(val: Option<&Value>) -> String {
    let Some(arr) = val.and_then(Value::as_array) else {
        return "暂无".to_string();
    };
    let items: Vec<String> = arr
        .iter()
        .filter_map(Value::as_str)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if items.is_empty() { "暂无".to_string() } else { items.join(" / ") }
}

fn clean_html_cell(raw: &str) -> String {
    let stripped = Regex::new(r"<[^>]+>")
        .map(|re| re.replace_all(raw, ""))
        .unwrap_or_else(|_| raw.into());
    stripped
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn parse_desc_table(html: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(re) = Regex::new(r"(?s)<tr>\s*<td[^>]*>(.*?)</td>\s*<td[^>]*>(.*?)</td>\s*</tr>") else {
        return map;
    };
    for caps in re.captures_iter(html) {
        let key = clean_html_cell(&caps[1]);
        let val = clean_html_cell(&caps[2]);
        if !key.is_empty() && !val.is_empty() {
            map.insert(key, val);
        }
    }
    map
}

pub fn normalize_slash_list(raw: &str, max_items: Option<usize>) -> String {
    let mut items: Vec<&str> = raw
        .split('/')
        .map(str::trim)
        .filter(|s| !s.is_empty() && !matches!(*s, "更多..." | "更多"))
        .collect();
    if let Some(limit) = max_items {
        items.truncate(limit);
    }
    items.join(" / ")
}

fn pick_desc_field(
    desc_map: &HashMap<String, String>,
    keys: &[&str],
    max_items: Option<usize>,
    fallback: String,
) -> String {
    for &key in keys {
        if let Some(raw) = desc_map.get(key) {
            let norm = normalize_slash_list(raw, max_items);
            if !norm.is_empty() {
                return norm;
            }
        }
    }
    fallback
}

pub fn chinese_numeral_to_u32(s: &str) -> Option<u32> {
    let chars: Vec<char> = s.trim().chars().collect();
    if chars.is_empty() {
        return None;
    }
    let digit = |c: char| -> Option<u32> {
        match c {
            '一' => Some(1),
            '二' | '两' => Some(2),
            '三' => Some(3),
            '四' => Some(4),
            '五' => Some(5),
            '六' => Some(6),
            '七' => Some(7),
            '八' => Some(8),
            '九' => Some(9),
            _ => None,
        }
    };
    if chars.len() == 1 {
        return if chars[0] == '十' { Some(10) } else { digit(chars[0]) };
    }
    if let Some(ten_pos) = chars.iter().position(|&c| c == '十') {
        let tens = if ten_pos == 0 {
            1
        } else if ten_pos == 1 {
            digit(chars[0])?
        } else {
            return None;
        };
        let ones = if ten_pos + 1 == chars.len() {
            0
        } else if ten_pos + 2 == chars.len() {
            digit(chars[ten_pos + 1])?
        } else {
            return None;
        };
        return Some(tens * 10 + ones);
    }
    None
}

pub fn infer_season_number(
    desc_season: Option<&str>,
    title: &str,
    orig_title: &str,
    aka: &str,
) -> String {
    if let Some(s) = desc_season
        && !s.trim().is_empty()
    {
        return s.trim().to_string();
    }
    let re_digit = Regex::new(r"第\s*(\d+)\s*季").ok();
    let re_en = Regex::new(r"(?i)\bSeason\s+(\d+)\b").ok();
    let re_short = Regex::new(r"(?i)\bS0*(\d+)\b").ok();
    let re_zh = Regex::new(r"第([一二两三四五六七八九十]+)\s*季").ok();

    for source in [title, orig_title, aka] {
        if source.trim().is_empty() {
            continue;
        }
        if let Some(num) = re_digit
            .as_ref()
            .and_then(|re| re.captures(source))
            .and_then(|c| c.get(1))
        {
            return num.as_str().to_string();
        }
        if let Some(num) = re_en
            .as_ref()
            .and_then(|re| re.captures(source))
            .and_then(|c| c.get(1))
        {
            return num.as_str().to_string();
        }
        if let Some(num) = re_zh
            .as_ref()
            .and_then(|re| re.captures(source))
            .and_then(|c| c.get(1))
            .and_then(|m| chinese_numeral_to_u32(m.as_str()))
        {
            return num.to_string();
        }
        if let Some(num) = re_short
            .as_ref()
            .and_then(|re| re.captures(source))
            .and_then(|c| c.get(1))
        {
            return num.as_str().to_string();
        }
    }
    String::new()
}

pub fn fetch_douban_detail(
    douban_id: &str,
    omdb_key: &str,
    tmdb_key: &str,
) -> Result<MovieDetail, String> {
    let referer = format!("https://m.douban.com/movie/subject/{douban_id}/");
    let mut detail_json: Option<Value> = None;
    let mut last_err = String::new();
    for kind in ["movie", "tv"] {
        let url = format!("https://m.douban.com/rexxar/api/v2/{kind}/{douban_id}?ck=&for_mobile=1");
        match fetch_json(&url, &referer, 12) {
            Ok(v) => {
                detail_json = Some(v);
                break;
            }
            Err(e) => last_err = e,
        }
    }
    let detail = detail_json.ok_or_else(|| {
        if last_err.is_empty() {
            "未获取到豆瓣数据".to_string()
        } else {
            last_err
        }
    })?;

    let is_tv = detail.get("type").and_then(Value::as_str) == Some("tv");
    let kind = if is_tv { "tv" } else { "movie" };

    let mut comments = Vec::new();
    let cmt_url = format!(
        "https://m.douban.com/rexxar/api/v2/{kind}/{douban_id}/interests?count=2&order_by=hot&start=0&ck=&for_mobile=1"
    );
    if let Ok(cmt_json) = fetch_json(&cmt_url, &referer, 8)
        && let Some(arr) = cmt_json.get("interests").and_then(Value::as_array)
    {
        for item in arr {
            if let Some(txt) = item.get("comment").and_then(Value::as_str) {
                let t = txt.trim();
                if !t.is_empty() {
                    comments.push(t.to_string());
                }
            }
        }
    }
    if comments.is_empty() {
        comments.push("暂无".to_string());
    }

    let desc_url = format!("https://m.douban.com/rexxar/api/v2/{kind}/{douban_id}/desc?ck=&for_mobile=1");
    let desc_map = fetch_json(&desc_url, &referer, 8)
        .ok()
        .and_then(|v| v.get("html").and_then(Value::as_str).map(parse_desc_table))
        .unwrap_or_default();

    let vod_score = detail
        .get("rating")
        .and_then(|r| r.get("value"))
        .and_then(|v| match v {
            Value::Number(n) => {
                let f = n.as_f64().unwrap_or(0.0);
                if f > 0.0 { Some(format!("{f}")) } else { None }
            }
            Value::String(s) if !s.trim().is_empty() && s.trim() != "0" => Some(s.trim().to_string()),
            _ => None,
        })
        .unwrap_or_else(|| "暂无".to_string());

    let pic_obj = detail.get("pic");
    let vod_pic = pic_obj
        .and_then(|p| p.get("large").or_else(|| p.get("normal")))
        .and_then(Value::as_str)
        .or_else(|| detail.get("cover_url").and_then(Value::as_str))
        .unwrap_or("")
        .to_string();

    let episodes_count = detail.get("episodes_count").and_then(Value::as_i64).unwrap_or(0);
    let vod_episodes = desc_map
        .get("集数")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s != "0")
        .unwrap_or_else(|| {
            if episodes_count > 0 {
                episodes_count.to_string()
            } else {
                String::new()
            }
        });

    let title_str = detail
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("暂无")
        .trim()
        .to_string();
    let orig_title = detail
        .get("original_title")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let year_str = detail
        .get("year")
        .and_then(|v| match v {
            Value::String(s) => Some(s.trim().to_string()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "暂无".to_string());

    let mut imdb_id = desc_map
        .get("IMDb")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s != "暂无")
        .unwrap_or_else(|| {
            detail
                .get("imdb")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string()
        });
    let year_opt = if year_str == "暂无" { "" } else { year_str.as_str() };
    let query_title = if orig_title.is_empty() { title_str.as_str() } else { orig_title.as_str() };

    if imdb_id.is_empty() {
        imdb_id = fetch_imdb_id_suggest(query_title, year_opt);
    }

    let (maoyan_score, maoyan_url) = fetch_maoyan_info(&title_str, year_opt);
    let (imdb_score, rt_score, mc_score) = fetch_omdb_ratings(&imdb_id, omdb_key);
    let (tmdb_score, tmdb_url) = fetch_tmdb_rating(&imdb_id, query_title, year_opt, tmdb_key, is_tv);

    let vod_sub = pick_desc_field(&desc_map, &["又名"], None, join_strings(detail.get("aka")));
    let vod_director = pick_desc_field(&desc_map, &["导演"], Some(10), join_names(detail.get("directors"), 10));
    let vod_writer = pick_desc_field(&desc_map, &["编剧"], Some(10), join_names(detail.get("writers"), 10));
    let vod_actor = pick_desc_field(&desc_map, &["主演"], Some(12), join_names(detail.get("actors"), 12));
    let vod_class = pick_desc_field(&desc_map, &["类型"], None, join_strings(detail.get("genres")));
    let vod_area = pick_desc_field(&desc_map, &["地区"], None, join_strings(detail.get("countries")));
    let vod_pubdate = pick_desc_field(&desc_map, &["首播", "上映"], None, join_strings(detail.get("pubdate")));
    let vod_lang = pick_desc_field(&desc_map, &["语言"], None, join_strings(detail.get("languages")));
    let vod_duration = pick_desc_field(
        &desc_map,
        &["每集", "单集片长", "片长"],
        None,
        join_strings(detail.get("durations")),
    );
    let is_tv_resolved = is_tv
        || detail.get("is_tv").and_then(Value::as_bool).unwrap_or(false)
        || desc_map.contains_key("首播")
        || !vod_episodes.is_empty();
    let vod_season = if is_tv_resolved {
        infer_season_number(
            desc_map.get("季数").map(String::as_str),
            &title_str,
            &orig_title,
            &vod_sub,
        )
    } else {
        String::new()
    };

    Ok(MovieDetail {
        vod_name: title_str,
        vod_original_title: orig_title,
        vod_year: year_str,
        vod_score,
        vod_pic,
        vod_content: detail
            .get("intro")
            .and_then(Value::as_str)
            .unwrap_or("暂无")
            .trim()
            .to_string(),
        vod_sub,
        vod_director,
        vod_writer,
        vod_actor,
        vod_class,
        vod_area,
        vod_pubdate,
        vod_lang,
        vod_duration,
        vod_episodes,
        is_tv: is_tv_resolved,
        vod_season,
        vod_doubanid: douban_id.to_string(),
        vod_doubanid_url: format!("https://movie.douban.com/subject/{douban_id}/"),
        vod_imdbid: if imdb_id.is_empty() { "暂无".to_string() } else { imdb_id.clone() },
        vod_imdbid_url: if imdb_id.is_empty() {
            "#".to_string()
        } else {
            format!("https://www.imdb.com/title/{imdb_id}/")
        },
        vod_yinping: comments,
        maoyan_score,
        maoyan_url,
        imdb_score,
        rt_score,
        mc_score,
        tmdb_score,
        tmdb_url,
    })
}

pub fn fetch_image_rgba(url: &str) -> Result<(u32, u32, Vec<u8>, Vec<u8>), String> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("无效的图片地址".to_string());
    }
    let agent = agent_with_timeout(12);
    let resp = agent
        .get(url)
        .set("User-Agent", UA)
        .set("Referer", "https://movie.douban.com/")
        .call()
        .map_err(|e| format!("下载图片失败: {e}"))?;
    let mut raw = Vec::new();
    resp.into_reader()
        .take(15 * 1024 * 1024)
        .read_to_end(&mut raw)
        .map_err(|e| format!("读取图片流失败: {e}"))?;
    let dyn_img = image::load_from_memory(&raw).map_err(|e| format!("解码图片失败: {e}"))?;
    let rgba = dyn_img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Ok((w, h, rgba.into_raw(), raw))
}

pub fn load_local_image_rgba(path: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("读取本地图片失败: {e}"))?;
    let mut dyn_img = image::load_from_memory(&bytes).map_err(|e| format!("解码壁纸失败: {e}"))?;
    if dyn_img.width() > 1920 || dyn_img.height() > 1200 {
        dyn_img = dyn_img.resize(1920, 1200, image::imageops::FilterType::Triangle);
    }
    let rgba = dyn_img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Ok((w, h, rgba.into_raw()))
}

pub fn detect_pan_type(line: &str, url: &str) -> String {
    let s = format!("{} {}", line, url).to_lowercase();
    if s.contains("quark") || line.contains("夸克") {
        "夸克网盘".to_string()
    } else if s.contains("baidu") || line.contains("百度") {
        "百度网盘".to_string()
    } else if s.contains("guangya") || line.contains("光鸭") {
        "光鸭云盘".to_string()
    } else if s.contains("115.com") || s.contains("115cdn") || line.contains("115") {
        "115网盘".to_string()
    } else if s.contains("alipan") || s.contains("aliyundrive") || line.contains("阿里") {
        "阿里云盘".to_string()
    } else if s.contains("xunlei") || line.contains("迅雷") {
        "迅雷云盘".to_string()
    } else {
        "夸克网盘".to_string()
    }
}

pub fn parse_pan_smart_text(raw: &str) -> Vec<PanItem> {
    let re_url = Regex::new(r#"https?://[^\s<>"']+"#).ok();
    let re_code = Regex::new(r"(?i)^提取码[:：\s]").ok();
    let mut parsed = Vec::new();
    let mut pending_text = String::new();

    for line in raw.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(m) = re_url.as_ref().and_then(|re| re.find(line)) {
            let url = m.as_str().to_string();
            let provider = detect_pan_type(line, &url);
            parsed.push(PanItem {
                provider: provider.clone(),
                custom_name: String::new(),
                url: url.clone(),
                text: if pending_text.is_empty() { url } else { pending_text.clone() },
                title: provider,
            });
        } else if !re_code.as_ref().is_some_and(|re| re.is_match(line)) {
            pending_text = line.to_string();
        }
    }
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_douban_id_handles_url_and_digits() {
        assert_eq!(
            extract_douban_id("https://movie.douban.com/subject/1292052/?from=showing"),
            Some("1292052".to_string())
        );
        assert_eq!(extract_douban_id(" 35448643 "), Some("35448643".to_string()));
        assert_eq!(extract_douban_id("肖申克的救赎"), None);
    }

    #[test]
    fn smart_pan_parser_extracts_title_and_provider() {
        let raw = "两京十五日 (2026) 4K 杜比视界 简中内嵌 全 26 集【477.1G】\n夸克：https://pan.quark.cn/s/de9e098ec8be\n提取码：8888\n百度：https://pan.baidu.com/s/1abcxyz";
        let items = parse_pan_smart_text(raw);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].provider, "夸克网盘");
        assert_eq!(items[0].url, "https://pan.quark.cn/s/de9e098ec8be");
        assert!(items[0].text.contains("两京十五日"));
        assert_eq!(items[1].provider, "百度网盘");
    }

    #[test]
    fn parses_douban_desc_html_table() {
        let html = r#"
        <table><tbody>
            <tr><td>导演</td><td>沈亦默</td></tr>
            <tr><td>编剧</td><td>袁杰 / 自在天 / 潘森 / 门吉 / 榕树 / 天蚕土豆</td></tr>
            <tr><td>主演</td><td>不一 / 黑石稔 / 陈奕雯</td></tr>
            <tr><td>类型</td><td>动作 / 动画 / 奇幻 / 冒险 / 古装</td></tr>
            <tr><td>地区</td><td>中国大陆</td></tr>
            <tr><td>语言</td><td>汉语普通话</td></tr>
            <tr><td>首播</td><td>2025-08-03(中国大陆)</td></tr>
            <tr><td>集数</td><td>62</td></tr>
            <tr><td>每集</td><td>24分钟</td></tr>
            <tr><td>又名</td><td>斗破苍穹 年番 第158-219集 / 斗破苍穹 第八季</td></tr>
            <tr><td>IMDb</td><td>tt1234567</td></tr>
        </tbody></table>
        "#;
        let map = parse_desc_table(html);
        assert_eq!(map.get("导演").map(String::as_str), Some("沈亦默"));
        assert_eq!(
            map.get("编剧").map(String::as_str),
            Some("袁杰 / 自在天 / 潘森 / 门吉 / 榕树 / 天蚕土豆")
        );
        assert_eq!(
            map.get("类型").map(String::as_str),
            Some("动作 / 动画 / 奇幻 / 冒险 / 古装")
        );
        assert_eq!(map.get("首播").map(String::as_str), Some("2025-08-03(中国大陆)"));
        assert_eq!(map.get("集数").map(String::as_str), Some("62"));
        assert_eq!(map.get("每集").map(String::as_str), Some("24分钟"));
        assert_eq!(map.get("IMDb").map(String::as_str), Some("tt1234567"));
    }

    #[test]
    fn infers_tv_season_number_from_titles_or_aka() {
        assert_eq!(
            infer_season_number(None, "斗破苍穹 年番4", "", "斗破苍穹 第八季"),
            "8"
        );
        assert_eq!(infer_season_number(None, "庆余年 第二季", "", ""), "2");
        assert_eq!(
            infer_season_number(None, "权力的游戏 第八季", "Game of Thrones Season 8", ""),
            "8"
        );
        assert_eq!(infer_season_number(Some("12"), "名侦探", "", ""), "12");
        assert_eq!(infer_season_number(None, "肖申克的救赎", "The Shawshank Redemption", ""), "");
    }
}
