import { computed, reactive } from 'vue'
import { api } from '../api/client'

const FEATURED_TAG_ORDER = ['Rust', 'Axum', 'sqlx', 'OpenAPI', '数据库', 'API', '随笔']

/**
 * The backend orders by created_at DESC, id DESC. Two demo posts share the
 * same timestamp and the archive design leads with the older id, so keep the
 * public reading order deterministic with an id ASC tie-breaker.
 */
function sortPosts(items) {
  return [...items].sort(
    (a, b) =>
      String(b.created_at).localeCompare(String(a.created_at)) || Number(a.id) - Number(b.id),
  )
}

export const blogState = reactive({
  ready: false,
  loading: false,
  error: null,
  posts: [],
  published: [],
  tags: [],
  comments: {},
  updatedAt: '',
})

let loadPromise = null

async function doLoad() {
  blogState.loading = true
  blogState.error = null
  try {
    const [all, published, tags] = await Promise.all([
      api.listPosts({ per_page: 100 }),
      api.listPosts({ status: 'published', per_page: 100 }),
      api.listTags(),
    ])

    // The public API exposes comment lists per post only. For this small blog we
    // gather them once so the archive/home counters (8 comments) stay accurate.
    const commentLists = await Promise.allSettled(
      all.items.map((post) => api.listComments(post.id)),
    )
    const comments = {}
    all.items.forEach((post, index) => {
      const result = commentLists[index]
      comments[post.id] = result.status === 'fulfilled' ? result.value : []
    })

    blogState.posts = sortPosts(all.items)
    blogState.published = sortPosts(published.items)
    blogState.tags = tags
    blogState.comments = comments
    blogState.updatedAt = blogState.posts.reduce(
      (latest, post) => (post.updated_at > latest ? post.updated_at : latest),
      '',
    )
    blogState.ready = true
    return blogState
  } catch (error) {
    blogState.error = error
    throw error
  } finally {
    blogState.loading = false
  }
}

/** Load and cache the shared blog dataset. */
export async function loadBlog({ force = false } = {}) {
  if (!force && blogState.ready) return blogState
  if (loadPromise) return loadPromise
  loadPromise = doLoad().finally(() => {
    loadPromise = null
  })
  return loadPromise
}

export const blogStats = computed(() => {
  const totalEntries = blogState.posts.length
  const publishedCount = blogState.published.length
  const draftCount = blogState.posts.filter((post) => post.status === 'draft').length
  const totalComments = Object.values(blogState.comments).reduce(
    (sum, list) => sum + list.length,
    0,
  )
  const authors = new Set(blogState.posts.map((post) => post.author).filter(Boolean))
  return {
    totalEntries,
    publishedCount,
    draftCount,
    totalComments,
    totalTags: blogState.tags.length,
    totalAuthors: authors.size,
  }
})

export const featuredTags = computed(() => {
  const ranked = [...blogState.tags]
    .filter((tag) => tag.count > 0)
    .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name, 'zh-CN'))
  const ordered = []
  for (const name of FEATURED_TAG_ORDER) {
    const found = ranked.find((tag) => tag.name === name)
    if (found) ordered.push(found)
  }
  for (const tag of ranked) {
    if (ordered.length >= 6) break
    if (!ordered.some((item) => item.name === tag.name)) ordered.push(tag)
  }
  return ordered.slice(0, FEATURED_TAG_ORDER.length)
})

export const authors = computed(() => {
  const counts = new Map()
  for (const post of blogState.posts) {
    if (!post.author) continue
    counts.set(post.author, (counts.get(post.author) || 0) + 1)
  }
  return [...counts.entries()]
    .map(([name, count]) => ({ name, count }))
    .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name, 'zh-CN'))
})

export function commentCount(postId) {
  return blogState.comments[postId]?.length || 0
}

export function commentsFor(postId) {
  return blogState.comments[postId] || []
}

export function syncPostComments(postId, comments) {
  blogState.comments = { ...blogState.comments, [postId]: comments }
}

/** Published posts, newest first. */
export function findPublishedIndex(slug) {
  return blogState.published.findIndex((post) => post.slug === slug)
}
