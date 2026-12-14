use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

/// 文章状态：draft（草稿）/ published（已发布）
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PostStatus {
    Draft,
    Published,
}

impl PostStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            PostStatus::Draft => "draft",
            PostStatus::Published => "published",
        }
    }

    pub fn from_str_opt(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "draft" => Some(PostStatus::Draft),
            "published" => Some(PostStatus::Published),
            _ => None,
        }
    }
}

/// 文章列表项（不含正文）
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PostSummary {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub author: String,
    pub tags: Vec<String>,
    pub status: PostStatus,
    pub view_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

/// 文章详情（含正文）
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub content: String,
    pub author: String,
    pub tags: Vec<String>,
    pub status: PostStatus,
    pub view_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

/// 分页文章列表
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PostList {
    pub items: Vec<PostSummary>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
}

/// 创建文章请求
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreatePostRequest {
    pub title: String,
    #[schema(example = "my-first-post")]
    pub slug: Option<String>,
    pub excerpt: Option<String>,
    pub content: String,
    pub author: Option<String>,
    pub tags: Option<Vec<String>>,
    pub status: Option<PostStatus>,
}

/// 更新文章请求（字段可选，只更新传入的字段）
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
pub struct UpdatePostRequest {
    pub title: Option<String>,
    pub slug: Option<String>,
    pub excerpt: Option<String>,
    pub content: Option<String>,
    pub author: Option<String>,
    pub tags: Option<Vec<String>>,
    pub status: Option<PostStatus>,
}

/// 评论
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Comment {
    pub id: i64,
    pub post_id: i64,
    pub author: String,
    pub content: String,
    pub created_at: String,
}

/// 创建评论请求
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateCommentRequest {
    pub author: String,
    pub content: String,
}

/// 标签及文章数量
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TagCount {
    pub name: String,
    pub count: i64,
}

/// 文章列表查询参数
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListPostsQuery {
    /// 按标签筛选
    pub tag: Option<String>,
    /// 按状态筛选：draft / published
    pub status: Option<String>,
    /// 标题或正文关键词搜索
    pub q: Option<String>,
    /// 页码，从 1 开始，默认 1
    pub page: Option<i64>,
    /// 每页条数，默认 10，最大 100
    pub per_page: Option<i64>,
}

/// 通用分页参数
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PaginationQuery {
    /// 页码，从 1 开始，默认 1
    pub page: Option<i64>,
    /// 每页条数，默认 10，最大 100
    pub per_page: Option<i64>,
}

/// 统一错误响应
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiErrorBody {
    pub code: String,
    pub message: String,
}

/// 健康检查响应
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

// ===== 后台管理 =====

/// 管理端登录请求
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AdminLoginRequest {
    pub username: String,
    pub password: String,
}

/// 管理端登录响应
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AdminLoginResponse {
    pub token: String,
    pub token_type: String,
}

/// 后台数据看板
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AdminStats {
    pub total_posts: i64,
    pub published_posts: i64,
    pub draft_posts: i64,
    pub total_comments: i64,
    pub total_tags: i64,
    pub total_views: i64,
    pub recent_posts: Vec<PostSummary>,
}

/// 后台文章列表（含正文）
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AdminPostList {
    pub items: Vec<Post>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
}

/// 带 ID 的标签项（管理端用）
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TagItem {
    pub id: i64,
    pub name: String,
    pub count: i64,
}

/// 批量操作：ID 列表
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct IdsRequest {
    pub ids: Vec<i64>,
}

/// 批量改状态请求
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchStatusRequest {
    pub ids: Vec<i64>,
    pub status: PostStatus,
}

/// 批量操作结果
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchResult {
    pub affected: u64,
}

/// 新建 / 重命名标签请求
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TagMutationRequest {
    pub name: String,
}

/// 管理端评论分页列表
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AdminCommentList {
    pub items: Vec<Comment>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
}
