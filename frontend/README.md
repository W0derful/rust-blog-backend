# CRATE — Rust 博客前端

CRATE 是 `rust-blog-backend` 的技术档案风前端：暗色编辑排版、16 列制图网格、超大窄体刊头、信号蓝 + 酸性 lime 点缀。

视觉只参考 `ardot-design/CRATE-*.png` 三张设计稿，并落成可交互的真实页面。前端为 Vue 3 + Vite 单页应用，生产构建由 Rust 后端直接托管；开发时用 Vite 代理后端 API。

## 技术栈

- **Vue 3.5**（`<script setup>`）+ **Vite 6** + **Vue Router 4**
- **marked** + **DOMPurify**：文章正文 Markdown 渲染与 XSS 清洗
- **@fontsource**：Anton / Archivo Black / IBM Plex Mono / Inter 本地打包，不依赖外部 CDN
- **无 UI 组件库、无状态管理库**：视觉全部手写 CSS，跨页数据用轻量响应式 store
- 图标/装饰（棋盘格、斜线、圆点、三角形、条形码、水印）全部用 CSS/SVG 实现

## 页面与功能

| 路由 | 页面 | 说明 |
| --- | --- | --- |
| `/` | INDEX | CRATE 刊头、12 格数据矩阵、终端状态条、文章列表 + 标签筛选 + 分页、标签索引、系统数据、公开 API 列表 |
| `/posts/:slug` | ENTRY | 文章元信息条、Markdown 正文（标题自动编号、代码块语言标签）、滚动联动的目录 TOC、元数据/标签/接口侧栏、评论列表 + 发布表单、上一篇/下一篇 |
| `/tags` | TAGS | 标签索引、TOP TAGS 排行、按文章数分布、23 格标签矩阵；点击跳转首页筛选 |
| `/archive` | ARCHIVE | 按年份/月份分组的归档账本，仅展示已发布文章，含评论数与作者 |
| `/search?q=` | SEARCH | 全站检索（标题/正文/摘要），关键词高亮、结果分页、相关标签；空关键词展示引导 |
| `/admin` | ADMIN | 登录 + 数据看板 + 文章 CRUD + 批量发布/转草稿/删除 + 评论管理 + 标签新建/重命名/删除 |
| 其它 | 404 | 同风格 LOST ENTRY 页面 |

通用能力：

- 响应式：桌面 1440、平板、手机 390 均可用；手机菜单折叠、筛选/卡片/表格自适应，无横向溢出。
- 状态：加载、错误重试、空态（含标签无已发布文章、搜索无结果等）。
- 搜索：顶部搜索框 `/` 快捷键聚焦，支持中文关键词；首页/标签/归档/搜索/文章之间可完整跳转。
- 评论：发布后即时追加、计数同步（文章头部 + 评论标题 + 首页/归档缓存）。
- 管理端：默认账号 `admin` / `admin123`（可通过后端环境变量覆盖），令牌保存在 `localStorage`，401 自动退出；危险操作有 confirm，操作结果有 toast。
- 文章正文会先经 DOMPurify 清洗再渲染；外链自动 `target="_blank" rel="noreferrer"`。

## 本地运行

```powershell
cd frontend
npm install
npm run dev        # http://127.0.0.1:5173，/api 代理到 127.0.0.1:3000
```

需要先启动后端（项目根目录 `cargo run`，监听 3000）。

生产构建与后端托管：

```powershell
cd frontend
npm run build      # 产物在 frontend/dist
cd ..
cargo run          # 访问 http://127.0.0.1:3000
```

后端会优先匹配 API / Swagger 路由，再托管 `frontend/dist`；前端 history 路由直链刷新由 SPA fallback 处理，详见根目录 [README](../README.md)。重新构建后后端无需重启（dist 动态读取）。

## 目录结构

```text
frontend/
├─ public/favicon.svg
├─ screenshots/            # 最终验收截图（1440 桌面 + 390 手机）
├─ src/
│  ├─ api/client.js        # 统一 fetch 封装 + ApiError
│  ├─ components/          # SiteHeader / SiteFooter / StatGrid / EntryRow / CommentSection
│  │  └─ admin/            # AdminLogin / Overview / Posts / PostForm / Comments / Tags / Pagination
│  ├─ router/index.js      # 7 条路由 + 滚动行为
│  ├─ stores/blog.js       # 公共博客数据缓存、统计、标签、评论计数
│  ├─ styles/base.css      # 设计令牌、网格、按钮、表单、条目行、分页等全局原语
│  ├─ utils/               # 格式化、Markdown 渲染、管理端辅助、auth
│  ├─ views/               # Home / Article / Tags / Archive / Search / Admin / NotFound
│  ├─ App.vue
│  └─ main.js
├─ index.html
├─ vite.config.js
└─ package.json
```

## 数据与接口说明

- 公共首页/归档只展示 `published` 文章；统计数字（13 entries / 10 published / 03 draft / 08 comments / 23 tags / 07 authors）来自 `/api/posts`、`/api/tags` 与逐篇评论合并计算，与设计稿一致。
- 排序为 `created_at DESC`，同一时间戳以 `id ASC` 作为稳定次序（因此首页首条是「用 Rust 写一个博客后端」，与设计稿一致）。
- 文章正文按后端返回的 Markdown 渲染；支持 h2/h3 标题（自动生成目录与章节编号）、代码块、行内代码、表格、引用、列表、图片等。
- 演示数据：post `#001`「用 Rust 写一个博客后端」的正文已按设计稿补全为带 3 个小节与代码块的 Markdown，并同步写入后端 seed（`src/db.rs`）。运行时 `blog.db` 不随仓库提交，首次启动会自动建库并灌入 13 posts（10 published / 3 draft）、23 tags、8 comments；`src/db.rs` 中的日期映射与 `id ASC` 平局规则共同保证首页顺序与设计稿一致。
- 后端目前不递增 `view_count`（管理端显示 00）；评论删除接口本身未做鉴权（后端既有行为，前端仍带 token 调用）；草稿仅能通过直链预览，不会进入公开列表、归档或搜索。
- 主要依赖接口：`GET /api/posts`、`GET /api/posts/slug/{slug}`、`GET/POST /api/posts/{id}/comments`、`GET /api/tags`、`/api/admin/*`、`POST/PUT/DELETE /api/posts`。

## 验证记录

- `npm run build` 通过，最终产物 `index-*.js` / `index-*.css` 由后端 3000 托管；`/`、`/posts/:slug`、`/tags`、`/archive`、`/search`、`/admin`、404 直链刷新正常。
- 自动化 headless Edge + CDP 实测：首页标签筛选（Rust → 5 篇、URL 同步 `?tag=Rust`）、分页（page 2）、顶部搜索提交（中文「文档」→ 3 条）、评论发布（计数 3→4、头部同步）、管理端登录、新建/编辑/批量发布/转草稿/批量删除文章、标签新建/重命名/删除、评论删除。
- 测试数据已全部清理：最终为 13 posts（10 published / 3 draft）、23 tags、8 comments；无 `ZZ / 自动测试` 残留。
- 390px 视口实测首页/文章/标签/归档/搜索/管理端 `scrollWidth === 390`，无横向溢出（页脚 marquee 按设计裁切）；390px 移动菜单可开合、跳转后自动收起。

截图见 [`screenshots/`](./screenshots)。
