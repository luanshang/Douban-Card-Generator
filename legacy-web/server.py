"""Local Douban template generator server for Kuakeq forum posts."""

from __future__ import annotations

import html
import http.client
import json
import os
import re
import socketserver
import threading
import urllib.error
import urllib.parse
import urllib.request
import webbrowser
from http.server import BaseHTTPRequestHandler
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parent
DEFAULT_PORT = 8765

REQUEST_HEADERS = {
    "User-Agent": (
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) "
        "AppleWebKit/537.36 (KHTML, like Gecko) "
        "Chrome/131.0.0.0 Safari/537.36"
    ),
    "Accept": "text/html,application/xhtml+xml,application/xml;q=0.9,application/json,*/*;q=0.8",
    "Accept-Language": "zh-CN,zh;q=0.9,en;q=0.8",
    "Referer": "https://movie.douban.com/",
}


def fetch_url(
    url: str,
    timeout: int = 12,
    extra_headers: dict[str, str] | None = None,
) -> tuple[bytes, str]:
    """Fetch raw bytes and content-type from a remote URL."""
    headers = dict(REQUEST_HEADERS)
    if extra_headers:
        headers.update(extra_headers)
    req = urllib.request.Request(url, headers=headers, method="GET")
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        content_type = resp.headers.get("Content-Type", "application/octet-stream")
        return resp.read(), content_type


def fetch_maoyan_info(title: str, year: str) -> tuple[str, str]:
    """Fetch Maoyan score and film URL if available."""
    if not title:
        return "", ""
    try:
        url = (
            "https://i.maoyan.com/apollo/ajax/search?kw="
            + urllib.parse.quote(title)
            + "&cityId=1&stype=-1"
        )
        raw, _ = fetch_url(url, timeout=4)
        data = json.loads(raw.decode("utf-8"))
        movies = (data.get("movies") or {}).get("list") or []
        for m in movies:
            nm = (m.get("nm") or "").strip()
            pub = str(m.get("pubDesc") or "")
            sc = m.get("sc")
            mid = m.get("id")
            if mid and sc and float(sc) > 0:
                if (year and year in pub) or nm == title:
                    return str(sc), f"https://www.maoyan.com/films/{mid}"
        for m in movies:
            sc = m.get("sc")
            mid = m.get("id")
            if mid and sc and float(sc) > 0:
                return str(sc), f"https://www.maoyan.com/films/{mid}"
    except Exception:
        pass
    return "", ""


def fetch_imdb_id_suggest(query: str, year: str) -> str:
    """Fallback lookup for IMDb tt-ID via IMDb public suggestion endpoint."""
    if not query:
        return ""
    try:
        slug = re.sub(r"[^a-zA-Z0-9]+", "_", query).strip("_") or query
        url = f"https://v3.sg.media-imdb.com/suggestion/x/{urllib.parse.quote(slug)}.json"
        raw, _ = fetch_url(url, timeout=4)
        data = json.loads(raw.decode("utf-8"))
        for item in data.get("d") or []:
            iid = str(item.get("id") or "")
            if not iid.startswith("tt"):
                continue
            iy = str(item.get("y") or "")
            if not year or not iy or iy == year:
                return iid
    except Exception:
        pass
    return ""


def fetch_omdb_ratings(imdb_id: str, omdb_key: str) -> dict[str, str]:
    """Fetch IMDb / Rotten Tomatoes / Metacritic ratings if user provided an OMDb key."""
    out = {"imdb_score": "", "rt_score": "", "mc_score": ""}
    if not imdb_id or not omdb_key:
        return out
    try:
        url = (
            f"https://www.omdbapi.com/?i={urllib.parse.quote(imdb_id)}"
            f"&apikey={urllib.parse.quote(omdb_key)}"
        )
        raw, _ = fetch_url(url, timeout=5)
        data = json.loads(raw.decode("utf-8"))
        if data.get("Response") == "True":
            ir = str(data.get("imdbRating") or "")
            if ir and ir != "N/A":
                out["imdb_score"] = ir
            for r in data.get("Ratings") or []:
                src = r.get("Source", "")
                val = str(r.get("Value") or "")
                if src == "Rotten Tomatoes" and val:
                    out["rt_score"] = val
                elif src == "Metacritic" and val:
                    out["mc_score"] = val
    except Exception:
        pass
    return out


def fetch_tmdb_rating(imdb_id: str, title: str, year: str, tmdb_key: str, is_tv: bool) -> tuple[str, str]:
    """Fetch TMDB score and URL if user provided a TMDB v3 API key."""
    if not tmdb_key:
        return "", ""
    try:
        if imdb_id:
            url = (
                f"https://api.themoviedb.org/3/find/{urllib.parse.quote(imdb_id)}"
                f"?api_key={urllib.parse.quote(tmdb_key)}&external_source=imdb_id"
            )
            raw, _ = fetch_url(url, timeout=5)
            data = json.loads(raw.decode("utf-8"))
            results = (data.get("tv_results") if is_tv else data.get("movie_results")) or data.get("movie_results") or data.get("tv_results") or []
            if results:
                item = results[0]
                tid = item.get("id")
                avg = item.get("vote_average")
                kind = "tv" if item in (data.get("tv_results") or []) else "movie"
                if tid:
                    score = f"{float(avg):.1f}" if avg else ""
                    return score, f"https://www.themoviedb.org/{kind}/{tid}"
        if title:
            kind = "tv" if is_tv else "movie"
            url = (
                f"https://api.themoviedb.org/3/search/{kind}"
                f"?api_key={urllib.parse.quote(tmdb_key)}&query={urllib.parse.quote(title)}"
            )
            if year:
                url += f"&year={urllib.parse.quote(year)}"
            raw, _ = fetch_url(url, timeout=5)
            data = json.loads(raw.decode("utf-8"))
            results = data.get("results") or []
            if results:
                item = results[0]
                tid = item.get("id")
                avg = item.get("vote_average")
                if tid:
                    score = f"{float(avg):.1f}" if avg else ""
                    return score, f"https://www.themoviedb.org/{kind}/{tid}"
    except Exception:
        pass
    return "", ""


def fetch_douban_rexxar(
    douban_id: str,
    omdb_key: str = "",
    tmdb_key: str = "",
) -> dict:
    """Fetch structured movie/TV metadata and hot comments via Douban Rexxar API."""
    rexxar_headers = {
        "Referer": f"https://m.douban.com/movie/subject/{douban_id}/",
        "Accept": "application/json, text/plain, */*",
    }
    detail_json: dict | None = None
    last_err: Exception | None = None
    for kind in ("movie", "tv"):
        api_url = (
            f"https://m.douban.com/rexxar/api/v2/{kind}/{douban_id}"
            "?ck=&for_mobile=1"
        )
        try:
            raw, _ = fetch_url(api_url, extra_headers=rexxar_headers)
            detail_json = json.loads(raw.decode("utf-8"))
            break
        except urllib.error.HTTPError as exc:
            last_err = exc
            if exc.code != 404:
                raise
    if detail_json is None:
        if last_err:
            raise last_err
        raise ValueError("未获取到豆瓣数据")

    comments: list[str] = []
    try:
        kind = "tv" if detail_json.get("type") == "tv" else "movie"
        cmt_url = (
            f"https://m.douban.com/rexxar/api/v2/{kind}/{douban_id}/interests"
            "?count=2&order_by=hot&start=0&ck=&for_mobile=1"
        )
        cmt_raw, _ = fetch_url(cmt_url, extra_headers=rexxar_headers)
        cmt_json = json.loads(cmt_raw.decode("utf-8"))
        for item in cmt_json.get("interests", []):
            txt = (item.get("comment") or "").strip()
            if txt:
                comments.append(txt)
    except Exception:
        comments = []

    rating = detail_json.get("rating") or {}
    score_val = rating.get("value")
    vod_score = str(score_val) if score_val not in (None, "", 0) else "暂无"

    pic_obj = detail_json.get("pic") or {}
    vod_pic = pic_obj.get("large") or pic_obj.get("normal") or detail_json.get("cover_url") or ""

    directors = [d.get("name", "").strip() for d in (detail_json.get("directors") or []) if d.get("name")]
    writers = [w.get("name", "").strip() for w in (detail_json.get("writers") or []) if w.get("name")]
    actors = [a.get("name", "").strip() for a in (detail_json.get("actors") or [])[:12] if a.get("name")]

    aka = [str(x).strip() for x in (detail_json.get("aka") or []) if x]
    genres = [str(x).strip() for x in (detail_json.get("genres") or []) if x]
    countries = [str(x).strip() for x in (detail_json.get("countries") or []) if x]
    languages = [str(x).strip() for x in (detail_json.get("languages") or []) if x]
    pubdates = [str(x).strip() for x in (detail_json.get("pubdate") or []) if x]
    durations = [str(x).strip() for x in (detail_json.get("durations") or []) if x]

    episodes_count = detail_json.get("episodes_count") or 0
    vod_episodes = str(episodes_count) if episodes_count and int(episodes_count) > 0 else ""

    imdb_id = str(detail_json.get("imdb") or "").strip()
    title_str = str(detail_json.get("title") or "暂无").strip()
    orig_title = str(detail_json.get("original_title") or "").strip()
    year_str = str(detail_json.get("year") or "暂无").strip()
    is_tv = detail_json.get("type") == "tv"

    if not imdb_id:
        imdb_id = fetch_imdb_id_suggest(orig_title or title_str, "" if year_str == "暂无" else year_str)

    maoyan_score, maoyan_url = fetch_maoyan_info(title_str, "" if year_str == "暂无" else year_str)
    omdb_ratings = fetch_omdb_ratings(imdb_id, omdb_key)
    tmdb_score, tmdb_url = fetch_tmdb_rating(
        imdb_id,
        orig_title or title_str,
        "" if year_str == "暂无" else year_str,
        tmdb_key,
        is_tv,
    )

    return {
        "vod_name": title_str,
        "vod_original_title": orig_title,
        "vod_year": year_str,
        "vod_score": vod_score,
        "vod_pic": vod_pic,
        "vod_content": str(detail_json.get("intro") or "暂无").strip(),
        "vod_sub": "/".join(aka) if aka else "暂无",
        "vod_director": "/".join(directors) if directors else "暂无",
        "vod_writer": "/".join(writers) if writers else "暂无",
        "vod_actor": "/".join(actors) if actors else "暂无",
        "vod_class": "/".join(genres) if genres else "暂无",
        "vod_area": "/".join(countries) if countries else "暂无",
        "vod_pubdate": "/".join(pubdates) if pubdates else "暂无",
        "vod_lang": "/".join(languages) if languages else "暂无",
        "vod_duration": "/".join(durations) if durations else "暂无",
        "vod_episodes": vod_episodes,
        "vod_doubanid": douban_id,
        "vod_doubanid_url": f"https://movie.douban.com/subject/{douban_id}/",
        "vod_imdbid": imdb_id if imdb_id else "暂无",
        "vod_imdbid_url": f"https://www.imdb.com/title/{imdb_id}/" if imdb_id else "#",
        "vod_yinping": comments if comments else ["暂无"],
        "maoyan_score": maoyan_score,
        "maoyan_url": maoyan_url,
        "imdb_score": omdb_ratings["imdb_score"],
        "rt_score": omdb_ratings["rt_score"],
        "mc_score": omdb_ratings["mc_score"],
        "tmdb_score": tmdb_score,
        "tmdb_url": tmdb_url,
    }


def clean_text(raw: str) -> str:
    """Strip HTML tags, unescape entities, and collapse whitespace."""
    text = re.sub(r"<br\s*/?>", "\n", raw, flags=re.IGNORECASE)
    text = re.sub(r"<[^>]+>", "", text)
    text = html.unescape(text)
    lines = [re.sub(r"[ \t\r\f\v]+", " ", line).strip() for line in text.splitlines()]
    return "\n".join(line for line in lines if line)


def extract_info_field(info_html: str, labels: list[str]) -> str:
    """Extract a metadata field value from Douban's #info block."""
    for label in labels:
        pattern = (
            rf'<span\s+class=["\']pl["\']>\s*{re.escape(label)}\s*:?\s*</span>'
            rf'(.*?)(?:<br\s*/?>|</div>)'
        )
        m = re.search(pattern, info_html, flags=re.IGNORECASE | re.DOTALL)
        if m:
            val = clean_text(m.group(1)).replace("\n", " ")
            val = re.sub(r"\s*/\s*", "/", val).strip()
            if val:
                return val
    return ""


def parse_douban_detail(page_html: str, douban_id: str) -> dict:
    """Parse Douban subject HTML into template fields."""
    if "sec.douban.com" in page_html or "检测到有异常请求" in page_html:
        raise ValueError("豆瓣触发了反爬验证，请稍后再试或更换网络环境。")

    ld_data: dict = {}
    ld_match = re.search(
        r'<script\s+type=["\']application/ld\+json["\']>\s*(\{[\s\S]*?\})\s*</script>',
        page_html,
        flags=re.IGNORECASE,
    )
    if ld_match:
        try:
            ld_data = json.loads(ld_match.group(1))
        except json.JSONDecodeError:
            ld_data = {}

    # Title & year
    h1_match = re.search(r"<h1[^>]*>([\s\S]*?)</h1>", page_html, flags=re.IGNORECASE)
    h1_text = clean_text(h1_match.group(1)).replace("\n", " ") if h1_match else ""
    year_match = re.search(r"\((\d{4})\)\s*$", h1_text)
    vod_year = year_match.group(1) if year_match else ""

    title_span = re.search(
        r'<span\s+property=["\']v:itemreviewed["\'][^>]*>([\s\S]*?)</span>',
        page_html,
        flags=re.IGNORECASE,
    )
    vod_name = clean_text(title_span.group(1)).replace("\n", " ") if title_span else ""
    if not vod_name and ld_data.get("name"):
        vod_name = str(ld_data["name"]).split(" ")[0].strip()
    if not vod_name and h1_text:
        vod_name = re.sub(r"\s*\(\d{4}\)\s*$", "", h1_text).strip()

    # Poster
    pic_match = re.search(
        r'<div\s+id=["\']mainpic["\'][\s\S]*?<img[^>]+src=["\']([^"\']+)["\']',
        page_html,
        flags=re.IGNORECASE,
    )
    vod_pic = pic_match.group(1).strip() if pic_match else str(ld_data.get("image", ""))

    # Score
    score_match = re.search(
        r'property=["\']v:average["\'][^>]*>\s*([0-9.]+)\s*<',
        page_html,
        flags=re.IGNORECASE,
    )
    vod_score = score_match.group(1) if score_match else ""
    if not vod_score and isinstance(ld_data.get("aggregateRating"), dict):
        vod_score = str(ld_data["aggregateRating"].get("ratingValue", "") or "")

    # #info block
    info_match = re.search(
        r'<div\s+id=["\']info["\'][^>]*>([\s\S]*?)</div>',
        page_html,
        flags=re.IGNORECASE,
    )
    info_html = info_match.group(1) if info_match else ""

    vod_director = extract_info_field(info_html, ["导演"])
    vod_writer = extract_info_field(info_html, ["编剧"])
    vod_actor = extract_info_field(info_html, ["主演"])
    vod_class = extract_info_field(info_html, ["类型"])
    vod_area = extract_info_field(info_html, ["制片国家/地区"])
    vod_lang = extract_info_field(info_html, ["语言"])
    vod_pubdate = extract_info_field(info_html, ["上映日期", "首播"])
    vod_duration = extract_info_field(info_html, ["片长", "单集片长"])
    vod_episodes = extract_info_field(info_html, ["集数"])
    vod_sub = extract_info_field(info_html, ["又名"])
    vod_imdbid = extract_info_field(info_html, ["IMDb"])

    if not vod_year and vod_pubdate:
        ym = re.search(r"(\d{4})", vod_pubdate)
        if ym:
            vod_year = ym.group(1)

    # Fallbacks from JSON-LD
    if not vod_director and isinstance(ld_data.get("director"), list):
        vod_director = "/".join(d.get("name", "").split(" ")[0] for d in ld_data["director"] if d.get("name"))
    if not vod_writer and isinstance(ld_data.get("author"), list):
        vod_writer = "/".join(a.get("name", "").split(" ")[0] for a in ld_data["author"] if a.get("name"))
    if not vod_actor and isinstance(ld_data.get("actor"), list):
        vod_actor = "/".join(a.get("name", "").split(" ")[0] for a in ld_data["actor"][:10] if a.get("name"))
    if not vod_class and isinstance(ld_data.get("genre"), list):
        vod_class = "/".join(str(g) for g in ld_data["genre"] if g)

    # Synopsis (#link-report-intra)
    vod_content = ""
    report_match = re.search(
        r'<div[^>]+id=["\']link-report-intra["\'][^>]*>([\s\S]*?)</div>',
        page_html,
        flags=re.IGNORECASE,
    )
    if report_match:
        report_html = report_match.group(1)
        hidden_match = re.search(
            r'<span\s+class=["\']all\s+hidden["\'][^>]*>([\s\S]*?)</span>',
            report_html,
            flags=re.IGNORECASE,
        )
        if hidden_match:
            vod_content = clean_text(hidden_match.group(1))
        else:
            summary_match = re.search(
                r'<span\s+property=["\']v:summary["\'][^>]*>([\s\S]*?)</span>',
                report_html,
                flags=re.IGNORECASE,
            )
            vod_content = clean_text(summary_match.group(1) if summary_match else report_html)
    if not vod_content and ld_data.get("description"):
        vod_content = str(ld_data["description"]).strip()

    # Hot comments
    comments: list[str] = []
    hot_block = re.search(
        r'<div\s+id=["\']hot-comments["\'][^>]*>([\s\S]*?)<div\s+id=["\']?comments-section',
        page_html,
        flags=re.IGNORECASE,
    )
    search_scope = hot_block.group(1) if hot_block else page_html
    for cm in re.finditer(
        r'<span\s+class=["\']short["\'][^>]*>([\s\S]*?)</span>',
        search_scope,
        flags=re.IGNORECASE,
    ):
        txt = clean_text(cm.group(1)).replace("\n", " ")
        if txt:
            comments.append(txt)
        if len(comments) >= 2:
            break

    return {
        "vod_name": vod_name or "暂无",
        "vod_year": vod_year or "暂无",
        "vod_score": vod_score or "暂无",
        "vod_pic": vod_pic or "",
        "vod_content": vod_content or "暂无",
        "vod_sub": vod_sub or "暂无",
        "vod_director": vod_director or "暂无",
        "vod_writer": vod_writer or "暂无",
        "vod_actor": vod_actor or "暂无",
        "vod_class": vod_class or "暂无",
        "vod_area": vod_area or "暂无",
        "vod_pubdate": vod_pubdate or "暂无",
        "vod_lang": vod_lang or "暂无",
        "vod_duration": vod_duration or "暂无",
        "vod_episodes": vod_episodes or "",
        "vod_doubanid": douban_id,
        "vod_doubanid_url": f"https://movie.douban.com/subject/{douban_id}/",
        "vod_imdbid": vod_imdbid or "暂无",
        "vod_imdbid_url": f"https://www.imdb.com/title/{vod_imdbid}/" if vod_imdbid else "#",
        "vod_yinping": comments if comments else ["暂无"],
    }


class AppHandler(BaseHTTPRequestHandler):
    """HTTP request handler serving static UI and Douban proxy endpoints."""

    def log_message(self, format: str, *args) -> None:
        return

    def send_json(self, payload: dict, status: int = 200) -> None:
        body = json.dumps(payload, ensure_ascii=False).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def send_file(self, path: Path, content_type: str) -> None:
        if not path.is_file():
            self.send_error(404, "Not Found")
            return
        data = path.read_bytes()
        self.send_response(200)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self) -> None:
        parsed = urllib.parse.urlparse(self.path)
        qs = urllib.parse.parse_qs(parsed.query)

        if parsed.path in ("/", "/index.html"):
            self.send_file(BASE_DIR / "index.html", "text/html; charset=utf-8")
            return
        if parsed.path == "/preview.css":
            self.send_file(BASE_DIR / "preview.css", "text/css; charset=utf-8")
            return

        if parsed.path == "/api/search":
            query = (qs.get("q", [""])[0]).strip()
            if not query:
                self.send_json({"ok": False, "error": "请输入剧名或豆瓣ID"}, status=400)
                return
            try:
                api_url = (
                    "https://movie.douban.com/j/subject_suggest?q="
                    + urllib.parse.quote(query)
                )
                raw, _ = fetch_url(api_url)
                items = json.loads(raw.decode("utf-8"))
                results = []
                for item in items:
                    results.append({
                        "id": str(item.get("id", "")),
                        "title": item.get("title", ""),
                        "sub_title": item.get("sub_title", ""),
                        "year": item.get("year", ""),
                        "img": item.get("img", ""),
                        "type": item.get("type", ""),
                        "episode": item.get("episode", ""),
                    })
                self.send_json({"ok": True, "results": results})
            except Exception as exc:
                self.send_json({"ok": False, "error": f"搜索失败: {exc}"}, status=502)
            return

        if parsed.path == "/api/detail":
            douban_id = (qs.get("id", [""])[0]).strip()
            omdb_key = (qs.get("omdb_key", [""])[0]).strip()
            tmdb_key = (qs.get("tmdb_key", [""])[0]).strip()
            if not re.fullmatch(r"\d+", douban_id):
                self.send_json({"ok": False, "error": "豆瓣ID格式不正确"}, status=400)
                return
            try:
                data = fetch_douban_rexxar(douban_id, omdb_key=omdb_key, tmdb_key=tmdb_key)
                self.send_json({"ok": True, "data": data})
            except urllib.error.HTTPError as exc:
                self.send_json(
                    {"ok": False, "error": f"豆瓣接口返回 HTTP {exc.code}"},
                    status=502,
                )
            except Exception as exc:
                self.send_json({"ok": False, "error": f"获取详情失败: {exc}"}, status=502)
            return

        if parsed.path == "/api/image":
            img_url = (qs.get("url", [""])[0]).strip()
            if not img_url.startswith(("https://", "http://")):
                self.send_error(400, "Invalid url")
                return
            try:
                raw, ctype = fetch_url(img_url)
                self.send_response(200)
                self.send_header("Content-Type", ctype)
                if qs.get("download", ["0"])[0] == "1":
                    fname = (qs.get("filename", ["poster.jpg"])[0]).strip() or "poster.jpg"
                    encoded_name = urllib.parse.quote(fname)
                    self.send_header(
                        "Content-Disposition",
                        f"attachment; filename=\"poster.jpg\"; filename*=UTF-8''{encoded_name}",
                    )
                else:
                    self.send_header("Cache-Control", "public, max-age=86400")
                self.send_header("Content-Length", str(len(raw)))
                self.end_headers()
                self.wfile.write(raw)
            except (urllib.error.URLError, http.client.HTTPException, OSError):
                self.send_error(502, "Image proxy failed")
            return

        self.send_error(404, "Not Found")


class ThreadedHTTPServer(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True


def main() -> None:
    port = int(os.environ.get("PORT", DEFAULT_PORT))
    server = ThreadedHTTPServer(("127.0.0.1", port), AppHandler)
    url = f"http://127.0.0.1:{port}"
    print(f"Douban Template Generator running at {url}")
    if os.environ.get("NO_OPEN") != "1":
        threading.Timer(0.6, lambda: webbrowser.open(url)).start()
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nServer stopped.")
        server.server_close()


if __name__ == "__main__":
    main()
