# Douban Glass · 一键获取豆瓣发帖模板（Rust + Rune 液态玻璃版）

基于 **Rust** 与 GPU 渲染原生 UI 框架 **[Rune](https://github.com/anomalyco/rune)** 构建的豆瓣影视信息抓取与论坛 HTML 卡片模板生成器，采用 macOS Liquid Glass（液态玻璃）设计语言、实时背景模糊、弹簧物理动效、自定义动态/静态壁纸与数据看板。

## 功能特性

- **豆瓣检索与多站评分聚合**
  - 支持输入剧名 / 电影名 / 豆瓣 ID / 豆瓣链接一键检索与选片
  - 对接豆瓣 Rexxar 接口与热评，并并发补全猫眼、IMDb，支持可选 OMDb / TMDB API Key
  - 支持「夸克圈原版」「阳光亚克力」「融合美学版」三种 HTML 模板实时切换与预览
  - 内置智能网盘粘贴解析，自动识别夸克、百度、115、阿里、光鸭、迅雷并生成 `[ttreply]` 区块
  - 支持推荐标题 / HTML 源码一键复制与海报本地保存
- **macOS 液态玻璃（Liquid Glass）与动效**
  - GPU 实时 `backdrop_blur` 磨砂玻璃、连续圆角、渐变高光描边与弹簧动画（`Spring`）
  - **背景主导的深色 / 浅色切换**：深浅色切换主要改变背景光影氛围，核心组件与橘橙强调色保持视觉统一
  - **自定义动态 / 静态壁纸**：内置 5 套实时 GPU 动态壁纸，支持本地文件选择器或直接拖拽图片到窗口更换静态壁纸，支持实时调节模糊半径、通透度与动效倍速
- **数据看板与历史片单**
  - 4 组带快捷跳转的 KPI 卡片、交互式评分趋势面积图、斜纹高亮片单类型环形图、折角标签页榜单

## 本地运行

项目已内置所需的 `third_party/rune` 源码及补丁依赖，克隆仓库后即可直接编译运行（无需额外配置路径）：

```bash
cargo run --release
```

运行单元测试：

```bash
cargo test
```

## 打包 Windows 安装程序

需要安装 Inno Setup 6 或 7（简体中文语言包），运行脚本即可自动完成测试、Release 编译与安装包打包：

```powershell
.\scripts\build_installer.ps1
```

生成的安装程序位于 `dist\DoubanGlass-Setup-0.1.0.exe`。

## 原版 Web 脚本归档

原零依赖 Python + Web 版实现已完整保留在 [`legacy-web/`](legacy-web/) 目录中，可随时通过 `python legacy-web/server.py` 启动。

## 开源致谢

- UI 渲染引擎使用并内置了 [anomalyco/rune](https://github.com/anomalyco/rune)（MIT License，见 `third_party/rune/LICENSE` 与 `third_party/rune/THIRD_PARTY_NOTICES.md`）。
