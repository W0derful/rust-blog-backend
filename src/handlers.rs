use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde_json::json;
use utoipa::{
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
    Modify, OpenApi,
};

use crate::{
    admin::{
        __path_admin_comments, __path_admin_posts, __path_admin_tags, __path_batch_delete,
        __path_batch_status, __path_create_tag, __path_delete_tag, __path_login,
        __path_rename_tag, __path_stats,
    },
    db::Db,
    error::AppResult,
    models::{
        AdminCommentList, AdminLoginRequest, AdminLoginResponse, AdminPostList, AdminStats,
        ApiErrorBody, BatchResult, BatchStatusRequest, Comment, CreateCommentRequest,
        CreatePostRequest, HealthResponse, IdsRequest, ListPostsQuery, Post,
        PostList, PostStatus, PostSummary, TagCount, TagItem, TagMutationRequest,
        UpdatePostRequest,
    },
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[utoipa::path(
    get,
    path = "/api/health",
    tag = "system",
    responses((status = 200, description = "服务运行正常", body = HealthResponse))
)]
pub async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok", "version": VERSION }))
}

#[utoipa::path(
    get,
    path = "/api/posts",
    params(ListPostsQuery),
    tag = "posts",
    responses(
        (status = 200, description = "文章列表（分页）", body = PostList),
        (status = 400, description = "查询参数错误", body = ApiErrorBody)
    )
)]
pub async fn list_posts(
    State(db): State<Db>,
    Query(query): Query<ListPostsQuery>,
) -> AppResult<Json<PostList>> {
    Ok(Json(db.list_posts(query).await?))
}

#[utoipa::path(
    post,
    path = "/api/posts",
    tag = "posts",
    request_body = CreatePostRequest,
    responses(
        (status = 201, description = "文章创建成功", body = Post),
        (status = 400, description = "参数错误或 slug 重复", body = ApiErrorBody)
    )
)]
pub async fn create_post(
    State(db): State<Db>,
    Json(payload): Json<CreatePostRequest>,
) -> AppResult<(StatusCode, Json<Post>)> {
    let post = db.create_post(payload).await?;
    Ok((StatusCode::CREATED, Json(post)))
}

#[utoipa::path(
    get,
    path = "/api/posts/{id}",
    tag = "posts",
    params(("id" = i64, Path, description = "文章 ID")),
    responses(
        (status = 200, description = "文章详情", body = Post),
        (status = 404, description = "文章不存在", body = ApiErrorBody)
    )
)]
pub async fn get_post(
    State(db): State<Db>,
    Path(id): Path<i64>,
) -> AppResult<Json<Post>> {
    Ok(Json(db.get_post(id).await?))
}

#[utoipa::path(
    get,
    path = "/api/posts/slug/{slug}",
    tag = "posts",
    params(("slug" = String, Path, description = "文章 slug")),
    responses(
        (status = 200, description = "文章详情", body = Post),
        (status = 404, description = "文章不存在", body = ApiErrorBody)
    )
)]
pub async fn get_post_by_slug(
    State(db): State<Db>,
    Path(slug): Path<String>,
) -> AppResult<Json<Post>> {
    Ok(Json(db.get_post_by_slug(&slug).await?))
}

#[utoipa::path(
    put,
    path = "/api/posts/{id}",
    tag = "posts",
    params(("id" = i64, Path, description = "文章 ID")),
    request_body = UpdatePostRequest,
    responses(
        (status = 200, description = "更新后的文章", body = Post),
        (status = 400, description = "参数错误", body = ApiErrorBody),
        (status = 404, description = "文章不存在", body = ApiErrorBody)
    )
)]
pub async fn update_post(
    State(db): State<Db>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdatePostRequest>,
) -> AppResult<Json<Post>> {
    Ok(Json(db.update_post(id, payload).await?))
}

#[utoipa::path(
    delete,
    path = "/api/posts/{id}",
    tag = "posts",
    params(("id" = i64, Path, description = "文章 ID")),
    responses(
        (status = 204, description = "删除成功"),
        (status = 404, description = "文章不存在", body = ApiErrorBody)
    )
)]
pub async fn delete_post(State(db): State<Db>, Path(id): Path<i64>) -> AppResult<StatusCode> {
    db.delete_post(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/posts/{id}/comments",
    tag = "comments",
    params(("id" = i64, Path, description = "文章 ID")),
    responses(
        (status = 200, description = "评论列表", body = [Comment]),
        (status = 404, description = "文章不存在", body = ApiErrorBody)
    )
)]
pub async fn list_comments(
    State(db): State<Db>,
    Path(id): Path<i64>,
) -> AppResult<Json<Vec<Comment>>> {
    Ok(Json(db.list_comments(id).await?))
}

#[utoipa::path(
    post,
    path = "/api/posts/{id}/comments",
    tag = "comments",
    params(("id" = i64, Path, description = "文章 ID")),
    request_body = CreateCommentRequest,
    responses(
        (status = 201, description = "评论创建成功", body = Comment),
        (status = 400, description = "参数错误", body = ApiErrorBody),
        (status = 404, description = "文章不存在", body = ApiErrorBody)
    )
)]
pub async fn create_comment(
    State(db): State<Db>,
    Path(id): Path<i64>,
    Json(payload): Json<CreateCommentRequest>,
) -> AppResult<(StatusCode, Json<Comment>)> {
    let comment = db.create_comment(id, payload).await?;
    Ok((StatusCode::CREATED, Json(comment)))
}

#[utoipa::path(
    delete,
    path = "/api/comments/{id}",
    tag = "comments",
    params(("id" = i64, Path, description = "评论 ID")),
    responses(
        (status = 204, description = "删除成功"),
        (status = 404, description = "评论不存在", body = ApiErrorBody)
    )
)]
pub async fn delete_comment(State(db): State<Db>, Path(id): Path<i64>) -> AppResult<StatusCode> {
    db.delete_comment(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/tags",
    tag = "tags",
    responses((status = 200, description = "全部标签及文章数", body = [TagCount]))
)]
pub async fn list_tags(State(db): State<Db>) -> AppResult<Json<Vec<TagCount>>> {
    Ok(Json(db.list_tags().await?))
}

/// 通过 Modify 注入 Swagger 里的 AdminToken 安全方案
struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "AdminToken",
                SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("X-Admin-Token"))),
            );
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    modifiers(&SecurityAddon),
    paths(
        health,
        list_posts,
        create_post,
        get_post,
        get_post_by_slug,
        update_post,
        delete_post,
        list_comments,
        create_comment,
        delete_comment,
        list_tags,
        login,
        stats,
        admin_posts,
        batch_delete,
        batch_status,
        admin_comments,
        admin_tags,
        create_tag,
        rename_tag,
        delete_tag
    ),
    components(schemas(
        AdminCommentList,
        AdminLoginRequest,
        AdminLoginResponse,
        AdminPostList,
        AdminStats,
        ApiErrorBody,
        BatchResult,
        BatchStatusRequest,
        Comment,
        CreateCommentRequest,
        CreatePostRequest,
        HealthResponse,
        IdsRequest,
        Post,
        PostList,
        PostStatus,
        PostSummary,
        TagCount,
        TagItem,
        TagMutationRequest,
        UpdatePostRequest
    )),
    tags(
        (name = "posts", description = "文章管理"),
        (name = "comments", description = "评论管理"),
        (name = "tags", description = "标签统计"),
        (name = "system", description = "系统信息"),
        (name = "admin", description = "后台管理（需 X-Admin-Token 鉴权）")
    ),
    info(
        title = "Rust 博客后端 API",
        version = "0.1.0",
        description = "基于 Axum + sqlx + utoipa 的博客后端。代码即文档，打开 /swagger-ui 即可查看全部接口。后台管理接口需先调用 /api/admin/login 获取令牌，并在请求头带 X-Admin-Token。"
    )
)]
pub struct ApiDoc;
