# AI 接手文档（AI_HANDOFF）

> 更新时间：2026-12-14（Asia/Shanghai）
> 仓库：https://github.com/W0derful/rust-blog-backend（Public，默认分支 `main`）
> 当前阶段：前端 + 后端开发完成并已推送 GitHub；**尚未部署到公网**。
> 给接手的 AI：先读本文件，再读 [README.md](README.md) 和 [frontend/README.md](frontend/README.md)。动手前先 `git status` + `git log -1`，不要覆盖用户未提交的改动。

## 0. 一句话概览

**CRATE** 是一个技术档案风个人博客：Rust（Axum + SQLite + sqlx + utoipa）后端，Vue 3 + Vite 前端，单仓库；生产模式下后端在 `http://127.0.0.1:3000` 同时提供 REST API、Swagger UI 和 `frontend/dist` 的 SPA。视觉只参考 `ardot-design/` 的 CRATE 三张设计稿（暗色、16 列网格、超大窄体刊头、信号蓝 `#2744ff`、lime `#c9ff3d`）。

## 1. 当前状态速览

| 项目 | 状态 |
| --- | --- |
| 前端 | 完成：首页 / 文章 / 标签 / 归档 / 搜索 / 管理后台 / 404，桌面 + 390 手机端 |
| 后端 | 完成：原 API 全部保留；新增 SPA 静态托管与 history fallback |
| 数据 | 演示数据：13 posts（10 published / 3 draft）、23 tags、8 comments、7 authors；`view_count` 全为 0 |
| 运行 | 本机后端在 `127.0.0.1:3000`；Vite dev 未常驻，需要时 `npm run dev` |
| 测试 | 无自动化测试套件、无 CI；已用 headless Edge + CDP 手工验证核心流程（见 §7） |
| 部署 | **未部署**；GitHub Pages 不可用（跑不了 Rust + SQLite） |
| GitHub | 已推送：`https://github.com/W0derful/rust-blog-backend`，Public；账号 `W0derful` |
| 上线阻塞项 | 写接口未鉴权、默认管理员凭据、SQLite 持久化、HTTPS/CORS（见 §8） |

## 2. 快速启动

### 环境

- Rust stable（edition 2024；本机用 cargo 构建）+ Cargo.lock
- Node.js 20+ / npm（本机 Node 26.13、npm 11.20；Vite 6）
- SQLite 由 sqlx 的 bundled 库提供，无需单独安装
- Windows 注意：后端 exe 正在运行时 `cargo build` 无法覆盖它；先停进程（`Get-NetTCPConnection -LocalPort 3000` 找 PID）或换 `--target-dir`

### 生产模式（后端直接托管前端，3000）

```powershell
cd frontend
npm install
npm run build
cd ..
cargo run
# 打开 http://127.0.0.1:3000
```

- 后端默认 `BIND_ADDR=0.0.0.0:3000`（本机运行中的进程绑定在 `127.0.0.1:3000`）。
- 后台：`/admin`，默认 `admin` / `admin123`（可用环境变量覆盖）。
- Swagger：`/swagger-ui/`；OpenAPI JSON：`/api-docs/openapi.json`。
- 重新 `npm run build` 后无需重启后端（dist 运行时动态读取）；但**后端启动时 dist 不存在**的话，首次构建后要重启一次。
- 前端 history 路由已支持直链刷新；`/api`、`/swagger-ui`、`/api-docs` 下未匹配路径保持 404，不回退到 HTML。

### 开发模式（Vite 5173 代理后端 3000）

```powershell
# 终端 1（项目根）
cargo run

# 终端 2
cd frontend
npm run dev       # http://127.0.0.1:5173，/api /swagger-ui /api-docs 代理到 3000
```

`vite.config.js` 写死代理目标 `http://127.0.0.1:3000`。前端 API 基址默认同源，可用 `VITE_API_BASE` 覆盖（`src/api/client.js`）。

### 重置演示数据

```powershell
# 停后端后删除运行时库，再启动即可重新 seed
Remove-Item blog.db, blog.db-shm, blog.db-wal -ErrorAction SilentlyContinue
cargo run
```

- **`blog.db` 不提交到仓库**；首次启动自动建库、跑 `migrations/`、执行 seed。
- `sqlx-dev.db` 是 **sqlx 编译期校验库**，被提交到仓库；`.env` 只有 `DATABASE_URL=sqlite:./sqlx-dev.db`，不含密钥。
- 修改 seed 后，已有数据库不会自动重灌：需要删 `blog.db`，或同时提升 `src/db.rs` 里的 `VERSION`（当前 `"2"`）并处理已有数据。改 seed 时请保持幂等（当前 seed 按 slug/评论内容判重）。
- seed 的时间戳是**相对启动时刻**生成的（同日 3 篇共享时间戳，其余按设计稿时间线）；不要把它改成写死的 2026 日期，除非明确要固定历史日期。

## 3. 目录结构

```text
rust-blog-backend/
├─ src/                      # Rust 后端
│  ├─ main.rs                # 路由、SPA fallback、dist 解析
│  ├─ db.rs                  # SQL 查询、seed、demo_posts/demo_comments
│  ├─ handlers.rs            # 公共 API + utoipa ApiDoc
│  ├─ admin.rs               # 管理 API + AdminAuth 提取器
│  ├─ models.rs              # 请求/响应结构与 Swagger schema
│  └─ error.rs               # AppError → 统一 JSON 错误
├─ migrations/               # 001_init.sql / 002_meta.sql（运行时自动执行）
├─ frontend/
│  ├─ src/views/             # Home / Article / Tags / Archive / Search / Admin / NotFound
│  ├─ src/components/        # SiteHeader / SiteFooter / StatGrid / EntryRow / CommentSection
│  │  └─ admin/              # AdminLogin / Overview / Posts / PostForm / Comments / Tags / Pagination
│  ├─ src/stores/blog.js     # 公共数据缓存、统计、标签、评论计数
│  ├─ src/api/client.js      # fetch 封装 + ApiError + 全部接口方法
│  ├─ src/styles/base.css    # 设计令牌与全局原语
│  ├─ src/utils/             # format / markdown / auth / admin 辅助
│  ├─ screenshots/           # 验收截图（桌面 1440 + 手机 390）
│  ├─ README.md              # 前端细节
│  ├─ package-lock.json      # 提交
│  └─ dist/                  # 构建产物，gitignore
├─ blog.db                   # 运行时 DB，gitignore
├─ sqlx-dev.db               # 编译期校验 DB，提交
├─ .env                      # 仅编译期 DATABASE_URL，提交（无密钥）
├─ README.md                 # 启动/环境变量/静态托管/演示数据
└─ AI_HANDOFF.md             # 本文件
```

## 4. 后端（Rust）

### 4.1 技术栈 / 文件职责

- Axum 0.8、Tokio 1、sqlx 0.9（SQLite + macros + migrate）、utoipa 6、tower-http 0.7（cors/trace/fs）、thiserror 2。
- `src/main.rs`
  - `resolve_frontend_dist()`：`FRONTEND_DIST` → `./frontend/dist` → `CARGO_MANIFEST_DIR/frontend/dist`；启动日志会打印路径。
  - `RESERVED_PREFIXES = ["/api", "/swagger-ui", "/api-docs"]`；未匹配的保留前缀返回 404，不落到 SPA。
  - 非保留路径先 `ServeDir` 找真实文件，未命中 `ServeFile(index.html)`（**200**，为了 history 直链刷新）。
  - dist 不存在时 `/` 仍重定向 `/swagger-ui/`，其余前端路径返回 404 提示先 build。
  - `ServeDir::fallback` + `tower::ServiceExt::oneshot`，保留了原路由/API 行为。
- `src/db.rs`：`Db::open()` 开启 `foreign_keys(true)`、`max_connections(5)`、运行 `migrate!("./migrations")`、然后 `seed()`。查询全部用 `query!` / `query_as!` 编译期宏。
- `src/admin.rs`：`AdminAuth` 提取器只校验请求头 `X-Admin-Token` 是否等于配置 token；管理端路由挂在 `/api/admin`。
- `src/error.rs`：统一 `{ "code": "...", "message": "..." }` 错误体。

### 4.2 环境变量

| 变量 | 默认值 | 说明 |
| --- | --- | --- |
| `BIND_ADDR` | `0.0.0.0:3000` | 监听地址 |
| `DATABASE_URL` | `blog.db` | 运行时 SQLite 文件；不是 `.env` 里那个校验库 |
| `FRONTEND_DIST` | `frontend/dist` | 前端构建产物目录 |
| `ADMIN_USER` / `ADMIN_PASSWORD` | `admin` / `admin123` | 管理登录账号 |
| `ADMIN_TOKEN` | `dev-admin-token` | 管理接口令牌；前端存 localStorage `crate.admin.token` |

> `.env` **只在编译期**供 sqlx 宏读取；`main.rs` 不加载 dotenv。运行时设置这些变量用真实环境变量。

### 4.3 API 清单

公共（**注意写接口当前未鉴权**，见 §8）：

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| GET | `/api/health` | `{status, version}` |
| GET | `/api/posts` | 查询参数 `tag`、`status`(draft/published)、`q`、`page`、`per_page`(默认10, 最大100)；**不传 status 会包含草稿**；排序 `created_at DESC, id DESC` |
| POST | `/api/posts` | 新建；`status` 缺省 draft；201；**无鉴权** |
| GET | `/api/posts/{id}` | 详情（含草稿/正文） |
| PUT | `/api/posts/{id}` | 局部更新（只传要改字段）；**无鉴权** |
| DELETE | `/api/posts/{id}` | 删除；级联评论/标签关联；204；**无鉴权** |
| GET | `/api/posts/slug/{slug}` | 按 slug 取详情（含草稿） |
| GET | `/api/posts/{id}/comments` | 评论，`created_at ASC, id ASC` |
| POST | `/api/posts/{id}/comments` | 发评论 `{author, content}`；后端只校验非空；201 |
| DELETE | `/api/comments/{id}` | 删评论；**无鉴权**；204 |
| GET | `/api/tags` | 全部标签 + 文章数（含草稿；含未使用标签） |

管理端（全部需要 `X-Admin-Token`）：

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| POST | `/api/admin/login` | `{username,password}` → `{token, token_type:"ApiKey"}` |
| GET | `/api/admin/stats` | total_posts/published_posts/draft_posts/total_comments/total_tags/total_views/recent_posts |
| GET | `/api/admin/posts` | 含正文，分页/筛选同公共 `list_posts` |
| POST | `/api/admin/posts/batch-delete` | `{ids}` → `{affected}` |
| POST | `/api/admin/posts/batch-status` | `{ids,status}` → `{affected}` |
| GET | `/api/admin/comments` | 分页评论 |
| GET / POST | `/api/admin/tags` | 列表 / `{name}` 新建 |
| PUT / DELETE | `/api/admin/tags/{id}` | 重命名 `{name}` / 删除 |

请求/响应模型见 `src/models.rs`，也可直接打开 `/swagger-ui/`。错误统一为 `{code,message}`；`401` 会触发前端清 token 回登录页。

### 4.4 数据模型与 seed

- 表：`posts`、`tags`、`post_tags`、`comments`、`meta`。`post_tags` / `comments` 都是 `ON DELETE CASCADE`，连接已启用外键。
- `seed()` 由 `meta.demo_seed_version` 控制，当前 `VERSION = "2"`。
- `demo_posts()` 共 **13 篇**（10 published + 3 draft），顺序：
  `rust-blog-backend`、`swagger-overview`、`sqlx-compile-time-checks`、`axum-router-design`、`sqlite-in-production`、`api-error-handling`、`utoipa-openapi`、`tokio-async-intro`、`batch-operations`、`draft-cache-strategy`、`draft-dark-mode`、`writing-tech-blogs`、`post-195713`。
- 日期映射：索引 0/1/12 → 0 天前（三篇共享同一 `base` 时间戳）；索引 2..11 → `18 - index` 天前。对应设计稿时间线（writing 7 天前 → sqlx 16 天前）。
- `demo_comments()` 共 **8 条**：post1 为 小明 / Alice / 读者小明，其余分布在 5 篇已发布文章；`读者小明` 是后期补进 seed 的。
- 额外插入未使用标签 `rust`（count 0），用于复现标签页 UNUSED / DORMANT 状态；所以标签总数是 23。
- post1 正文已补全为 3 节 + 两个代码块的 Markdown（源在 `src/db.rs`；当前 `blog.db` 里也有）。当前运行库的 `updated_at` 因补正文变为 `2026-12-14 23:06:49`；seed 新库则是启动时间。
- **当前运行库与全新 seed 的 ID 可能不同**：当前 `blog.db` 中 `post-195713` 是 id 3；全新 seed 中它是 id 13，`sqlx-compile-time-checks` 是 id 3。前端/接口按 slug 或排序使用，不依赖固定 id（除了文章页 `#001` 展示和侧栏 ENDPOINTS 用 post.id；换库后数字会变）。
- 当前运行库与设计稿的评论顺序有差异：API 按 `created_at ASC, id ASC`，当前库为 Alice → 小明 → 读者小明；全新 seed 为 小明 → Alice → 读者小明。除非改排序或时间，否则不要当成 bug。

### 4.5 SQLx 编译期注意

- 所有 `query!` 宏在编译期对 `sqlx-dev.db` 校验 SQL/schema（`.env` 的 `DATABASE_URL` 指向它）。**新增/修改 SQL 或表结构**时必须保证 `sqlx-dev.db` 也有对应 schema，否则 `cargo check` 失败。
- 运行时 schema 由 `migrations/` 管理；新增迁移后应把对应变更同步到 `sqlx-dev.db`（或重新生成它），并保持 `.env` 的 `DATABASE_URL` 可用。
- 不要为了“方便”把真实 `blog.db` 提交进仓库。

## 5. 前端（Vue 3 + Vite）

### 5.1 技术栈与入口

- Vue 3.5 `<script setup>`、Vite 6、Vue Router 4；**无 UI 库、无 Pinia**；自己写 CSS。
- Markdown：`marked` + `DOMPurify`（`src/utils/markdown.js`）；fontsource 本地字体（Anton / Archivo Black / IBM Plex Mono / Inter）。
- 入口：`src/main.js` → `App.vue`（Header/Footer + 路由过渡）→ `router/index.js`。
- 路由：`/`（home）、`/posts/:slug`（article）、`/tags`、`/archive`、`/search?q=&page=`、`/admin`、`/:pathMatch(.*)*`（404）。`router.afterEach` 设 `document.title`；文章页加载后覆盖为文章标题。
- 滚动行为：同一路径 query 变化不跳顶（Home 自己滚到 entries）；`#hash` 滚动偏移 86。

### 5.2 数据流关键点

- `src/stores/blog.js`：响应式单例 `blogState`，`loadBlog({force})`：
  - 并行拉 `GET /api/posts?per_page=100`（含草稿）、`GET /api/posts?status=published&per_page=100`、`GET /api/tags`，再对**每篇**文章拉评论，缓存进 `comments`。
  - `blogStats`：totalEntries / publishedCount / draftCount / totalComments / totalTags / totalAuthors。
  - `featuredTags`：固定优先顺序 `Rust, Axum, sqlx, OpenAPI, 数据库, API, 随笔`（7 个）；Home 侧栏 `topTags` 取前 6，筛选条用 7 个；若 URL `?tag=` 不在其中则追加。
  - `commentCount(id)` / `commentsFor(id)` / `syncPostComments(id,list)`。
- **排序**：`sortPosts` 按 `created_at DESC`，同时间戳按 `id ASC`。后端 API 是 `id DESC`，所以 Home/Article/Archive/Search 前端会再排序；首条固定是「用 Rust 写一个博客后端」是设计稿要求，不要随手去掉 tie-break。
- **Home 缓存刷新**：`TagsView` / `ArchiveView` / `SearchView` 在 mount 时会 `loadBlog({force:true})`；**Home 在 `blogState.ready` 时直接复用缓存**。管理端 CRUD 后只刷新 admin stats，没有失效公共 store；因此在 SPA 内从 `/admin` 切回 `/` 可能看到旧数据，刷新页面即可。若修：在 `AdminView.onMutated` 里调用 `loadBlog({force:true})`，或让 Home 静默刷新。 (见 §9)
- **设计稿数字语义**（有意为之）：
  - `ALL 13` = 全部 posts（含草稿）；列表只显示 published；`10 PUBLISHED / 03 DRAFT`；
  - 标签 chip 的计数来自 `/api/tags`（含草稿），所以像 `随笔 02` 实际筛选出 1 篇已发布文章；`ALL` 下「SHOWING 01–05 / 10」是已发布数；
  - 评论数、作者数、标签数从全量数据计算；`08 COMMENTS`、`23 TAGS`、`07 AUTHORS`。
- **Article**：
  - 先 `GET /api/posts/slug/{slug}` 取文章，再拉评论；`loadBlog()` 仅用于上一篇/下一篇（失败不阻塞文章）。
  - `renderMarkdown()` 返回 `{html, headings}`；h2/h3 生成 `section-N` id；目录高亮用 IntersectionObserver；没有标题时 TOC 退化为「正文 / 评论」。
  - 正文 h2 由 CSS counter 自动编号 `01/02/03`；代码块显示 language；`pre::before` 取 `data-lang`。
  - 草稿可通过直链打开，页面显示 DRAFT 提示；公开列表/归档/搜索不包含草稿。
  - 评论表单校验：作者 40 字、内容 1000 字（前端限制，后端只校验非空）；提交后追加、同步 header 计数与 store；`POST /api/posts/{id}/comments`。
  - 上/下一篇按 `blogState.published` 顺序：next = 列表下一项（Rust post 的 next 是 Swagger）；草稿不在 published 中，因此无相邻项。
  - 元数据侧栏 7 行（ENTRY ID / SLUG / STATUS / AUTHOR / CREATED / UPDATED / COMMENTS）；阅读时长在 `END OF ENTRY` 右侧。
- **Tags / Archive / Search**：三个页面独立实现（未共享 Home 的列表状态）；只展示 published；Search 通过 `api.listPosts({status:'published', q, page, per_page:10})` 做服务端搜索，支持 `q` / `page` query、竞态保护、关键词高亮、空态与引导；Archive 按年/月分组；Tags 展示全部 23 个标签及分布。
- **Admin**：`AdminView.vue` 管登录态、Tab、toast、会话 provide；子组件 `components/admin/*` 管各自领域；`utils/admin.js` 做 payload/错误转换。登录成功后 token 存 localStorage（key `crate.admin.token`），401 清 token 回登录页；默认账号提示仅用于本地演示。
- **管理端写请求**：`AdminPosts` / `AdminComments` 调用的 `createPost` / `updatePost` / `deletePost` / `deleteComment` 都是**公共路径**，但 `src/api/client.js` 已支持并传入 `X-Admin-Token`；给这些公共写路由加 `AdminAuth` 不会破坏现有管理端（见 §8）。
- **样式文件**：`src/styles/base.css` 是全局令牌/原语；各视图/组件 scoped CSS。字体全局只在 `main.js` 引入。`screenshots/` 是验收截图，不是运行时资源。

### 5.3 设计参考与约束

- 用户明确要求：**只参考 `D:\AIcoding\workbuddy\ardot-design` 的三张图片**（CRATE-home / CRATE-article / CRATE-banner），不要引入其他目录的设计。
- 页面落地优先视觉：超大 Anton 刊头、Archivo Black 区块标题、mono 标签、16 列网格、上下细线、页脚 marquee + 巨大水印 + 条形码；首页 12 格数据矩阵、终端条、筛选 chip、右侧 TAGS/SYSTEM/API 侧栏。
- 设计稿是 1440 宽；响应式在 760/900/960/1024/1200 有断点。改动后请同时检查 1440 与 390 无横向溢出（marquee 允许裁切）。
- 截图重新生成可用 headless Edge，或直接看 `frontend/screenshots/`；截图不含在构建里，但会进仓库。

## 6. Git / GitHub 工作流

- 仓库：`https://github.com/W0derful/rust-blog-backend`（Public，`main`）。
- 本地 `origin` 已配置；初始提交 `7a0cfd9`（本文件与后续文档/修复会有新提交）。
- 本机 GitHub CLI：`%LOCALAPPDATA%\Programs\gh\bin\gh.exe`（便携版，未加入 PATH 时用绝对路径）；已以 `W0derful` 登录（keyring）。
- 本机 git 配置：`user.name=W0derful`，`user.email=224787437+W0derful@users.noreply.github.com`（仅 local repo 配置）。
- 本机系统代理 `127.0.0.1:7890`（用户按需开关）。大文件下载/推送慢时，给命令带：
  `$env:HTTPS_PROXY='http://127.0.0.1:7890'; $env:HTTP_PROXY='http://127.0.0.1:7890'`
  git 已设置 `credential.https://github.com.helper` 为 gh（`gh auth setup-git` 写入全局配置）。
- 提交前检查：`git status --short`，确保没有 `blog.db`、`*.log`、`node_modules`、`dist`、`target`、真实 token。
- `.env` 是有意提交的（只含编译期 `DATABASE_URL`）；**不要把密钥放进 `.env`**，运行时管理员凭据请用部署环境变量。

## 7. 已验证内容

- `npm run build` 通过（Vue 3 / Vite）；`cargo check` 通过；后端 `cargo build` 通过。
- 全新库 seed 实测（临时 DB + 3102 端口）：13 posts（10 published / 3 draft）、23 tags、8 comments、7 authors，post1 正文 874 字符，草稿 `post-195713` 存在；测试后清理临时 DB / 构建。
- headless Edge + CDP 核心流程：首页标签筛选 + query 同步、分页、中文搜索、顶部搜索框、评论发布与计数同步、404、移动菜单。
- 管理端：登录/错误密码/token 校验、新建文章、编辑、批量发布/转草稿/批量删除、标签新建/重命名/删除、评论删除；测试数据已清空。
- 路由/静态托管：`/`、`/posts/:slug`、`/tags`、`/archive`、`/search`、`/admin` 直链返回 index.html；`/assets/*` 正常；`/api/health`、`/api/posts`、`/swagger-ui/` 正常；`/api/does-not-exist` 返回 404 而非 HTML。
- 手机 390：首页/文章/标签/归档/搜索/管理端 `scrollWidth === 390`，无页面横向溢出；移动菜单可用。

**没有做的**：自动化测试、CI、真实公网部署、HTTPS、浏览器兼容性矩阵、无障碍全量审计、真实触屏测试。

## 8. 上线前 TODO（按优先级）

### P0 — 安全（公网部署前必须）

1. **给写接口加鉴权**：
   - `POST /api/posts`、`PUT /api/posts/{id}`、`DELETE /api/posts/{id}`、`DELETE /api/comments/{id}` 目前无鉴权。
   - 最小改动：在 `handlers.rs` 的 `create_post` / `update_post` / `delete_post` / `delete_comment` 参数中加 `_auth: AdminAuth`（或把这些路由改为 `/api/admin` 下的受保护路由）；保持管理端前端继续发送 `X-Admin-Token`（client 已支持）。
   - 评论 `POST /api/posts/{id}/comments` 可保持公开（博客需要读者评论），但上线前应加限流、服务端长度限制（当前仅非空）、反垃圾（如蜜罐/验证码/审核），并考虑评论内容转义（前端已 `textContent` 渲染，安全；API 仍存原文）。
2. **替换默认凭据**：部署环境设置 `ADMIN_USER` / `ADMIN_PASSWORD` / `ADMIN_TOKEN`，不要沿用 `admin/admin123` 和 `dev-admin-token`。
3. **收紧 CORS**：`CorsLayer::permissive()` 改为仅允许你的前端域名（同源部署时可关掉 CORS）。若前后端分离，设置 `VITE_API_BASE` 并相应配置。
4. **HTTPS + 反代**：Caddy/Nginx 终止 TLS，后端仅监听内网/本机；隐藏 Swagger 或加保护（可选）。
5. **数据保护**：SQLite 放持久化卷/磁盘，定期备份；限制管理令牌和部署环境变量读取权限。

### P0 — 部署（当前未做）

- 推荐：**单机 VPS + Docker 或 systemd + Caddy**；构建 `cargo build --release`、`npm run build`，部署二进制 + `frontend/dist` + 可写 SQLite 目录；`BIND_ADDR=127.0.0.1:3000` 由 Caddy 反代；SQLite 文件放持久化目录并备份。
- 备选：Fly.io / Render / Railway 需**持久化卷**（SQLite），注意休眠、卷大小、备份。
- 不建议第一步做前后端分离（Vercel/Netlify + 后端）：需处理 CORS、`VITE_API_BASE`、API 域名与 SQLite 卷，复杂度更高。
- GitHub Pages **不可行**（无法运行 Rust 后端 + SQLite）。
- 部署后检查：`/`、`/posts/rust-blog-backend` 直链刷新、`/api/health`、`/swagger-ui/`、登录与备份恢复。

### P1 — 功能 / 质量

- 修复 Home 公共 store 缓存失效（见 §9 第一条）。
- `view_count` 自增（当前永远 0；文章详情/列表展示 00）；具体实现需决定是 GET 时递增还是单独埋点。
- 自动化测试 + CI（至少：`cargo check`、`npm run build`、核心 API 冒烟；Playwright 可选）。
- 后端输入校验增强：标题/正文/评论长度、slug 格式、评论频率；更友好的错误（SQLite UNIQUE 等）。
- SEO：`index.html` 静态 title/description 已有；可按文章动态 meta/OG、sitemap、RSS。
- 性能：fontsource 当前引入了较多子集（CSS ~158KB、JS ~325KB minified），可只保留 latin；组件按路由懒加载；图片/字体缓存头。
- 无障碍：焦点管理、aria、对比度、键盘导航进一步检查。

## 9. 已知问题 / 注意事项（踩坑记录）

1. **管理端修改后 Home 可能显示旧缓存**：`AdminView.onMutated()` 只刷新 stats；Home 复用 `blogState`，不 force 刷新（Tags/Archive/Search 会 force）。刷新页面即可看到新数据。推荐修法：`AdminView.onMutated` 里 `loadBlog({force:true}).catch(()=>{})`，或 Home 在 ready 时静默刷新。
2. **运行中的后端二进制可能落后于源码**：本机当前 3000 进程启动于 2026-12-14 23:03，之后 `src/db.rs` 的 seed 有修改（不影响现有 `blog.db`）。改 Rust 后要 `cargo build` 并重启才会生效；Windows 下 exe 被占用会构建失败，先停进程。
3. **`seed` 只跑一次**：`meta.demo_seed_version = "2"`。只改 `src/db.rs` 的 demo 数据不会更新已有 `blog.db`；需要删库或提升版本来重灌。若提升版本，注意当前 seed 的判重逻辑（按 slug / 评论内容）只补缺失、不覆盖已有正文。
4. **`.env` 不是运行时配置**：`main.rs` 不加载 dotenv；`.env` 只给 sqlx 编译期宏用。运行时 `DATABASE_URL` 默认 `blog.db`，管理员账号走环境变量。
5. **`sqlx-dev.db` 与 `blog.db` 别混淆**：前者是编译期 SQL 校验库（提交）；后者是运行库（忽略）。schema 改动要同时考虑两边。
6. **保留前缀 404**：新增后端路由时注意 `RESERVED_PREFIXES`/fallback 行为；新增前端路由无需改后端（SPA fallback 自动处理），但新增 `/api` 路径不要被 SPA fallback 吞掉。
7. **排序**：后端 `id DESC` vs 前端 tie-break `id ASC`；Home/Archive/Search 都显式排序，保持首条为 Rust。新增列表时沿用 `sortPosts` 或同样逻辑。
8. **标签计数语义**：标签数量包含草稿与未使用标签；筛选后 published 数量可能小于 chip 数字（如 随笔 02 → 1 篇）；这是为了与设计稿数字一致，不要“顺手修正”。
9. **日期解析**：`src/utils/format.js` 直接解析 ISO 字符串的本地日期部分，不经过 `Date` 时区换算；避免跨时区显示漂移。新增日期展示请复用。
10. **草稿可被公开 API 读取**：`GET /api/posts` 不带 status、`/api/posts/{id}`、`/api/posts/slug/{slug}` 都会返回草稿；前端公开页只展示 published，但直链可预览草稿。上线前若要真正隐藏草稿，应在后端按鉴权/查询参数过滤。
11. **管理端默认 token/凭据是演示值**：上线必须改；repo 里 `.env` 没有它们，默认值在 `src/admin.rs`。
12. **本机代理**：当前机器大流量访问 GitHub 可能需要 `127.0.0.1:7890`；gh 命令与 git push 可带 `HTTP(S)_PROXY` 环境变量；不要把代理写进仓库配置。
13. **截图与设计稿**：`frontend/screenshots` 是最终验收图；设计原图在仓库外 `D:\AIcoding\workbuddy\ardot-design`（本机路径）。不要因为找不到设计原图就引入其他视觉参考。
14. **本地数据库/文章内容**：`blog.db` 中 post1 的 `updated_at` 是 23:06（补正文导致）；全新 seed 的 `updated_at` 是启动时间。不要把它当成异常。

## 10. 关键文件索引

| 想改什么 | 看哪里 |
| --- | --- |
| API 路由 / SPA 托管 / 环境变量 | `src/main.rs`、`src/handlers.rs`、`src/admin.rs` |
| 数据模型 / SQL / seed | `src/models.rs`、`src/db.rs`、`migrations/` |
| 前端 API 封装 | `frontend/src/api/client.js` |
| 公共数据/统计/排序 | `frontend/src/stores/blog.js`、`frontend/src/utils/format.js` |
| 设计系统 / 按钮 / 表单 / 列表 | `frontend/src/styles/base.css` |
| 首页 | `frontend/src/views/HomeView.vue`、`components/StatGrid.vue`、`components/EntryRow.vue` |
| 文章页 / Markdown / 评论 | `frontend/src/views/ArticleView.vue`、`components/CommentSection.vue`、`utils/markdown.js` |
| 标签 / 归档 / 搜索 | `frontend/src/views/TagsView.vue`、`ArchiveView.vue`、`SearchView.vue` |
| 管理后台 | `frontend/src/views/AdminView.vue`、`frontend/src/components/admin/*`、`utils/admin.js` |
| 页头/页脚/移动菜单 | `frontend/src/components/SiteHeader.vue`、`SiteFooter.vue` |
| 启动/部署说明 | `README.md`、`frontend/README.md` |
| 验收截图 | `frontend/screenshots/` |

## 11. 接手检查清单（建议顺序）

1. 读本文件 → `README.md` → `frontend/README.md`；`git status`、`git log -1`。
2. 确认服务：`http://127.0.0.1:3000/api/health`；若未运行，`cargo run`（或按需 `npm run build` 后重启）。
3. 若只改文档/前端：`cd frontend && npm run build`；若改 Rust：`cargo check`，必要时 `cargo build` + 停旧进程重启。
4. 改数据/seed：先想清楚是否影响现有 `blog.db`；不要提交 `blog.db`、日志、node_modules、target、dist。
5. 上线前先做 §8 的 P0 安全项；不要直接把当前版本暴露公网。
6. 改完更新本文件/README 的相关事实（路由、环境变量、seed 版本、当前状态），并跑一遍核心冒烟；推送前检查 `git status` 与是否含密钥。

---

**最近变更摘要**：新增 CRATE Vue 3 前端与 Axum SPA 托管；补齐文章 Markdown、seed 数据（13 posts / 23 tags / 8 comments、post1 正文、未使用 `rust` 标签）；加入演示 seed 可复现的日期映射；发布 GitHub Public 仓库；新增本接手文档。
