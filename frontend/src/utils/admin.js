import { inject } from 'vue'

/**
 * Shared helpers for the CRATE admin console.
 * Only pure formatting / payload helpers live here — no API calls.
 */

export const ADMIN_SESSION = Symbol('crate-admin-session')

/** Session provided by AdminView: { token, notify, handleAuthError, logout }. */
export function useAdminSession() {
  return inject(ADMIN_SESSION, null)
}

export const POST_STATUS = {
  DRAFT: 'draft',
  PUBLISHED: 'published',
}

export const STATUS_FILTERS = [
  { value: '', label: 'ALL', cn: '全部' },
  { value: 'published', label: 'PUBLISHED', cn: '已发布' },
  { value: 'draft', label: 'DRAFT', cn: '草稿' },
]

export const PER_PAGE_OPTIONS = [10, 20]

export function isUnauthorized(error) {
  return Boolean(error) && (error.status === 401 || error.code === 'UNAUTHORIZED')
}

/**
 * Prefer the backend's own message. Only raw SQLite constraint errors (which
 * the backend does not pre-check for post slug updates) are translated.
 */
export function errorText(error, fallback = '操作失败，请稍后重试。') {
  const raw = String(error?.message || '').trim()
  if (!raw) return fallback
  if (/UNIQUE constraint failed:\s*posts\.slug/i.test(raw)) {
    return 'slug 已存在，请更换一个后重试。'
  }
  if (/UNIQUE constraint failed:\s*tags\.name/i.test(raw)) {
    return '标签名已存在，请更换后重试。'
  }
  return raw
}

/**
 * "Rust, Axum, sqlx" → ['Rust', 'Axum', 'sqlx']
 * Trims each tag, drops empty chunks and removes exact duplicates
 * (matching how the backend normalises tags).
 */
export function parseTags(input) {
  const seen = new Set()
  const tags = []
  for (const chunk of String(input ?? '').split(/[,，]/)) {
    const name = chunk.trim()
    if (!name || seen.has(name)) continue
    seen.add(name)
    tags.push(name)
  }
  return tags
}

/** Form state for the post editor; blank defaults for a new post. */
export function postToForm(post) {
  if (!post) {
    return {
      title: '',
      slug: '',
      excerpt: '',
      content: '',
      author: '',
      tags: '',
      status: POST_STATUS.DRAFT,
    }
  }
  return {
    title: post.title || '',
    slug: post.slug || '',
    excerpt: post.excerpt || '',
    content: post.content || '',
    author: post.author || '',
    tags: Array.isArray(post.tags) ? post.tags.join(', ') : '',
    status: post.status === POST_STATUS.PUBLISHED ? POST_STATUS.PUBLISHED : POST_STATUS.DRAFT,
  }
}

/** Client-side required-field validation shared by the editor. */
export function validatePostForm(form) {
  const errors = {}
  if (!String(form?.title ?? '').trim()) errors.title = '请填写文章标题（必填）。'
  if (!String(form?.content ?? '').trim()) errors.content = '请填写文章正文（必填）。'
  return errors
}

/**
 * Build a payload that is safe for both createPost and updatePost:
 * - title / content are trimmed and required (guarded by the editor),
 * - empty tags are dropped, tags are always an array,
 * - empty excerpt is sent as '' so it can be cleared on update,
 * - empty author falls back to "anonymous" (the backend default),
 * - empty slug is omitted entirely (auto-generated on create, never overwrites
 *   an existing slug on update).
 */
export function buildPostPayload(form) {
  const payload = {
    title: String(form?.title ?? '').trim(),
    excerpt: String(form?.excerpt ?? '').trim(),
    content: String(form?.content ?? '').trim(),
    author: String(form?.author ?? '').trim() || 'anonymous',
    tags: parseTags(form?.tags),
    status: form?.status === POST_STATUS.PUBLISHED ? POST_STATUS.PUBLISHED : POST_STATUS.DRAFT,
  }
  const slug = String(form?.slug ?? '').trim()
  if (slug) payload.slug = slug
  return payload
}

/** 1 → 001, used for record ids in the archive UI. */
export function padId(value) {
  return String(Math.max(0, Number(value) || 0)).padStart(3, '0')
}

/** Collapse whitespace and clip a string for confirm() dialogs. */
export function previewText(text, max = 60) {
  const clean = String(text ?? '').replace(/\s+/g, ' ').trim()
  if (clean.length <= max) return clean
  return `${clean.slice(0, max).trimEnd()}…`
}
