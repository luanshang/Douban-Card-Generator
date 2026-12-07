use crate::api::url_encode;
use crate::model::{ImgProxy, MovieDetail, PanItem, TemplateStyle};
use regex::Regex;

pub struct TemplateOptions<'a> {
    pub style: TemplateStyle,
    pub img_proxy: ImgProxy,
    pub custom_pic: &'a str,
    pub size_text: &'a str,
    pub pan_items: &'a [PanItem],
    pub douban_override: &'a str,
    pub imdb_override: &'a str,
    pub tmdb_override: &'a str,
    pub maoyan_override: &'a str,
    pub mtime_override: &'a str,
    pub rt_override: &'a str,
}

pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn extract_custom_pic_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Ok(re) = Regex::new(r#"(?i)\bsrc=["']([^"']+)["']"#)
        && let Some(caps) = re.captures(trimmed)
        && let Some(m) = caps.get(1)
    {
        return m.as_str().to_string();
    }
    trimmed.to_string()
}

fn resolved_pic_url(data: &MovieDetail, custom_pic: &str, proxy: ImgProxy) -> String {
    let custom = extract_custom_pic_url(custom_pic);
    if !custom.is_empty() {
        return custom;
    }
    if data.vod_pic.is_empty() {
        return String::new();
    }
    let prefix = proxy.prefix();
    if prefix.is_empty() {
        data.vod_pic.clone()
    } else {
        format!("{prefix}{}", data.vod_pic)
    }
}

fn effective_pan_items(items: &[PanItem]) -> Vec<(String, String, String, String)> {
    let mut out = Vec::new();
    for item in items {
        let name = item.effective_name().to_string();
        let url = item.url.trim().to_string();
        let text = item.text.trim().to_string();
        let title = item.title.trim().to_string();
        let eff_title = if title.is_empty() { name.clone() } else { title };
        if !url.is_empty() {
            let eff_text = if text.is_empty() { url.clone() } else { text };
            out.push((name, url, eff_text, eff_title));
        }
    }
    if out.is_empty() {
        let first_name = items
            .first()
            .map(|p| p.effective_name().to_string())
            .unwrap_or_else(|| "夸克网盘".to_string());
        out.push((
            first_name.clone(),
            "请填入网盘链接".to_string(),
            "请填入网盘链接".to_string(),
            first_name,
        ));
    }
    out
}

fn site_item(label: &str, bg: &str, fg: &str, score: &str, href: &str) -> String {
    let score_html = if score.is_empty() {
        String::new()
    } else {
        format!(
            " <strong style=\"color:#f59e0b;\">{}</strong>",
            escape_html(score)
        )
    };
    let (tag, link_attrs) = if !href.is_empty() && href != "#" {
        ("a", format!("href=\"{}\" target=\"_blank\"", escape_html(href)))
    } else {
        ("span", String::new())
    };
    format!(
        "<{tag} {link_attrs} style=\"text-decoration:none;font-size:13px;margin:0 8px;\">\
<span style=\"padding:2px 7px;background:{bg};color:{fg};font-size:11px;font-weight:bold;line-height:1.4;\">{label}</span>\
{score_html}</{tag}>"
    )
}

fn build_genre_subtitle(genres: &str) -> String {
    genres
        .split('/')
        .map(str::trim)
        .filter(|g| !g.is_empty() && *g != "暂无")
        .map(escape_html)
        .collect::<Vec<_>>()
        .join(" · ")
}

fn narrow_meta_tr(label: &str, val_html: &str) -> String {
    format!(
        "<tr>\
<td style=\"width: 82px; padding: 4px 10px 4px 0; vertical-align: top; color: #7c8696; font-size: 13px; font-weight: bold; line-height: 1.65; border: 0;\">{label}</td>\
<td style=\"padding: 4px 0; vertical-align: top; font-size: 13.5px; line-height: 1.65; border: 0;\">{val_html}</td>\
</tr>"
    )
}

fn pick_score<'a>(override_val: &'a str, fallback_val: &'a str, empty_placeholder: &'a str) -> &'a str {
    let o = override_val.trim();
    if !o.is_empty() {
        return o;
    }
    let f = fallback_val.trim();
    if !f.is_empty() {
        return f;
    }
    empty_placeholder
}

fn build_platform_ratings_html(
    data: &MovieDetail,
    opts: &TemplateOptions<'_>,
    effective_douban: &str,
    include_baike: bool,
) -> String {
    let query_name = if data.vod_original_title.trim().is_empty() {
        &data.vod_name
    } else {
        &data.vod_original_title
    };

    let imdb_val = pick_score(opts.imdb_override, &data.imdb_score, "暂无");
    let tmdb_val = pick_score(opts.tmdb_override, &data.tmdb_score, "暂无");
    let maoyan_val = pick_score(opts.maoyan_override, &data.maoyan_score, "暂无");
    let mtime_val = pick_score(opts.mtime_override, "", "暂无");
    let rt_val = pick_score(opts.rt_override, &data.rt_score, "");

    let imdb_href = if !data.vod_imdbid_url.trim().is_empty() && data.vod_imdbid_url.trim() != "#" {
        data.vod_imdbid_url.clone()
    } else {
        format!("https://www.imdb.com/find/?q={}", url_encode(query_name))
    };
    let tmdb_href = if !data.tmdb_url.trim().is_empty() {
        data.tmdb_url.clone()
    } else {
        format!("https://www.themoviedb.org/search?query={}", url_encode(query_name))
    };
    let mtime_href = format!("https://www.mtime.com/search/?q={}", url_encode(&data.vod_name));
    let maoyan_href = if !data.maoyan_url.trim().is_empty() {
        data.maoyan_url.clone()
    } else {
        format!("https://www.maoyan.com/query?kw={}", url_encode(&data.vod_name))
    };
    let baike_href = format!("https://baike.baidu.com/item/{}", url_encode(&data.vod_name));

    let mut rating_items = vec![
        site_item("豆瓣", "#47d05e", "#fff", effective_douban, &data.vod_doubanid_url),
        site_item("IMDb", "#f5c518", "#111", imdb_val, &imdb_href),
        site_item("TMDB", "#01b4e4", "#fff", tmdb_val, &tmdb_href),
        site_item("猫眼", "#ef4238", "#fff", maoyan_val, &maoyan_href),
        site_item("时光网", "#0081cc", "#fff", mtime_val, &mtime_href),
    ];
    if !rt_val.is_empty() {
        rating_items.push(site_item("烂番茄", "#fa320a", "#fff", rt_val, "#"));
    }
    if include_baike {
        rating_items.push(site_item("百度百科", "#3388ff", "#fff", "", &baike_href));
    }
    rating_items.join(" ")
}

fn meta_row(label: &str, val_html: &str) -> String {
    format!(
        "<div style=\"display:flex;align-items:flex-start;margin:0 0 4px;font-size:13.5px;line-height:1.65;\">\
<span style=\"flex:none;width:72px;color:#64748b;\">{label}</span>\
<span style=\"flex:1;min-width:0;color:#334155;word-break:break-word;\">{val_html}</span>\
</div>"
    )
}

pub fn build_template(data: &MovieDetail, opts: &TemplateOptions<'_>) -> (String, String) {
    let pic_url = resolved_pic_url(data, opts.custom_pic, opts.img_proxy);
    let effective_douban = if !opts.douban_override.trim().is_empty() {
        opts.douban_override.trim()
    } else if !data.vod_score.trim().is_empty() {
        data.vod_score.trim()
    } else {
        "暂无"
    };
    let score_num = effective_douban.parse::<f32>().ok();
    let badge_class = if score_num.is_some_and(|n| n >= 6.0) {
        "badge-vlo2"
    } else {
        "badge-vlo1"
    };

    let is_tv = data.is_tv || (!data.vod_episodes.is_empty() && data.vod_episodes != "未知");
    let pub_label = if is_tv { "首播" } else { "上映" };
    let dur_label = if is_tv { "单集片长" } else { "片长" };

    let mut season_ep_dur_strong = Vec::new();
    let mut season_ep_dur_mdb = Vec::new();
    let mut season_ep_dur_plain = Vec::new();
    if !data.vod_season.trim().is_empty() {
        let s = escape_html(data.vod_season.trim());
        season_ep_dur_strong.push(format!("<strong>季数：</strong>{s}"));
        season_ep_dur_mdb.push(format!("<span style=\"color:#64748b;\">季数：</span>{s}"));
        season_ep_dur_plain.push(format!("第 {s} 季"));
    }
    if !data.vod_episodes.trim().is_empty() && data.vod_episodes != "未知" {
        let ep = escape_html(data.vod_episodes.trim());
        season_ep_dur_strong.push(format!("<strong>集数：</strong>{ep}"));
        season_ep_dur_mdb.push(format!("<span style=\"color:#64748b;\">集数：</span>{ep}"));
        season_ep_dur_plain.push(format!("共 {ep} 集"));
    }
    let dur_escaped = escape_html(&data.vod_duration);
    season_ep_dur_strong.push(format!("<strong>{dur_label}：</strong>{dur_escaped}"));
    season_ep_dur_mdb.push(format!("<span style=\"color:#64748b;\">{dur_label}：</span>{dur_escaped}"));
    if is_tv {
        season_ep_dur_plain.push(format!("单集 {dur_escaped}"));
    } else {
        season_ep_dur_plain.push(dur_escaped);
    }
    let duration_html = season_ep_dur_strong.join(" | ");
    let duration_mdb_html = season_ep_dur_mdb.join(" &nbsp;|&nbsp; ");
    let duration_plain = season_ep_dur_plain.join(" / ");

    let ratings_html = build_platform_ratings_html(data, opts, effective_douban, false);
    let ratings_with_baike_html = build_platform_ratings_html(data, opts, effective_douban, true);

    let yinping = if data.vod_yinping.is_empty() {
        "暂无".to_string()
    } else {
        data.vod_yinping
            .iter()
            .map(|c| escape_html(c))
            .collect::<Vec<_>>()
            .join("<br>")
    };

    let pan_items = effective_pan_items(opts.pan_items);

    let html_str = match opts.style {
        TemplateStyle::Mdb => {
            let sub_heading = if !data.vod_original_title.is_empty() && data.vod_original_title != data.vod_name {
                format!("{}（{}）", escape_html(&data.vod_original_title), escape_html(&data.vod_year))
            } else {
                escape_html(&data.vod_year)
            };

            let pan_blocks = pan_items
                .iter()
                .map(|(name, url, text, title)| {
                    let link_html = if url.starts_with("http") {
                        format!(
                            "<a title=\"{}\" href=\"{}\" target=\"_blank\" style=\"color:#2563eb;text-decoration:underline;\">{}</a>",
                            escape_html(title),
                            escape_html(url),
                            escape_html(text)
                        )
                    } else {
                        escape_html(url)
                    };
                    format!(
                        "<div style=\"margin-bottom:8px;\"><span style=\"display:inline-block;font-size:13px;font-weight:700;color:#0f172a;background:rgba(255,255,255,0.78);padding:3px 10px;border-left:3px solid #f59e0b;border-radius:6px;box-shadow:0 2px 6px rgba(15,23,42,0.05);margin-right:8px;\">{}</span>[ttreply]{link_html}[/ttreply]</div>",
                        escape_html(name)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n    ");

            format!(
                "<div style=\"box-sizing:border-box;padding:22px;border-radius:14px;background-color:#ffffff;border:1px solid #e2e8f0;font-family:'Microsoft YaHei',sans-serif;color:#1e293b;\">
  <table style=\"width:100%;border-collapse:collapse;border:0;margin:0;\">
    <tr>
      <td style=\"width:196px;vertical-align:top;padding:0;border:0;\">
        <img src=\"{pic}\" alt=\"{name}\" width=\"196\" height=\"294\" style=\"display:block;width:196px !important;max-width:196px !important;min-width:196px !important;height:294px !important;max-height:294px !important;object-fit:cover;border-radius:10px;border:2px solid #e2e8f0;margin:0 !important;\">
      </td>
      <td style=\"vertical-align:top;padding:0 0 0 22px;border:0;\">
        <div style=\"margin:0 0 6px;font-size:24px;font-weight:700;color:#0f172a;line-height:1.25;\">{name}</div>
        <div style=\"margin:0 0 12px;font-size:15px;color:#64748b;font-weight:500;\">{sub_heading}</div>
        <div style=\"font-size:13.5px;color:#334155;line-height:1.85;\">
          <div><span style=\"color:#64748b;\">导演：</span>{director}</div>
          <div><span style=\"color:#64748b;\">编剧：</span>{writer}</div>
          <div><span style=\"color:#64748b;\">主演：</span>{actor}</div>
          <div><span style=\"color:#64748b;\">类型：</span>{genre}</div>
          <div><span style=\"color:#64748b;\">制片国家/地区：</span>{area} &nbsp;|&nbsp; <span style=\"color:#64748b;\">语言：</span>{lang}</div>
          <div><span style=\"color:#64748b;\">{pub_label}：</span>{pubdate} &nbsp;|&nbsp; {duration_mdb_html}</div>
          <div><span style=\"color:#64748b;\">又名：</span>{aka}</div>
        </div>
        <div style=\"margin-top:14px;line-height:2.3;\">
          {ratings}
        </div>
        <div style=\"margin-top:14px;padding:12px 15px;border-radius:10px;background-color:#f8fafc;border:1px solid #e2e8f0;color:#334155;font-size:13.5px;line-height:1.75;\">
          <span style=\"font-size:18px;color:#f59e0b;font-weight:700;margin-right:6px;line-height:1;\">“</span>{yinping}
        </div>
      </td>
    </tr>
  </table>
  <div style=\"margin-top:18px;padding-top:14px;border-top:1px solid #e2e8f0;\">
    <div style=\"font-size:15px;font-weight:700;color:#0f172a;margin:0 0 8px;padding-left:10px;border-left:4px solid #3b82f6;\">剧情简介</div>
    <p style=\"margin:0;font-size:13.5px;line-height:1.85;color:#334155;white-space:pre-wrap;text-indent:2em;\">{content}</p>
  </div>
  <div style=\"margin-top:16px;padding-top:14px;border-top:1px solid #e2e8f0;\">
    <div style=\"font-size:15px;font-weight:700;color:#0f172a;margin:0 0 10px;padding-left:10px;border-left:4px solid #3b82f6;\">下载链接</div>
    <div style=\"font-size:13.5px;line-height:1.8;color:#334155;\">
    {pan_blocks}
    </div>
  </div>
</div>",
                pic = escape_html(&pic_url),
                name = escape_html(&data.vod_name),
                director = escape_html(&data.vod_director),
                writer = escape_html(&data.vod_writer),
                actor = escape_html(&data.vod_actor),
                genre = escape_html(&data.vod_class),
                area = escape_html(&data.vod_area),
                lang = escape_html(&data.vod_lang),
                pubdate = escape_html(&data.vod_pubdate),
                aka = escape_html(&data.vod_sub),
                ratings = ratings_with_baike_html,
                content = escape_html(&data.vod_content),
            )
        }
        TemplateStyle::Fusion => {
            let pan_blocks_light = pan_items
                .iter()
                .map(|(name, url, text, title)| {
                    let link_html = if url.starts_with("http") {
                        format!(
                            "<a title=\"{}\" href=\"{}\" target=\"_blank\" style=\"color: #0084ff;\">{}</a>",
                            escape_html(title),
                            escape_html(url),
                            escape_html(text)
                        )
                    } else {
                        escape_html(url)
                    };
                    format!("<h5>{}</h5>[ttreply]{link_html}[/ttreply]", escape_html(name))
                })
                .collect::<Vec<_>>()
                .join("\n");

            format!(
                "<div style=\"box-sizing:border-box;padding:18px 20px;border:1px solid #e2e8f0;border-radius:12px;background-color:#f8fafc;font-family:'Microsoft YaHei',sans-serif;color:#334155;\">
  <table style=\"width:100%;border-collapse:collapse;border:0;margin:0;\">
    <tr>
      <td style=\"width:180px;vertical-align:top;padding:0;border:0;\">
        <img src=\"{pic}\" alt=\"{name}\" width=\"180\" height=\"256\" style=\"display:block;width:180px !important;max-width:180px !important;min-width:180px !important;height:256px !important;max-height:256px !important;object-fit:cover;border-radius:10px;background:#f1f5f9;margin:0 !important;\">
      </td>
      <td style=\"vertical-align:top;padding:0 0 0 20px;border:0;\">
        <div style=\"margin-bottom:10px;line-height:1.4;\">
          <span style=\"font-size:20px;font-weight:700;color:#0f172a;\">{name}</span>
          <span style=\"color:#64748b;font-size:15px;font-weight:400;\">({year})</span>
          <span style=\"display:inline-block;padding:2px 10px;border-radius:12px;font-size:12px;font-weight:700;background-color:#fef3c7;color:#b45309;margin-left:8px;\">★ 豆瓣 {score} 分</span>
        </div>
        {row_aka}
        {row_dir}
        {row_wri}
        {row_act}
        {row_cls}
        {row_area}
        {row_pub}
        {row_dur}
        <div style=\"margin-top:10px;line-height:2.3;\">
          {ratings_html}
        </div>
      </td>
    </tr>
  </table>
  <div style=\"margin-top:16px;padding-top:14px;border-top:1px dashed #cbd5e1;\">
    <div style=\"font-size:15px;font-weight:700;color:#0f172a;margin:0 0 8px;padding-left:10px;border-left:4px solid #3b82f6;\">剧情简介</div>
    <p style=\"margin:0;font-size:14px;line-height:1.8;color:#334155;white-space:pre-wrap;text-indent:2em;\">{content}</p>
  </div>
  <div style=\"margin-top:14px;padding:14px 16px;border-radius:10px;background-color:#eef6ff;border:1px solid #dbeafe;\">
    <div style=\"font-size:14px;font-weight:700;color:#1e293b;margin:0 0 6px;\">精选热评</div>
    <div style=\"font-size:13.5px;line-height:1.75;color:#475569;\">{yinping}</div>
  </div>
</div>
<h3>下载链接</h3>
{pan_blocks_light}",
                pic = escape_html(&pic_url),
                name = escape_html(&data.vod_name),
                year = escape_html(&data.vod_year),
                score = escape_html(effective_douban),
                row_aka = meta_row("又名", &escape_html(&data.vod_sub)),
                row_dir = meta_row("导演", &escape_html(&data.vod_director)),
                row_wri = meta_row("编剧", &escape_html(&data.vod_writer)),
                row_act = meta_row("主演", &escape_html(&data.vod_actor)),
                row_cls = meta_row("类型", &escape_html(&data.vod_class)),
                row_area = meta_row("地区", &format!("{} &nbsp;|&nbsp; <span style=\"color:#64748b;\">语言：</span>{}", escape_html(&data.vod_area), escape_html(&data.vod_lang))),
                row_pub = meta_row(pub_label, &escape_html(&data.vod_pubdate)),
                row_dur = meta_row(dur_label, &duration_plain),
                content = escape_html(&data.vod_content),
            )
        }
        TemplateStyle::Kuakeq => {
            let pan_blocks_light = pan_items
                .iter()
                .map(|(name, url, text, title)| {
                    let link_html = if url.starts_with("http") {
                        format!(
                            "<a title=\"{}\" href=\"{}\" target=\"_blank\" style=\"color: #0084ff;\">{}</a>",
                            escape_html(title),
                            escape_html(url),
                            escape_html(text)
                        )
                    } else {
                        escape_html(url)
                    };
                    format!("<h5>{}</h5>[ttreply]{link_html}[/ttreply]", escape_html(name))
                })
                .collect::<Vec<_>>()
                .join("\n");

            format!(
                "<div class=\"movie-info\">
    <div class=\"movie-img\" style=\"padding: 0; overflow: hidden; width: 203px !important;\">
        <img src=\"{pic}\" alt=\"{name}\" style=\"width: 100%; height: auto; display: block; margin: 0;\">
    </div>
    <div class=\"movie-info-content\">
        <span class=\"movie-title\">{name}<span class=\"year\">({year})</span><span class=\"{badge_class}\">{score}分</span></span>
        <p><strong>导演：</strong>{director}</p>
        <p><strong>编剧：</strong>{writer}</p>
        <p class=\"actor-list\"><strong>主演：</strong>{actor}</p>
        <p><strong>类型：</strong>{genre}</p>
        <p><strong>制片国家/地区：</strong>{area} | <strong>语言：</strong>{lang}</p>
        <p><strong>{pub_label}：</strong>{pubdate}</p>
        <p>{duration_html}</p>
        <p><strong>又名：</strong>{aka}</p>
        <div style=\"margin-top:10px;padding-top:10px;border-top:1px dashed #cbd5e1;line-height:2.3;\">{ratings_html}</div>
    </div>
</div>
<h3>影视简介</h3>
<p style=\"text-indent: 2em;\">{content}</p>
<h4>影视热评</h4>
<p><span class=\"custom-blockquote\">{yinping}</span></p>
<br>
<h3>下载链接</h3>
{pan_blocks_light}",
                pic = escape_html(&pic_url),
                name = escape_html(&data.vod_name),
                year = escape_html(&data.vod_year),
                score = escape_html(effective_douban),
                content = escape_html(&data.vod_content),
                aka = escape_html(&data.vod_sub),
                director = escape_html(&data.vod_director),
                writer = escape_html(&data.vod_writer),
                actor = escape_html(&data.vod_actor),
                genre = escape_html(&data.vod_class),
                area = escape_html(&data.vod_area),
                pubdate = escape_html(&data.vod_pubdate),
                lang = escape_html(&data.vod_lang),
            )
        }
        TemplateStyle::KuakeqNarrow => {
            let pan_blocks_light = pan_items
                .iter()
                .map(|(name, url, text, title)| {
                    let link_html = if url.starts_with("http") {
                        format!(
                            "<a title=\"{}\" href=\"{}\" target=\"_blank\" style=\"color: #0084ff;\">{}</a>",
                            escape_html(title),
                            escape_html(url),
                            escape_html(text)
                        )
                    } else {
                        escape_html(url)
                    };
                    format!(
                        "<div style=\"margin: 8px 0 6px 0; font-size: 14px; font-weight: bold;\">{}</div>[ttreply]{link_html}[/ttreply]",
                        escape_html(name)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");

            let genre_sub = build_genre_subtitle(&data.vod_class);
            let genre_block = if genre_sub.is_empty() {
                String::new()
            } else {
                format!(
                    "\n        <div style=\"text-align: center; margin: 0 0 14px 0; font-size: 13px; color: #7c8696; line-height: 1.6;\">{genre_sub}</div>"
                )
            };
            let spec_label = if is_tv { "剧集规格" } else { "片长" };
            let meta_rows = [
                narrow_meta_tr("导演", &escape_html(&data.vod_director)),
                narrow_meta_tr("编剧", &escape_html(&data.vod_writer)),
                narrow_meta_tr(
                    "主演",
                    &format!("<span class=\"actor-list\">{}</span>", escape_html(&data.vod_actor)),
                ),
                narrow_meta_tr("类型", &escape_html(&data.vod_class)),
                narrow_meta_tr(
                    "国家/地区",
                    &format!(
                        "{} &nbsp;|&nbsp; <span style=\"color:#7c8696;\">语言：</span>{}",
                        escape_html(&data.vod_area),
                        escape_html(&data.vod_lang)
                    ),
                ),
                narrow_meta_tr(pub_label, &escape_html(&data.vod_pubdate)),
                narrow_meta_tr(spec_label, &duration_html),
                narrow_meta_tr("又名", &escape_html(&data.vod_sub)),
            ]
            .join("\n                ");

            format!(
                "<div style=\"width: 100%; padding: 20px 22px 16px; border-radius: 12px; background-image: linear-gradient(135deg, rgba(59,130,246,0.09), rgba(168,85,247,0.07), rgba(245,158,11,0.06));\">
    <div style=\"text-align: center; margin: 0 0 14px 0;\">
        <img src=\"{pic}\" alt=\"{name}\" width=\"203\" style=\"width: 203px; margin: 0 auto; border-radius: 8px;\">
    </div>
    <div style=\"text-align: center; margin: 0 0 6px 0;\">
        <span style=\"font-size: 21px; font-weight: bold; line-height: 1.4;\">{name}</span><span class=\"year\">({year})</span><span class=\"{badge_class}\">{score}分</span>
    </div>{genre_block}
    <table style=\"width: 100%; border-collapse: collapse; border: 0; margin: 0;\">
        <tbody>
            {meta_rows}
        </tbody>
    </table>
    <div style=\"text-align: center; margin-top: 14px; padding-top: 12px; border-top: 1px dashed rgba(148,163,184,0.28); line-height: 2.3;\">{ratings_html}</div>
</div>
<div style=\"margin: 18px 0 10px 0; padding-left: 10px; border-left: 4px solid #3b82f6; font-size: 16px; font-weight: bold; line-height: 1.4;\">影视简介</div>
<p style=\"text-indent: 2em; line-height: 1.8;\">{content}</p>
<div style=\"margin: 16px 0 10px 0; padding-left: 10px; border-left: 4px solid #3b82f6; font-size: 16px; font-weight: bold; line-height: 1.4;\">影视热评</div>
<p><span class=\"custom-blockquote\">{yinping}</span></p>
<div style=\"margin: 16px 0 10px 0; padding-left: 10px; border-left: 4px solid #3b82f6; font-size: 16px; font-weight: bold; line-height: 1.4;\">下载链接</div>
{pan_blocks_light}",
                pic = escape_html(&pic_url),
                name = escape_html(&data.vod_name),
                year = escape_html(&data.vod_year),
                score = escape_html(effective_douban),
                content = escape_html(&data.vod_content),
            )
        }
    };

    let size_trimmed = opts.size_text.trim();
    let mut title_str = format!(
        "{} ({}) [{}] [{}] {} / {} 高分",
        data.vod_name, data.vod_year, data.vod_area, data.vod_class, data.vod_lang, effective_douban
    );
    if !size_trimmed.is_empty() {
        title_str.push_str(&format!(" [{size_trimmed}]"));
    }

    (html_str, title_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::sample_history;

    #[test]
    fn generates_all_templates_with_ratings_and_no_duplicate_synopsis() {
        let sample = &sample_history()[0].detail;
        let pan = vec![PanItem {
            provider: "夸克网盘".into(),
            custom_name: String::new(),
            url: "https://pan.quark.cn/s/abc".into(),
            text: "4K REMUX".into(),
            title: "夸克网盘".into(),
        }];
        for style in TemplateStyle::ALL {
            let (html, title) = build_template(
                sample,
                &TemplateOptions {
                    style,
                    img_proxy: ImgProxy::Wsrv,
                    custom_pic: "",
                    size_text: "62.4G",
                    pan_items: &pan,
                    douban_override: "9.8",
                    imdb_override: "9.3",
                    tmdb_override: "8.7",
                    maoyan_override: "9.5",
                    mtime_override: "9.0",
                    rt_override: "91%",
                },
            );
            assert!(html.contains("肖申克的救赎"));
            assert!(html.contains("9.8"));
            assert!(html.contains("IMDb"));
            assert!(html.contains("TMDB"));
            assert!(html.contains("猫眼"));
            assert!(html.contains("时光网"));
            assert!(html.contains("烂番茄"));
            assert!(!html.contains("豆瓣ID："));
            assert!(!html.contains("IMDbID："));
            assert!(!html.contains("content-list"));
            assert_eq!(html.matches(&sample.vod_content).count(), 1);
            assert!(html.contains("[ttreply]"));
            assert!(html.contains("https://pan.quark.cn/s/abc"));
            assert!(title.contains("9.8 高分"));
            assert!(title.contains("[62.4G]"));
        }
    }

    #[test]
    fn generates_tv_metadata_including_season_episodes_and_airdate() {
        let mut tv = sample_history()[1].detail.clone();
        tv.is_tv = true;
        tv.vod_season = "8".into();
        tv.vod_episodes = "62".into();
        tv.vod_duration = "24分钟".into();
        tv.vod_pubdate = "2025-08-03(中国大陆)".into();

        for style in [TemplateStyle::Kuakeq, TemplateStyle::KuakeqNarrow, TemplateStyle::Mdb] {
            let (html, _) = build_template(
                &tv,
                &TemplateOptions {
                    style,
                    img_proxy: ImgProxy::Wsrv,
                    custom_pic: "",
                    size_text: "",
                    pan_items: &[],
                    douban_override: "",
                    imdb_override: "",
                    tmdb_override: "",
                    maoyan_override: "",
                    mtime_override: "",
                    rt_override: "",
                },
            );
            assert!(html.contains("首播"));
            assert!(html.contains("季数"));
            assert!(html.contains("集数"));
            assert!(html.contains("单集片长"));
            assert!(html.contains("编剧"));
            assert!(html.contains("又名"));
        }
    }

    #[test]
    fn generates_narrow_kuakeq_with_centered_poster() {
        let sample = &sample_history()[0].detail;
        let (html, _) = build_template(
            sample,
            &TemplateOptions {
                style: TemplateStyle::KuakeqNarrow,
                img_proxy: ImgProxy::Wsrv,
                custom_pic: "",
                size_text: "",
                pan_items: &[],
                douban_override: "",
                imdb_override: "",
                tmdb_override: "",
                maoyan_override: "",
                mtime_override: "",
                rt_override: "",
            },
        );
        assert!(!html.contains("class=\"movie-info\""));
        assert!(html.contains("background-image: linear-gradient(135deg, rgba(59,130,246,0.09)"));
        assert!(html.contains("text-align: center; margin: 0 0 14px 0;"));
        assert!(html.contains("margin: 0 auto;"));
        assert!(html.contains("<table"));
        assert!(html.contains("text-align: center; margin-top: 14px; padding-top: 12px; border-top: 1px dashed rgba(148,163,184,0.28);"));
        assert!(!html.contains("border: 1px solid"));
        assert!(!html.contains("border:1px solid"));
        assert!(!html.contains("border-top: 1px solid"));
        assert!(!html.contains("class=\"movie-title\""));
        assert!(!html.contains("<h3>"));
        assert!(!html.contains("<h4>"));
        assert!(!html.contains("<h5>"));
        assert!(!html.contains("flex-direction: column"));
    }

    #[test]
    fn extracts_src_from_img_tag() {
        assert_eq!(
            extract_custom_pic_url(r#"<img src="upload/attach/poster.jpg" alt="x">"#),
            "upload/attach/poster.jpg"
        );
    }
}
