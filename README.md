# Rust Blog Backend

基于 Axum + SQLite 的博客后端，同时直接托管 `frontend/dist` 下的 Vue 3 + Vite 前端构建产物。生产模式下只需访问 `http://127.0.0.1:3000`。

> 新接手的 AI / 协作者：先读 [AI_HANDOFF.md](AI_HANDOFF.md)（架构、数据、已知问题、上线 TODO、踩坑记录）。
> GitHub：<https://github.com/W0derful/rust-blog-backend>

## 目录结构

- `src/`：Rust 后端源码（`src/main.rs` 负责路由与前端静态托管）
- `frontend/`：Vue 3 + Vite 前端源码，构建产物输出到 `frontend/dist`；页面与技术说明见 [`frontend/README.md`](frontend/README.md)
- `frontend/screenshots/`：最终验收截图（桌面 1440 + 手机 390）
- `AI_HANDOFF.md`：面向后续 AI 的完整接手文档
- `migrations/`：SQLite 数据库迁移
- `blog.db`：默认运行时数据库（不提交到仓库；首次启动自动建库并灌入演示数据）
- `.env`：仅保存 sqlx 编译期校验用的 `DATABASE_URL=sqlite:./sqlx-dev.db`，不含密钥；`sqlx-dev.db` 随仓库提交，保证 clone 后可编译

## 快速开始

### 生产模式（推荐，后端直接托管前端，端口 3000）

```powershell
# 1. 构建前端（首次需先安装依赖）
cd frontend
npm install
npm run build
cd ..

# 2. 启动后端（默认监听 0.0.0.0:3000，工作目录为项目根）
cargo run
```

浏览器访问 <http://127.0.0.1:3000/>。前端 history 路由（`/`、`/posts/:slug`、`/tags`、`/archive`、`/search`、`/admin` 等）可直接访问或刷新；`/assets/...` 静态资源由后端直接返回。

### 开发模式（前端热更新 5173，后端 3000）

```powershell
# 终端 1：启动后端
cargo run

# 终端 2：启动 Vite 开发服务器
cd frontend
npm install
npm run dev
```

访问 <http://127.0.0.1:5173/>。Vite 会把 `/api`、`/swagger-ui`、`/api-docs` 代理到 `http://127.0.0.1:3000`。

## 常用地址与默认账号

- 前端页面：<http://127.0.0.1:3000/>
- 健康检查：<http://127.0.0.1:3000/api/health>
- Swagger UI：<http://127.0.0.1:3000/swagger-ui/>
- OpenAPI JSON：<http://127.0.0.1:3000/api-docs/openapi.json>
- 后台管理默认账号：`admin` / `admin123`（可通过环境变量覆盖）
- 管理端默认令牌：`dev-admin-token`（请求头 `X-Admin-Token`）

## 环境变量

| 变量 | 默认值 | 说明 |
| --- | --- | --- |
| `BIND_ADDR` | `0.0.0.0:3000` | 后端监听地址 |
| `DATABASE_URL` | `blog.db` | 运行时 SQLite 数据库路径 |
| `FRONTEND_DIST` | `frontend/dist`（相对当前工作目录） | 前端构建产物目录；未设置且当前工作目录下不存在时，会回退到项目根目录的 `frontend/dist` |
| `ADMIN_USER` / `ADMIN_PASSWORD` / `ADMIN_TOKEN` | `admin` / `admin123` / `dev-admin-token` | 后台登录账号、密码与管理令牌 |

## 演示数据

- 首次启动（数据库不存在或没有 demo seed 标记）会自动执行迁移并灌入演示数据：13 posts（10 published / 3 draft）、23 tags、8 comments、7 authors。
- 首页/归档/搜索只展示 `published` 文章；演示时间线按设计稿排布，`rust-blog-backend` 与 `swagger-overview` 共享同一时间戳，前端用 `id ASC` 打破平局，因此首页第一条固定是「用 Rust 写一个博客后端」。
- 演示文章「用 Rust 写一个博客后端」的 Markdown 正文（3 个小节 + 代码块）已写入 `src/db.rs` 的 seed，全新数据库也能得到与截图一致的文章页。
- 运行时写入的 `blog.db`、`blog.db-shm`、`blog.db-wal` 和日志已在 `.gitignore` 中忽略，不会提交。

## 前端静态托管规则

- 后端启动时检查 `frontend/dist/index.html` 并在日志中输出 dist 路径与是否存在；即使前端未构建，后端也能正常启动。
- 前端未构建时：`/` 重定向到 `/swagger-ui/`，其余前端路由返回 404 并提示先执行 `npm run build`。
- 路由优先级：`/api/*`、`/swagger-ui/*`、`/api-docs/*` 等后端路由优先；这些保留前缀下未匹配的路径始终返回 404，不会返回前端 HTML。
- 其他请求先尝试 `frontend/dist` 中的真实文件（如 `/assets/...`），未命中则返回 `frontend/dist/index.html`（200），用于支持 history 路由直链刷新。
- 修改前端后重新执行 `cd frontend && npm run build` 即可生效，后端无需重启；若启动时 dist 尚不存在，首次构建后需重启一次后端。
