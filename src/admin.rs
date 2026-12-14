use std::sync::OnceLock;

use axum::{
    extract::{FromRequestParts, Path, Query, State},
    http::{request::Parts, StatusCode},
    Json,
};

use crate::{
    db::Db,
    error::{AppError, AppResult},
    models::{
        AdminCommentList, AdminLoginRequest, AdminLoginResponse, AdminPostList, AdminStats,
        ApiErrorBody, BatchResult, BatchStatusRequest, IdsRequest, ListPostsQuery,
        PaginationQuery, TagItem, TagMutationRequest,
    },
};

struct AdminConfig {
    username: String,
    password: String,
    token: String,
}

static CONFIG: OnceLock<AdminConfig> = OnceLock::new();

/// 在启动时初始化管理员账号与令牌
pub fn init_admin_auth() {
    let _ = CONFIG.set(AdminConfig {
        username: std::env::var("ADMIN_USER").unwrap_or_else(|_| "admin".to_string()),
        password: std::env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "admin123".to_string()),
        token: std::env::var("ADMIN_TOKEN").unwrap_or_else(|_| "dev-admin-token".to_string()),
    });
}

fn config() -> &'static AdminConfig {
    CONFIG.get().expect("admin auth is not initialized")
}

/// 管理端令牌提取器：要求请求头 X-Admin-Token
pub struct AdminAuth;

impl<S: Send + Sync> FromRequestParts<S> for AdminAuth {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let provided = parts
            .headers
            .get("X-Admin-Token")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default();
        if provided == config().token {
            Ok(AdminAuth)
        } else {
            Err(AppError::Unauthorized)
        }
    }
}

#[utoipa::path(
    post,
    path = "/api/admin/login",
    tag = "admin",
    request_body = AdminLoginRequest,
    responses(
        (status = 200, description = "登录成功，返回管理令牌", body = AdminLoginResponse),
        (status = 401, description = "账号或密码错误", body = ApiErrorBody)
    )
)]
pub async fn login(
    Json(payload): Json<AdminLoginRequest>,
) -> AppResult<Json<AdminLoginResponse>> {
    if payload.username == config().username && payload.password == config().password {
        Ok(Json(AdminLoginResponse {
            token: config().token.clone(),
            token_type: "ApiKey".to_string(),
        }))
    } else {
        Err(AppError::Unauthorized)
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/stats",
    tag = "admin",
    security(("AdminToken" = [])),
    responses(
        (status = 200, description = "数据看板", body = AdminStats),
        (status = 401, description = "缺少或错误的令牌", body = ApiErrorBody)
    )
)]
pub async fn stats(
    State(db): State<Db>,
    _auth: AdminAuth,
) -> AppResult<Json<AdminStats>> {
    Ok(Json(db.admin_stats().await?))
}

#[utoipa::path(
    get,
    path = "/api/admin/posts",
    tag = "admin",
    security(("AdminToken" = [])),
    params(ListPostsQuery),
    responses(
        (status = 200, description = "后台文章列表（含正文）", body = AdminPostList),
        (status = 401, description = "缺少或错误的令牌", body = ApiErrorBody)
    )
)]
pub async fn admin_posts(
    State(db): State<Db>,
    Query(params): Query<ListPostsQuery>,
    _auth: AdminAuth,
) -> AppResult<Json<AdminPostList>> {
    Ok(Json(db.admin_list_posts(params).await?))
}

#[utoipa::path(
    post,
    path = "/api/admin/posts/batch-delete",
    tag = "admin",
    security(("AdminToken" = [])),
    request_body = IdsRequest,
    responses(
        (status = 200, description = "批量删除结果", body = BatchResult),
        (status = 401, description = "缺少或错误的令牌", body = ApiErrorBody)
    )
)]
pub async fn batch_delete(
    State(db): State<Db>,
    _auth: AdminAuth,
    Json(payload): Json<IdsRequest>,
) -> AppResult<Json<BatchResult>> {
    Ok(Json(db.batch_delete_posts(payload).await?))
}

#[utoipa::path(
    post,
    path = "/api/admin/posts/batch-status",
    tag = "admin",
    security(("AdminToken" = [])),
    request_body = BatchStatusRequest,
    responses(
        (status = 200, description = "批量改状态结果", body = BatchResult),
        (status = 401, description = "缺少或错误的令牌", body = ApiErrorBody)
    )
)]
pub async fn batch_status(
    State(db): State<Db>,
    _auth: AdminAuth,
    Json(payload): Json<BatchStatusRequest>,
) -> AppResult<Json<BatchResult>> {
    Ok(Json(db.batch_set_post_status(payload).await?))
}

#[utoipa::path(
    get,
    path = "/api/admin/comments",
    tag = "admin",
    security(("AdminToken" = [])),
    params(PaginationQuery),
    responses(
        (status = 200, description = "后台评论列表", body = AdminCommentList),
        (status = 401, description = "缺少或错误的令牌", body = ApiErrorBody)
    )
)]
pub async fn admin_comments(
    State(db): State<Db>,
    Query(params): Query<PaginationQuery>,
    _auth: AdminAuth,
) -> AppResult<Json<AdminCommentList>> {
    Ok(Json(
        db.admin_list_comments(params.page.unwrap_or(1), params.per_page.unwrap_or(10))
            .await?,
    ))
}

#[utoipa::path(
    get,
    path = "/api/admin/tags",
    tag = "admin",
    security(("AdminToken" = [])),
    responses(
        (status = 200, description = "后台标签列表", body = [TagItem]),
        (status = 401, description = "缺少或错误的令牌", body = ApiErrorBody)
    )
)]
pub async fn admin_tags(
    State(db): State<Db>,
    _auth: AdminAuth,
) -> AppResult<Json<Vec<TagItem>>> {
    Ok(Json(db.admin_list_tags().await?))
}

#[utoipa::path(
    post,
    path = "/api/admin/tags",
    tag = "admin",
    security(("AdminToken" = [])),
    request_body = TagMutationRequest,
    responses(
        (status = 200, description = "标签创建成功", body = TagItem),
        (status = 400, description = "标签名无效或已存在", body = ApiErrorBody),
        (status = 401, description = "缺少或错误的令牌", body = ApiErrorBody)
    )
)]
pub async fn create_tag(
    State(db): State<Db>,
    _auth: AdminAuth,
    Json(payload): Json<TagMutationRequest>,
) -> AppResult<Json<TagItem>> {
    Ok(Json(db.create_tag(payload).await?))
}

#[utoipa::path(
    put,
    path = "/api/admin/tags/{id}",
    tag = "admin",
    security(("AdminToken" = [])),
    params(("id" = i64, Path, description = "标签 ID")),
    request_body = TagMutationRequest,
    responses(
        (status = 200, description = "重命名后的标签", body = TagItem),
        (status = 400, description = "标签名无效或已存在", body = ApiErrorBody),
        (status = 401, description = "缺少或错误的令牌", body = ApiErrorBody),
        (status = 404, description = "标签不存在", body = ApiErrorBody)
    )
)]
pub async fn rename_tag(
    State(db): State<Db>,
    Path(id): Path<i64>,
    _auth: AdminAuth,
    Json(payload): Json<TagMutationRequest>,
) -> AppResult<Json<TagItem>> {
    Ok(Json(db.rename_tag(id, payload).await?))
}

#[utoipa::path(
    delete,
    path = "/api/admin/tags/{id}",
    tag = "admin",
    security(("AdminToken" = [])),
    params(("id" = i64, Path, description = "标签 ID")),
    responses(
        (status = 204, description = "删除成功"),
        (status = 401, description = "缺少或错误的令牌", body = ApiErrorBody),
        (status = 404, description = "标签不存在", body = ApiErrorBody)
    )
)]
pub async fn delete_tag(
    State(db): State<Db>,
    Path(id): Path<i64>,
    _auth: AdminAuth,
) -> AppResult<StatusCode> {
    db.delete_tag(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
