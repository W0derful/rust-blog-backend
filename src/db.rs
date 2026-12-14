use chrono::Local;
use sqlx::{
    migrate, query, query_as, query_scalar,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    SqlitePool, Transaction,
};

use crate::{
    error::{AppError, AppResult},
    models::{
        AdminCommentList, AdminPostList, AdminStats, BatchResult, BatchStatusRequest, Comment,
        CreateCommentRequest, CreatePostRequest, IdsRequest, ListPostsQuery, Post, PostList,
        PostStatus, PostSummary, TagCount, TagItem, TagMutationRequest, UpdatePostRequest,
    },
};

type SqliteTx<'a> = Transaction<'a, sqlx::Sqlite>;

/// 查询中间结构：sqlx 宏按列名映射，tags_csv 由 GROUP_CONCAT 拼出
struct PostRow {
    id: i64,
    title: String,
    slug: String,
    excerpt: String,
    content: String,
    author: String,
    status: String,
    view_count: i64,
    created_at: String,
    updated_at: String,
    tags_csv: String,
}

struct TagCountRow {
    name: String,
    count: i64,
}

struct TagItemRow {
    id: i64,
    name: String,
    count: i64,
}

#[derive(Clone)]
pub struct Db {
    pool: SqlitePool,
}

impl Db {
    pub async fn open(path: &str) -> AppResult<Self> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await?;
        migrate!("./migrations").run(&pool).await?;

        let db = Self { pool };
        db.seed().await?;
        Ok(db)
    }

    /// 幂等的 demo 数据初始化：由 meta.demo_seed_version 控制，只灌一次
    async fn seed(&self) -> AppResult<()> {
        const VERSION: &str = "2";

        let seeded: Option<String> = query_scalar!(
            r#"SELECT value FROM meta WHERE key = 'demo_seed_version'"#
        )
        .fetch_optional(&self.pool)
        .await?;
        if seeded.as_deref() == Some(VERSION) {
            return Ok(());
        }

        // 用同一个基准时间，保证同日创建的 rust / swagger / 草稿三篇共享时间戳；
        // 前端再以 id 升序打破平局，得到与设计稿一致的阅读顺序。
        let base = Local::now();
        for (index, sample) in demo_posts().into_iter().enumerate() {
            let slug = sample.slug.clone().unwrap_or_default();
            let exists: i64 = query_scalar!(
                r#"SELECT COUNT(*) AS "count!" FROM posts WHERE slug = ?"#,
                slug
            )
            .fetch_one(&self.pool)
            .await?;
            if exists > 0 {
                continue;
            }

            let post = self.create_post(sample).await?;
            // 时间线：三篇同日，其余按设计稿从新到旧排列（writing 7 天前 → sqlx 16 天前）。
            let days_ago = match index {
                0 | 1 | 12 => 0,
                n => 18 - n as i64,
            };
            let created = (base - chrono::Duration::days(days_ago))
                .format("%Y-%m-%dT%H:%M:%S%:z")
                .to_string();
            query!(
                "UPDATE posts SET created_at = ?, updated_at = ? WHERE id = ?",
                created,
                created,
                post.id
            )
            .execute(&self.pool)
            .await?;
        }

        for (slug, author, content, days_ago) in demo_comments() {
            let post_id: Option<i64> =
                query_scalar!(r#"SELECT id FROM posts WHERE slug = ?"#, slug)
                    .fetch_optional(&self.pool)
                    .await?;
            let Some(post_id) = post_id else {
                continue;
            };
            let exists: i64 = query_scalar!(
                r#"SELECT COUNT(*) AS "count!" FROM comments
                   WHERE post_id = ? AND author = ? AND content = ?"#,
                post_id,
                author,
                content
            )
            .fetch_one(&self.pool)
            .await?;
            if exists > 0 {
                continue;
            }
            let created = (Local::now() - chrono::Duration::days(days_ago))
                .format("%Y-%m-%dT%H:%M:%S%:z")
                .to_string();
            query!(
                "INSERT INTO comments (post_id, author, content, created_at) VALUES (?, ?, ?, ?)",
                post_id,
                author,
                content,
                created
            )
            .execute(&self.pool)
            .await?;
        }

        // 保留一个从未被文章引用的标签，让“UNUSED / DORMANT”演示状态在全新数据库里也能复现。
        let unused_exists: i64 = query_scalar!(
            r#"SELECT COUNT(*) AS "count!" FROM tags WHERE name = 'rust'"#
        )
        .fetch_one(&self.pool)
        .await?;
        if unused_exists == 0 {
            query!("INSERT INTO tags (name) VALUES ('rust')")
                .execute(&self.pool)
                .await?;
        }

        query!(
            "INSERT INTO meta (key, value) VALUES ('demo_seed_version', ?) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            VERSION
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    fn tags_from_csv(csv: &str) -> Vec<String> {
        if csv.trim().is_empty() {
            Vec::new()
        } else {
            csv.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        }
    }

    fn status_of(value: &str) -> PostStatus {
        PostStatus::from_str_opt(value).unwrap_or(PostStatus::Draft)
    }

    fn into_summary(row: PostRow) -> PostSummary {
        PostSummary {
            id: row.id,
            title: row.title,
            slug: row.slug,
            excerpt: row.excerpt,
            author: row.author,
            tags: Self::tags_from_csv(&row.tags_csv),
            status: Self::status_of(&row.status),
            view_count: row.view_count,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }

    fn into_post(row: PostRow) -> Post {
        let PostRow {
            id,
            title,
            slug,
            excerpt,
            content,
            author,
            status,
            view_count,
            created_at,
            updated_at,
            tags_csv,
        } = row;
        Post {
            id,
            title,
            slug,
            excerpt,
            content,
            author,
            tags: Self::tags_from_csv(&tags_csv),
            status: Self::status_of(&status),
            view_count,
            created_at,
            updated_at,
        }
    }

    fn validate_tags(tags: &[String]) -> AppResult<()> {
        for tag in tags {
            let trimmed = tag.trim();
            if trimmed.is_empty() || trimmed.contains(',') {
                return Err(AppError::BadRequest(
                    "标签不能为空，也不能包含逗号".to_string(),
                ));
            }
        }
        Ok(())
    }

    fn normalize_tags(tags: &[String]) -> Vec<String> {
        let mut result = Vec::new();
        for tag in tags {
            let trimmed = tag.trim().to_string();
            if !trimmed.is_empty() && !result.contains(&trimmed) {
                result.push(trimmed);
            }
        }
        result
    }

    async fn sync_tags(tx: &mut SqliteTx<'_>, post_id: i64, tags: &[String]) -> AppResult<()> {
        query!("DELETE FROM post_tags WHERE post_id = ?", post_id)
            .execute(&mut **tx)
            .await?;
        for tag in tags {
            query!("INSERT OR IGNORE INTO tags (name) VALUES (?)", tag)
                .execute(&mut **tx)
                .await?;
            let tag_id: i64 = query_scalar!("SELECT id FROM tags WHERE name = ?", tag)
                .fetch_one(&mut **tx)
                .await?;
            query!(
                "INSERT OR IGNORE INTO post_tags (post_id, tag_id) VALUES (?, ?)",
                post_id,
                tag_id
            )
            .execute(&mut **tx)
            .await?;
        }
        Ok(())
    }

    fn make_slug(title: &str) -> String {
        let base: String = title
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let base = base.trim_matches('-').to_string();
        let base = if base.is_empty() { "post".to_string() } else { base };
        format!("{}-{}", base, Local::now().format("%H%M%S"))
    }

    pub async fn list_posts(&self, query_params: ListPostsQuery) -> AppResult<PostList> {
        let page = query_params.page.unwrap_or(1).max(1);
        let per_page = query_params.per_page.unwrap_or(10).clamp(1, 100);

        let status = query_params
            .status
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        if let Some(value) = status {
            if PostStatus::from_str_opt(value).is_none() {
                return Err(AppError::BadRequest(
                    "status 只能是 draft 或 published".to_string(),
                ));
            }
        }

        let tag = query_params
            .tag
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let keyword = query_params
            .q
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{}%", s));
        let pattern = keyword.as_deref();
        let offset = (page - 1) * per_page;

        // 静态 SQL + query_as!：列类型在编译期由数据库 schema 校验
        let rows = query_as!(
            PostRow,
            r#"
            SELECT p.id, p.title, p.slug, p.excerpt, p.content, p.author, p.status,
                   p.view_count, p.created_at, p.updated_at,
                   COALESCE(GROUP_CONCAT(t.name, ','), '') AS "tags_csv!: String"
            FROM posts p
            LEFT JOIN post_tags pt ON pt.post_id = p.id
            LEFT JOIN tags t ON t.id = pt.tag_id
            WHERE (? IS NULL OR EXISTS (
                SELECT 1 FROM post_tags pt2 JOIN tags t2 ON t2.id = pt2.tag_id
                WHERE pt2.post_id = p.id AND t2.name = ?
            ))
            AND (? IS NULL OR p.status = ?)
            AND (? IS NULL OR (p.title LIKE ? OR p.content LIKE ? OR p.excerpt LIKE ?))
            GROUP BY p.id
            ORDER BY p.created_at DESC, p.id DESC
            LIMIT ? OFFSET ?
            "#,
            tag,
            tag,
            status,
            status,
            pattern,
            pattern,
            pattern,
            pattern,
            per_page,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        let total: i64 = query_scalar!(
            r#"
            SELECT COUNT(*) AS "count!" FROM posts p
            WHERE (? IS NULL OR EXISTS (
                SELECT 1 FROM post_tags pt2 JOIN tags t2 ON t2.id = pt2.tag_id
                WHERE pt2.post_id = p.id AND t2.name = ?
            ))
            AND (? IS NULL OR p.status = ?)
            AND (? IS NULL OR (p.title LIKE ? OR p.content LIKE ? OR p.excerpt LIKE ?))
            "#,
            tag,
            tag,
            status,
            status,
            pattern,
            pattern,
            pattern,
            pattern
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(PostList {
            items: rows.into_iter().map(Self::into_summary).collect(),
            total,
            page,
            per_page,
        })
    }

    async fn fetch_post(&self, id: i64) -> AppResult<Option<Post>> {
        let row = query_as!(
            PostRow,
            r#"
            SELECT p.id, p.title, p.slug, p.excerpt, p.content, p.author, p.status,
                   p.view_count, p.created_at, p.updated_at,
                   COALESCE(GROUP_CONCAT(t.name, ','), '') AS "tags_csv!: String"
            FROM posts p
            LEFT JOIN post_tags pt ON pt.post_id = p.id
            LEFT JOIN tags t ON t.id = pt.tag_id
            WHERE p.id = ? GROUP BY p.id
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(Self::into_post))
    }

    pub async fn get_post(&self, id: i64) -> AppResult<Post> {
        self.fetch_post(id)
            .await?
            .ok_or_else(|| AppError::NotFound("文章不存在".to_string()))
    }

    pub async fn get_post_by_slug(&self, slug: &str) -> AppResult<Post> {
        let row = query_as!(
            PostRow,
            r#"
            SELECT p.id, p.title, p.slug, p.excerpt, p.content, p.author, p.status,
                   p.view_count, p.created_at, p.updated_at,
                   COALESCE(GROUP_CONCAT(t.name, ','), '') AS "tags_csv!: String"
            FROM posts p
            LEFT JOIN post_tags pt ON pt.post_id = p.id
            LEFT JOIN tags t ON t.id = pt.tag_id
            WHERE p.slug = ? GROUP BY p.id
            "#,
            slug
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(Self::into_post)
            .ok_or_else(|| AppError::NotFound("文章不存在".to_string()))
    }

    pub async fn create_post(&self, req: CreatePostRequest) -> AppResult<Post> {
        let title = req.title.trim();
        let content = req.content.trim();
        if title.is_empty() || content.is_empty() {
            return Err(AppError::BadRequest("标题和正文不能为空".to_string()));
        }

        let tags = Self::normalize_tags(req.tags.as_deref().unwrap_or(&[]));
        Self::validate_tags(&tags)?;

        let slug = req
            .slug
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| Self::make_slug(title));
        let excerpt = req.excerpt.unwrap_or_default().trim().to_string();
        let author = req
            .author
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "anonymous".to_string());
        let status = req.status.unwrap_or(PostStatus::Draft).as_str().to_string();
        let now = Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string();

        let mut tx = self.pool.begin().await?;
        let exists: i64 = query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM posts WHERE slug = ?"#, slug)
            .fetch_one(&mut *tx)
            .await?;
        if exists > 0 {
            return Err(AppError::BadRequest(format!("slug 已存在：{}", slug)));
        }
        let result = query!(
            "INSERT INTO posts (title, slug, excerpt, content, author, status, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            title,
            slug,
            excerpt,
            content,
            author,
            status,
            now,
            now
        )
        .execute(&mut *tx)
        .await?;
        let id = result.last_insert_rowid();
        Self::sync_tags(&mut tx, id, &tags).await?;
        tx.commit().await?;

        self.get_post(id).await
    }

    pub async fn update_post(&self, id: i64, req: UpdatePostRequest) -> AppResult<Post> {
        let title = req.title.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        let slug = req.slug.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        let content = req.content.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        let author = req.author.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        let status = req.status.map(|s| s.as_str().to_string());
        let now = Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string();

        let tags: Option<Vec<String>> = req
            .tags
            .map(|tags| -> AppResult<Vec<String>> {
                let tags = Self::normalize_tags(&tags);
                Self::validate_tags(&tags)?;
                Ok(tags)
            })
            .transpose()?;

        let mut tx = self.pool.begin().await?;
        let exists: i64 = query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM posts WHERE id = ?"#, id)
            .fetch_one(&mut *tx)
            .await?;
        if exists == 0 {
            return Err(AppError::NotFound("文章不存在".to_string()));
        }

        // 用 COALESCE 保持 SQL 静态，从而享受 query! 编译期校验
        query!(
            r#"
            UPDATE posts SET
                title = COALESCE(?, title),
                slug = COALESCE(?, slug),
                excerpt = COALESCE(?, excerpt),
                content = COALESCE(?, content),
                author = COALESCE(?, author),
                status = COALESCE(?, status),
                updated_at = ?
            WHERE id = ?
            "#,
            title.as_deref(),
            slug.as_deref(),
            req.excerpt.as_deref(),
            content.as_deref(),
            author.as_deref(),
            status.as_deref(),
            now,
            id
        )
        .execute(&mut *tx)
        .await?;

        if let Some(tags) = tags {
            Self::sync_tags(&mut tx, id, &tags).await?;
        }
        tx.commit().await?;

        self.get_post(id).await
    }

    pub async fn delete_post(&self, id: i64) -> AppResult<()> {
        let result = query!("DELETE FROM posts WHERE id = ?", id)
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("文章不存在".to_string()));
        }
        Ok(())
    }

    pub async fn list_comments(&self, post_id: i64) -> AppResult<Vec<Comment>> {
        let rows = query_as!(
            Comment,
            "SELECT id, post_id, author, content, created_at FROM comments \
             WHERE post_id = ? ORDER BY created_at ASC, id ASC",
            post_id
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn create_comment(&self, post_id: i64, req: CreateCommentRequest) -> AppResult<Comment> {
        let author = req.author.trim();
        let content = req.content.trim();
        if author.is_empty() || content.is_empty() {
            return Err(AppError::BadRequest("评论人和评论内容不能为空".to_string()));
        }
        let exists: i64 = query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM posts WHERE id = ?"#, post_id)
            .fetch_one(&self.pool)
            .await?;
        if exists == 0 {
            return Err(AppError::NotFound("文章不存在".to_string()));
        }
        let created_at = Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string();
        let result = query!(
            "INSERT INTO comments (post_id, author, content, created_at) VALUES (?, ?, ?, ?)",
            post_id,
            author,
            content,
            created_at
        )
        .execute(&self.pool)
        .await?;
        Ok(Comment {
            id: result.last_insert_rowid(),
            post_id,
            author: author.to_string(),
            content: content.to_string(),
            created_at,
        })
    }

    pub async fn delete_comment(&self, id: i64) -> AppResult<()> {
        let result = query!("DELETE FROM comments WHERE id = ?", id)
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("评论不存在".to_string()));
        }
        Ok(())
    }

    pub async fn list_tags(&self) -> AppResult<Vec<TagCount>> {
        let rows = query_as!(
            TagCountRow,
            r#"
            SELECT t.name, COUNT(pt.post_id) AS "count!"
            FROM tags t LEFT JOIN post_tags pt ON pt.tag_id = t.id
            GROUP BY t.id ORDER BY COUNT(pt.post_id) DESC, t.name ASC
            "#
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| TagCount {
                name: row.name,
                count: row.count,
            })
            .collect())
    }

    // ===== 后台管理 =====

    pub async fn admin_stats(&self) -> AppResult<AdminStats> {
        let total_posts: i64 = query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM posts"#)
            .fetch_one(&self.pool)
            .await?;
        let published_posts: i64 = query_scalar!(
            r#"SELECT COUNT(*) AS "count!" FROM posts WHERE status = 'published'"#
        )
        .fetch_one(&self.pool)
        .await?;
        let total_comments: i64 = query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM comments"#)
            .fetch_one(&self.pool)
            .await?;
        let total_tags: i64 = query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM tags"#)
            .fetch_one(&self.pool)
            .await?;
        let total_views: i64 = query_scalar!(
            r#"SELECT COALESCE(SUM(view_count), 0) AS "total!: i64" FROM posts"#
        )
        .fetch_one(&self.pool)
        .await?;

        let recent = query_as!(
            PostRow,
            r#"
            SELECT p.id, p.title, p.slug, p.excerpt, p.content, p.author, p.status,
                   p.view_count, p.created_at, p.updated_at,
                   COALESCE(GROUP_CONCAT(t.name, ','), '') AS "tags_csv!: String"
            FROM posts p
            LEFT JOIN post_tags pt ON pt.post_id = p.id
            LEFT JOIN tags t ON t.id = pt.tag_id
            GROUP BY p.id ORDER BY p.created_at DESC, p.id DESC LIMIT 5
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(AdminStats {
            total_posts,
            published_posts,
            draft_posts: total_posts - published_posts,
            total_comments,
            total_tags,
            total_views,
            recent_posts: recent.into_iter().map(Self::into_summary).collect(),
        })
    }

    pub async fn admin_list_posts(&self, params: ListPostsQuery) -> AppResult<AdminPostList> {
        let page = params.page.unwrap_or(1).max(1);
        let per_page = params.per_page.unwrap_or(10).clamp(1, 100);
        let tag = params.tag.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let status = params
            .status
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        if let Some(value) = status {
            if PostStatus::from_str_opt(value).is_none() {
                return Err(AppError::BadRequest(
                    "status 只能是 draft 或 published".to_string(),
                ));
            }
        }
        let keyword = params
            .q
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{}%", s));
        let pattern = keyword.as_deref();
        let offset = (page - 1) * per_page;

        let rows = query_as!(
            PostRow,
            r#"
            SELECT p.id, p.title, p.slug, p.excerpt, p.content, p.author, p.status,
                   p.view_count, p.created_at, p.updated_at,
                   COALESCE(GROUP_CONCAT(t.name, ','), '') AS "tags_csv!: String"
            FROM posts p
            LEFT JOIN post_tags pt ON pt.post_id = p.id
            LEFT JOIN tags t ON t.id = pt.tag_id
            WHERE (? IS NULL OR EXISTS (
                SELECT 1 FROM post_tags pt2 JOIN tags t2 ON t2.id = pt2.tag_id
                WHERE pt2.post_id = p.id AND t2.name = ?
            ))
            AND (? IS NULL OR p.status = ?)
            AND (? IS NULL OR (p.title LIKE ? OR p.content LIKE ? OR p.excerpt LIKE ?))
            GROUP BY p.id ORDER BY p.created_at DESC, p.id DESC
            LIMIT ? OFFSET ?
            "#,
            tag,
            tag,
            status,
            status,
            pattern,
            pattern,
            pattern,
            pattern,
            per_page,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        let total: i64 = query_scalar!(
            r#"
            SELECT COUNT(*) AS "count!" FROM posts p
            WHERE (? IS NULL OR EXISTS (
                SELECT 1 FROM post_tags pt2 JOIN tags t2 ON t2.id = pt2.tag_id
                WHERE pt2.post_id = p.id AND t2.name = ?
            ))
            AND (? IS NULL OR p.status = ?)
            AND (? IS NULL OR (p.title LIKE ? OR p.content LIKE ? OR p.excerpt LIKE ?))
            "#,
            tag,
            tag,
            status,
            status,
            pattern,
            pattern,
            pattern,
            pattern
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(AdminPostList {
            items: rows.into_iter().map(Self::into_post).collect(),
            total,
            page,
            per_page,
        })
    }

    pub async fn batch_delete_posts(&self, req: IdsRequest) -> AppResult<BatchResult> {
        let mut tx = self.pool.begin().await?;
        let mut affected = 0u64;
        for id in req.ids {
            affected += query!("DELETE FROM posts WHERE id = ?", id)
                .execute(&mut *tx)
                .await?
                .rows_affected();
        }
        tx.commit().await?;
        Ok(BatchResult { affected })
    }

    pub async fn batch_set_post_status(
        &self,
        req: BatchStatusRequest,
    ) -> AppResult<BatchResult> {
        let status = req.status.as_str();
        let now = Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string();
        let mut tx = self.pool.begin().await?;
        let mut affected = 0u64;
        for id in req.ids {
            affected += query!(
                "UPDATE posts SET status = ?, updated_at = ? WHERE id = ?",
                status,
                now,
                id
            )
            .execute(&mut *tx)
            .await?
            .rows_affected();
        }
        tx.commit().await?;
        Ok(BatchResult { affected })
    }

    pub async fn admin_list_comments(
        &self,
        page: i64,
        per_page: i64,
    ) -> AppResult<AdminCommentList> {
        let page = page.max(1);
        let per_page = per_page.clamp(1, 100);
        let offset = (page - 1) * per_page;
        let items = query_as!(
            Comment,
            "SELECT id, post_id, author, content, created_at FROM comments \
             ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?",
            per_page,
            offset
        )
        .fetch_all(&self.pool)
        .await?;
        let total: i64 = query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM comments"#)
            .fetch_one(&self.pool)
            .await?;
        Ok(AdminCommentList {
            items,
            total,
            page,
            per_page,
        })
    }

    async fn tag_item(&self, id: i64) -> AppResult<TagItem> {
        let row = query_as!(
            TagItemRow,
            r#"
            SELECT t.id, t.name, COUNT(pt.post_id) AS "count!"
            FROM tags t LEFT JOIN post_tags pt ON pt.tag_id = t.id
            WHERE t.id = ? GROUP BY t.id
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(|row| TagItem {
            id: row.id,
            name: row.name,
            count: row.count,
        })
        .ok_or_else(|| AppError::NotFound("标签不存在".to_string()))
    }

    pub async fn admin_list_tags(&self) -> AppResult<Vec<TagItem>> {
        let rows = query_as!(
            TagItemRow,
            r#"
            SELECT t.id, t.name, COUNT(pt.post_id) AS "count!"
            FROM tags t LEFT JOIN post_tags pt ON pt.tag_id = t.id
            GROUP BY t.id ORDER BY COUNT(pt.post_id) DESC, t.name ASC
            "#
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| TagItem {
                id: row.id,
                name: row.name,
                count: row.count,
            })
            .collect())
    }

    pub async fn create_tag(&self, req: TagMutationRequest) -> AppResult<TagItem> {
        let name = req.name.trim();
        if name.is_empty() || name.contains(',') {
            return Err(AppError::BadRequest(
                "标签名不能为空，也不能包含逗号".to_string(),
            ));
        }
        let exists: i64 =
            query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM tags WHERE name = ?"#, name)
                .fetch_one(&self.pool)
                .await?;
        if exists > 0 {
            return Err(AppError::BadRequest(format!("标签已存在：{}", name)));
        }
        let result = query!("INSERT INTO tags (name) VALUES (?)", name)
            .execute(&self.pool)
            .await?;
        self.tag_item(result.last_insert_rowid()).await
    }

    pub async fn rename_tag(&self, id: i64, req: TagMutationRequest) -> AppResult<TagItem> {
        let name = req.name.trim();
        if name.is_empty() || name.contains(',') {
            return Err(AppError::BadRequest(
                "标签名不能为空，也不能包含逗号".to_string(),
            ));
        }
        let exists: i64 =
            query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM tags WHERE name = ?"#, name)
                .fetch_one(&self.pool)
                .await?;
        if exists > 0 {
            return Err(AppError::BadRequest(format!("标签已存在：{}", name)));
        }
        let result = query!("UPDATE tags SET name = ? WHERE id = ?", name, id)
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("标签不存在".to_string()));
        }
        self.tag_item(id).await
    }

    pub async fn delete_tag(&self, id: i64) -> AppResult<()> {
        let result = query!("DELETE FROM tags WHERE id = ?", id)
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("标签不存在".to_string()));
        }
        Ok(())
    }
}

/// demo 文章数据（按索引往前排时间）
fn demo_posts() -> Vec<CreatePostRequest> {
    vec![
        CreatePostRequest {
            title: "用 Rust 写一个博客后端".into(),
            slug: Some("rust-blog-backend".into()),
            excerpt: Some("从零搭建一个带 Swagger 文档的 REST API。".into()),
            content: r#"Axum 负责路由，SQLite 负责持久化，sqlx 负责类型安全的查询。整个后端的骨架只有这几样东西，剩下的都是把边界情况想清楚。

## 路由：公开面与管理面分开

公开接口挂在 `/api` 下，后台管理接口通过 `nest` 挂到 `/api/admin`，各自一个 Router，状态用 `with_state` 统一注入。提取器的顺序要记牢：消耗请求体的 `Json` 必须放在最后一个参数。

```rust
// main.rs — 公开面 + 管理面
let admin_router = Router::new()
    .route("/login", post(login))
    .route("/stats", get(stats));
let app = Router::new()
    .route("/api/posts", get(list_posts).post(create_post))
    .nest("/api/admin", admin_router)
    .with_state(db);
```

## 错误：让前端只处理一种结构

定义 `AppError` 枚举，用 `thiserror` 生成错误信息，再实现 `IntoResponse` 统一映射成 HTTP 状态码和 JSON body。`code` 字段给机器判断，`message` 给人看，前端只需要处理一种结构。

```http
HTTP/1.1 404 Not Found
Content-Type: application/json

{"code":"NOT_FOUND","message":"文章不存在"}
```

## 文档：代码即文档

所有接口都用 `utoipa` 的 derive 宏声明，改完代码文档自动更新。打开 `/swagger-ui` 就能看到全部接口；后台接口需要先调用 `/api/admin/login` 拿到令牌，再在请求头里带上 `X-Admin-Token`。"#.into(),
            author: Some("Rustacean".into()),
            tags: Some(vec!["Rust".into(), "Axum".into(), "sqlx".into()]),
            status: Some(PostStatus::Published),
        },
        CreatePostRequest {
            title: "Swagger 文档一览尽收".into(),
            slug: Some("swagger-overview".into()),
            excerpt: Some("打开 /swagger-ui 就能看到全部接口。".into()),
            content: "所有接口都通过 #[utoipa::path] 声明，代码即文档，改完代码文档自动更新。\n\n\
                      管理端接口通过 Modify 注入 ApiKey 安全方案，点右上角 Authorize 填入 \
                      X-Admin-Token 就能直接在页面上调试。".into(),
            author: Some("Doc Lover".into()),
            tags: Some(vec!["Swagger".into(), "OpenAPI".into(), "文档".into()]),
            status: Some(PostStatus::Published),
        },
        CreatePostRequest {
            title: "sqlx 的编译期 SQL 校验到底香在哪里".into(),
            slug: Some("sqlx-compile-time-checks".into()),
            excerpt: Some("把数据库错误挡在运行之前。".into()),
            content: "query_as! 会把 SQL 里的列名和类型对着真实 schema 校验一遍，\
                      字段写错、类型对不上，编译期直接报错。\n\n\
                      动态筛选可以用 `? IS NULL OR ...` 写成静态 SQL，局部更新用 \
                      COALESCE(?, column)，这样既能保持编译期校验，又不用拼字符串。".into(),
            author: Some("Rustacean".into()),
            tags: Some(vec!["sqlx".into(), "Rust".into(), "数据库".into()]),
            status: Some(PostStatus::Published),
        },
        CreatePostRequest {
            title: "Axum 路由设计的几个小技巧".into(),
            slug: Some("axum-router-design".into()),
            excerpt: Some("nest、with_state 和方法路由怎么组织更清楚。".into()),
            content: "把公开接口和管理接口拆成两个 Router，再用 nest 挂到不同前缀下，\
                      状态通过 with_state 统一注入，处理器就不用重复传参。\n\n\
                      提取器的顺序也有讲究：消耗请求体的 Json 必须放在最后一个参数。".into(),
            author: Some("后端小陈".into()),
            tags: Some(vec!["Axum".into(), "Rust".into(), "Web".into()]),
            status: Some(PostStatus::Published),
        },
        CreatePostRequest {
            title: "SQLite 放到生产环境够用吗".into(),
            slug: Some("sqlite-in-production".into()),
            excerpt: Some("小型博客的务实选择。".into()),
            content: "SQLite 不需要独立服务，bundled 编译进二进制，部署就是一个文件。\n\n\
                      对读多写少的博客场景完全够用；真要上高并发，再换 PostgreSQL 也不迟，\
                      因为 sqlx 的异步接口换数据库成本很低。".into(),
            author: Some("老王".into()),
            tags: Some(vec!["SQLite".into(), "数据库".into(), "运维".into()]),
            status: Some(PostStatus::Published),
        },
        CreatePostRequest {
            title: "统一错误响应怎么设计".into(),
            slug: Some("api-error-handling".into()),
            excerpt: Some("让前端不用猜后端到底返回了什么。".into()),
            content: "定义 AppError 枚举，用 thiserror 生成错误信息，再实现 IntoResponse \
                      统一映射成 HTTP 状态码和 JSON body。\n\n\
                      code 字段给机器判断，message 给人看，前端只需要处理一种结构。".into(),
            author: Some("Alice".into()),
            tags: Some(vec!["API".into(), "后端".into(), "最佳实践".into()]),
            status: Some(PostStatus::Published),
        },
        CreatePostRequest {
            title: "utoipa 从入门到把文档写好看".into(),
            slug: Some("utoipa-openapi".into()),
            excerpt: Some("derive 宏生成 OpenAPI 的完整流程。".into()),
            content: "ToSchema 标注数据结构，IntoParams 标注查询参数，\
                      utoipa::path 标注每个接口，最后用 OpenApi derive 汇总。\n\n\
                      安全方案不在 derive 里声明，而是实现一个 Modify 在运行时塞进 components。".into(),
            author: Some("Doc Lover".into()),
            tags: Some(vec!["OpenAPI".into(), "Rust".into(), "文档".into()]),
            status: Some(PostStatus::Published),
        },
        CreatePostRequest {
            title: "Tokio 异步编程入门笔记".into(),
            slug: Some("tokio-async-intro".into()),
            excerpt: Some("async/await 背后到底发生了什么。".into()),
            content: "Future 是惰性求值的，只有被 poll 才会往下走；\
                      tokio 的运行时负责在 reactor 上调度这些任务。\n\n\
                      写业务时最常踩的坑是在 async 函数里做阻塞 IO，\
                      这也是我们坚持用 sqlx 而不是同步数据库驱动的原因之一。".into(),
            author: Some("Eve".into()),
            tags: Some(vec!["Tokio".into(), "异步".into(), "Rust".into()]),
            status: Some(PostStatus::Published),
        },
        CreatePostRequest {
            title: "批量接口的幂等性实践".into(),
            slug: Some("batch-operations".into()),
            excerpt: Some("批量删除和批量改状态要注意什么。".into()),
            content: "批量接口建议返回 affected 数量，而不是简单返回成功。\n\n\
                      多个写操作放在同一个事务里，中途失败整体回滚，\
                      重复调用也不会产生额外副作用。".into(),
            author: Some("后端小陈".into()),
            tags: Some(vec!["API".into(), "后端".into(), "效率".into()]),
            status: Some(PostStatus::Published),
        },
        CreatePostRequest {
            title: "草稿：聊聊缓存失效策略".into(),
            slug: Some("draft-cache-strategy".into()),
            excerpt: Some("还没写完，先占个坑。".into()),
            content: "想写写本地缓存和分布式缓存的失效策略，\
                      特别是写穿、穿透、雪崩这几个场景。等整理完再发。".into(),
            author: Some("老王".into()),
            tags: Some(vec!["缓存".into(), "架构".into()]),
            status: Some(PostStatus::Draft),
        },
        CreatePostRequest {
            title: "草稿：博客暗色主题设计".into(),
            slug: Some("draft-dark-mode".into()),
            excerpt: None,
            content: "收集一些暗色主题的配色方案，打算给前台加个切换按钮。".into(),
            author: Some("Alice".into()),
            tags: Some(vec!["前端".into(), "UI".into()]),
            status: Some(PostStatus::Draft),
        },
        CreatePostRequest {
            title: "为什么我坚持写技术博客".into(),
            slug: Some("writing-tech-blogs".into()),
            excerpt: Some("把踩过的坑写下来，下次就不用再踩一遍。".into()),
            content: "写博客最大的收益不是给别人看，而是逼自己把模糊的理解讲清楚。\n\n\
                      一个讲不明白的概念，通常说明自己还没真懂。".into(),
            author: Some("小明".into()),
            tags: Some(vec!["写作".into(), "随笔".into()]),
            status: Some(PostStatus::Published),
        },
        CreatePostRequest {
            title: "一篇还没写完的草稿".into(),
            slug: Some("post-195713".into()),
            excerpt: None,
            content: "这里是草稿内容，稍后补充。".into(),
            author: Some("anonymous".into()),
            tags: Some(vec!["随笔".into()]),
            status: Some(PostStatus::Draft),
        },
    ]
}

/// (文章 slug, 评论人, 内容, 距今天数)
fn demo_comments() -> Vec<(&'static str, &'static str, &'static str, i64)> {
    vec![
        ("rust-blog-backend", "小明", "讲得很清楚，收藏了！", 16),
        ("rust-blog-backend", "Alice", "sqlx 的编译期校验确实香", 14),
        ("rust-blog-backend", "读者小明", "写得很清楚，收藏了。", 1),
        ("swagger-overview", "Bob", "Authorize 按钮太方便了，不用手动拼请求头", 12),
        ("sqlx-compile-time-checks", "小张", "请问离线模式要怎么配置？", 10),
        ("axum-router-design", "Carol", "nest 的写法很实用，已用在自己的项目里", 8),
        ("api-error-handling", "Dave", "统一错误响应真的很重要，前端会感谢你的", 6),
        ("tokio-async-intro", "Eve", "期待更多异步相关的文章", 4),
    ]
}
