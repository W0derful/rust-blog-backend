mod admin;
mod db;
mod error;
mod handlers;
mod models;

use std::path::{Path, PathBuf};

use axum::{
    extract::Request,
    http::StatusCode,
    response::{IntoResponse, Redirect},
    routing::{delete, get, post, put},
    Router,
};
use tower::ServiceExt;
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
};
use tracing::{info, warn};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    admin::{
        admin_comments, admin_posts, admin_tags, batch_delete, batch_status, create_tag,
        delete_tag, login, rename_tag, stats,
    },
    db::Db,
    handlers::{
        create_comment, create_post, delete_comment, delete_post, get_post, get_post_by_slug,
        health, list_comments, list_posts, list_tags, update_post, ApiDoc,
    },
};

/// 由后端保留的路由前缀：这些前缀下未匹配到具体路由时必须返回 404，不能回退到前端 SPA。
const RESERVED_PREFIXES: [&str; 3] = ["/api", "/swagger-ui", "/api-docs"];

/// 判断请求路径是否落在后端保留前缀下（`/api`、`/api/...`、`/api-docs/...` 等）。
fn is_reserved_path(path: &str) -> bool {
    RESERVED_PREFIXES.iter().any(|prefix| {
        path == *prefix
            || path
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

/// 解析前端构建产物目录与入口文件。
///
/// 优先使用环境变量 `FRONTEND_DIST`；未设置时默认使用相对当前工作目录的 `frontend/dist`。
/// 若当前工作目录下没有构建产物，再尝试编译期记录的项目根目录，便于从其他目录启动二进制。
fn resolve_frontend_dist() -> (PathBuf, PathBuf, bool) {
    let dist_dir = match std::env::var("FRONTEND_DIST") {
        Ok(dir) if !dir.trim().is_empty() => PathBuf::from(dir),
        _ => {
            let cwd_relative = PathBuf::from("frontend/dist");
            if cwd_relative.join("index.html").is_file() {
                cwd_relative
            } else {
                let manifest_relative = Path::new(env!("CARGO_MANIFEST_DIR")).join("frontend/dist");
                if manifest_relative.join("index.html").is_file() {
                    manifest_relative
                } else {
                    cwd_relative
                }
            }
        }
    };
    // 存在时转为绝对路径：启动日志更清晰，且后续不受工作目录影响。
    let dist_dir = std::path::absolute(&dist_dir).unwrap_or(dist_dir);
    let index_html = dist_dir.join("index.html");
    let ready = index_html.is_file();
    (dist_dir, index_html, ready)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_blog_backend=info,tower_http=info".into()),
        )
        .init();

    let database_path =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "blog.db".to_string());
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_string());

    let (dist_dir, index_html, dist_ready) = resolve_frontend_dist();
    if dist_ready {
        info!("前端静态资源目录: {}", dist_dir.display());
        info!("SPA 入口文件: {}", index_html.display());
    } else {
        warn!(
            "未找到前端构建产物: {}（可设置 FRONTEND_DIST 指定目录）；请先执行 `cd frontend && npm run build`；\
             当前 `/` 将重定向到 /swagger-ui/，其余前端路由返回 404",
            index_html.display()
        );
    }

    admin::init_admin_auth();
    let db = Db::open(&database_path).await?;

    let admin_router = Router::new()
        .route("/login", post(login))
        .route("/stats", get(stats))
        .route("/posts", get(admin_posts))
        .route("/posts/batch-delete", post(batch_delete))
        .route("/posts/batch-status", post(batch_status))
        .route("/comments", get(admin_comments))
        .route("/tags", get(admin_tags).post(create_tag))
        .route("/tags/{id}", put(rename_tag).delete(delete_tag));

    // 前端 SPA 静态服务：dist 中的真实文件（如 /assets/...）直接返回；未命中时回退到
    // index.html，状态码保持 200，供 Vue Router history 模式直链刷新。
    let spa_service = ServeDir::new(&dist_dir).fallback(ServeFile::new(&index_html));

    let mut app = Router::new()
        .route("/api/health", get(health))
        .route("/api/posts", get(list_posts).post(create_post))
        .route(
            "/api/posts/{id}",
            get(get_post).put(update_post).delete(delete_post),
        )
        .route("/api/posts/slug/{slug}", get(get_post_by_slug))
        .route(
            "/api/posts/{id}/comments",
            get(list_comments).post(create_comment),
        )
        .route("/api/comments/{id}", delete(delete_comment))
        .route("/api/tags", get(list_tags))
        .nest("/api/admin", admin_router);

    if !dist_ready {
        // 未构建前端时保留原有行为：根路径重定向到 Swagger UI。
        app = app.route("/", get(|| async { Redirect::temporary("/swagger-ui/") }));
    }

    let app = app
        .merge(
            SwaggerUi::new("/swagger-ui")
                .url("/api-docs/openapi.json", ApiDoc::openapi()),
        )
        .fallback(move |req: Request| {
            let spa_service = spa_service.clone();
            async move {
                // 后端保留前缀（/api、/swagger-ui、/api-docs）下未匹配的路由返回 404，
                // 避免被 SPA fallback 误返回 index.html。
                if is_reserved_path(req.uri().path()) {
                    return StatusCode::NOT_FOUND.into_response();
                }
                if !dist_ready {
                    return (
                        StatusCode::NOT_FOUND,
                        "前端构建产物不存在：请先执行 `cd frontend && npm run build`，或通过 FRONTEND_DIST 指定 dist 目录",
                    )
                        .into_response();
                }
                match spa_service.oneshot(req).await {
                    Ok(response) => response.into_response(),
                    Err(infallible) => match infallible {},
                }
            }
        })
        .with_state(db)
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    info!("博客后端已启动: http://{}", addr);
    if dist_ready {
        info!("前端页面: http://{}/", addr);
    }
    info!("Swagger UI: http://{}/swagger-ui/", addr);
    info!("OpenAPI JSON: http://{}/api-docs/openapi.json", addr);
    info!("Admin API: http://{}/api/admin/stats", addr);

    axum::serve(listener, app).await?;
    Ok(())
}
