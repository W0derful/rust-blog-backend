<script setup>
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'

import CommentSection from '../components/CommentSection.vue'
import { api } from '../api/client'
import { blogState, loadBlog, syncPostComments } from '../stores/blog'
import {
  formatDateTime,
  pad2,
  pad3,
  readingTime,
  upper,
} from '../utils/format'
import { renderMarkdown } from '../utils/markdown'

const route = useRoute()

const slug = computed(() => String(route.params.slug || ''))
const post = ref(null)
const comments = ref([])
const commentsCount = ref(0)
const loading = ref(true)
const error = ref('')
const notFound = ref(false)
const activeToc = ref('')

let observer = null

const bodySource = computed(() => {
  const content = post.value?.content?.trim()
  if (content) return content
  return post.value?.excerpt?.trim() || ''
})

const rendered = computed(() => renderMarkdown(bodySource.value))

const toc = computed(() => {
  if (!post.value) return []
  if (rendered.value.headings.length) return rendered.value.headings
  return [
    { id: 'article-body', text: '正文', depth: 2 },
    { id: 'comments', text: '评论', depth: 2 },
  ]
})

const readingMinutes = computed(() => readingTime(bodySource.value))

const publishedIndex = computed(() => {
  if (!post.value) return -1
  return blogState.published.findIndex(
    (item) => item.slug === post.value.slug || item.id === post.value.id,
  )
})

const prevPost = computed(() =>
  publishedIndex.value > 0 ? blogState.published[publishedIndex.value - 1] : null,
)
const nextPost = computed(() =>
  publishedIndex.value >= 0 && publishedIndex.value < blogState.published.length - 1
    ? blogState.published[publishedIndex.value + 1]
    : null,
)

const entryLabel = computed(() => `#${pad3(post.value?.id)}`)
const statusLabel = computed(() => upper(post.value?.status || ''))

function teardownObserver() {
  observer?.disconnect()
  observer = null
}

function setupObserver() {
  teardownObserver()
  if (typeof IntersectionObserver === 'undefined') return
  const elements = toc.value
    .map((item) => document.getElementById(item.id))
    .filter(Boolean)
  if (!elements.length) return
  observer = new IntersectionObserver(
    (entries) => {
      const visible = entries
        .filter((entry) => entry.isIntersecting)
        .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top)
      if (visible[0]) activeToc.value = visible[0].target.id
    },
    { rootMargin: '-96px 0px -62% 0px', threshold: 0 },
  )
  elements.forEach((element) => observer.observe(element))
}

function scrollTo(id) {
  activeToc.value = id
  const element = document.getElementById(id)
  if (!element) return
  element.scrollIntoView({ behavior: 'smooth', block: 'start' })
}

function onCommentsCount(count) {
  commentsCount.value = count
}

async function fetchArticle() {
  teardownObserver()
  loading.value = true
  error.value = ''
  notFound.value = false
  post.value = null
  comments.value = []
  commentsCount.value = 0

  try {
    const postData = await api.getPostBySlug(slug.value)
    post.value = postData
    document.title = `${postData.title} — CRATE`

    const [commentList] = await Promise.all([
      api.listComments(postData.id).catch(() => []),
      loadBlog().catch(() => null),
    ])
    comments.value = Array.isArray(commentList) ? commentList : []
    commentsCount.value = comments.value.length
    syncPostComments(postData.id, comments.value)
  } catch (err) {
    if (err?.status === 404) {
      notFound.value = true
      document.title = 'ENTRY NOT FOUND — CRATE'
    } else {
      error.value = err?.message || '文章加载失败，请稍后再试。'
      document.title = 'LOAD FAILED — CRATE'
    }
  } finally {
    loading.value = false
  }

  if (post.value) {
    await nextTick()
    activeToc.value = toc.value[0]?.id || ''
    setupObserver()
  }
}

onMounted(fetchArticle)
onBeforeUnmount(teardownObserver)
</script>

<template>
  <main class="article-page">
    <div class="container">
      <!-- LOADING -->
      <div v-if="loading" class="loading-block article-loading">
        <span class="spinner" aria-hidden="true"></span>
        <span>LOADING ENTRY</span>
      </div>

      <!-- NOT FOUND -->
      <div v-else-if="notFound" class="article-state">
        <div class="article-crumbs">
          <nav class="crumbs" aria-label="面包屑">
            <RouterLink class="crumbs__link" to="/">INDEX</RouterLink>
            <span class="crumbs__sep">/</span>
            <span class="crumbs__current">ENTRY NOT FOUND</span>
          </nav>
          <span class="label label--faint">ERROR / 404</span>
        </div>
        <h1 class="state-title">ENTRY<br />NOT FOUND</h1>
        <p class="state-text">
          没有找到 slug 为 <code>{{ slug }}</code> 的档案。它可能已被删除，或者还没有发布。
        </p>
        <div class="state-actions">
          <RouterLink class="btn" to="/">← BACK TO INDEX</RouterLink>
          <RouterLink class="btn btn--ghost" to="/archive">查看 ARCHIVE</RouterLink>
        </div>
      </div>

      <!-- ERROR -->
      <div v-else-if="error" class="article-state">
        <div class="article-crumbs">
          <nav class="crumbs" aria-label="面包屑">
            <RouterLink class="crumbs__link" to="/">INDEX</RouterLink>
            <span class="crumbs__sep">/</span>
            <span class="crumbs__current">LOAD FAILED</span>
          </nav>
          <span class="label label--faint">ERROR / CONNECTION</span>
        </div>
        <h1 class="state-title">SIGNAL<br />LOST</h1>
        <p class="state-text">{{ error }}</p>
        <div class="state-actions">
          <button type="button" class="btn" @click="fetchArticle">RETRY / 重试</button>
          <RouterLink class="btn btn--ghost" to="/">← BACK TO INDEX</RouterLink>
        </div>
      </div>

      <!-- ARTICLE -->
      <template v-else-if="post">
        <div class="article-crumbs">
          <nav class="crumbs" aria-label="面包屑">
            <RouterLink class="crumbs__link" to="/">INDEX</RouterLink>
            <span class="crumbs__sep">/</span>
            <RouterLink class="crumbs__link" to="/archive">POSTS</RouterLink>
            <span class="crumbs__sep">/</span>
            <span class="crumbs__current">{{ upper(post.slug) }}</span>
          </nav>
          <div class="article-status">
            <span class="label label--faint">STATUS</span>
            <span
              class="status"
              :class="post.status === 'published' ? 'status--published' : 'status--draft'"
            >
              {{ statusLabel }}
            </span>
          </div>
        </div>

        <header class="article-head">
          <h1 id="article-title" class="article-title">{{ post.title }}</h1>
          <p v-if="post.excerpt" class="article-excerpt">{{ post.excerpt }}</p>
        </header>

        <dl class="article-meta">
          <div class="article-meta__cell">
            <dt>AUTHOR</dt>
            <dd>{{ post.author || 'ANONYMOUS' }}</dd>
          </div>
          <div class="article-meta__cell">
            <dt>PUBLISHED</dt>
            <dd>{{ formatDateTime(post.created_at) }}</dd>
          </div>
          <div class="article-meta__cell">
            <dt>COMMENTS</dt>
            <dd>{{ pad2(commentsCount) }}</dd>
          </div>
          <div class="article-meta__cell">
            <dt>TAGS</dt>
            <dd class="article-meta__tags">
              <template v-for="(tag, index) in post.tags" :key="tag">
                <RouterLink :to="{ path: '/', query: { tag } }" class="article-meta__tag">
                  {{ tag }}
                </RouterLink>
                <span v-if="index < post.tags.length - 1" class="article-meta__dot" aria-hidden="true">·</span>
              </template>
              <span v-if="!post.tags.length">—</span>
            </dd>
          </div>
          <div class="article-meta__cell">
            <dt>ENTRY / SLUG</dt>
            <dd class="article-meta__slug">{{ entryLabel }} — {{ post.slug }}</dd>
          </div>
        </dl>

        <div class="article-layout">
          <article class="article-main" aria-labelledby="article-title">
            <div v-if="post.status === 'draft'" class="notice draft-note">
              <div>
                <strong>DRAFT / 草稿</strong>
                <p>这篇档案还没有公开发布，目前仅能通过直链预览。发布后才会进入公开索引。</p>
              </div>
            </div>

            <div
              v-if="bodySource"
              id="article-body"
              class="article-body"
              v-html="rendered.html"
            ></div>
            <div v-else class="empty-state">
              <p class="empty-state__title">EMPTY BODY</p>
              <p class="empty-state__text">这篇档案还没有正文内容。</p>
            </div>

            <div v-if="bodySource" class="article-end" aria-hidden="true">
              <span>END OF ENTRY</span>
              <span>{{ pad2(readingMinutes) }} MIN READ</span>
            </div>

            <CommentSection
              :post-id="post.id"
              :initial-comments="comments"
              @update:count="onCommentsCount"
            />

            <nav
              v-if="prevPost || nextPost"
              class="entry-nav"
              aria-label="相邻档案"
            >
              <RouterLink
                v-if="prevPost"
                class="entry-nav__item entry-nav__item--prev"
                :to="{ name: 'article', params: { slug: prevPost.slug } }"
              >
                <span class="label">
                  <span aria-hidden="true">←</span> PREVIOUS ENTRY
                </span>
                <span class="entry-nav__title">{{ prevPost.title }}</span>
              </RouterLink>

              <RouterLink
                v-if="nextPost"
                class="entry-nav__item entry-nav__item--next"
                :to="{ name: 'article', params: { slug: nextPost.slug } }"
              >
                <span class="label">NEXT ENTRY</span>
                <span class="entry-nav__title">{{ nextPost.title }}</span>
                <span class="entry-nav__cta">READ <span aria-hidden="true">→</span></span>
              </RouterLink>
            </nav>
          </article>

          <aside class="article-side" aria-label="文章侧栏">
            <!-- TOC -->
            <section class="side-block">
              <div class="side-head">
                <h2 class="side-head__title">CONTENTS <em>/</em> <span>目录</span></h2>
                <span class="side-head__meta">{{ pad2(toc.length) }}</span>
              </div>
              <div class="toc">
                <button
                  v-for="(item, index) in toc"
                  :key="item.id"
                  type="button"
                  class="toc__item"
                  :class="{
                    'is-active': activeToc === item.id,
                    'toc__item--sub': item.depth === 3,
                  }"
                  @click="scrollTo(item.id)"
                >
                  <span class="toc__num">{{ pad2(index + 1) }}</span>
                  <span class="toc__text">{{ item.text }}</span>
                </button>
              </div>
            </section>

            <!-- META -->
            <section class="side-block">
              <div class="side-head">
                <h2 class="side-head__title">META <em>/</em> <span>元数据</span></h2>
                <span class="side-head__meta">SQLITE</span>
              </div>
              <dl class="meta-table">
                <div>
                  <dt>ENTRY ID</dt>
                  <dd>{{ entryLabel }}</dd>
                </div>
                <div>
                  <dt>SLUG</dt>
                  <dd>{{ post.slug }}</dd>
                </div>
                <div>
                  <dt>STATUS</dt>
                  <dd :class="{ 'is-published': post.status === 'published' }">{{ statusLabel }}</dd>
                </div>
                <div>
                  <dt>AUTHOR</dt>
                  <dd>{{ post.author || 'ANONYMOUS' }}</dd>
                </div>
                <div>
                  <dt>CREATED</dt>
                  <dd>{{ formatDateTime(post.created_at) }}</dd>
                </div>
                <div>
                  <dt>UPDATED</dt>
                  <dd>{{ formatDateTime(post.updated_at) }}</dd>
                </div>
                <div>
                  <dt>COMMENTS</dt>
                  <dd>{{ pad2(commentsCount) }}</dd>
                </div>
              </dl>
            </section>

            <!-- TAGS -->
            <section class="side-block">
              <div class="side-head">
                <h2 class="side-head__title">TAGS <em>/</em> <span>标签</span></h2>
                <span class="side-head__meta">{{ pad2(post.tags.length) }}</span>
              </div>
              <div class="article-tags">
                <RouterLink
                  v-for="tag in post.tags"
                  :key="tag"
                  class="chip"
                  :to="{ path: '/', query: { tag } }"
                >
                  {{ tag }}
                </RouterLink>
                <span v-if="!post.tags.length" class="label label--faint">—</span>
              </div>
            </section>

            <!-- ENDPOINTS -->
            <section class="side-block">
              <div class="side-head">
                <h2 class="side-head__title">ENDPOINTS <em>/</em> <span>接口</span></h2>
                <span class="side-head__meta">03</span>
              </div>
              <div class="endpoints">
                <a
                  class="endpoint"
                  :href="`/api/posts/slug/${post.slug}`"
                  target="_blank"
                  rel="noreferrer"
                >
                  <span class="endpoint__method">GET</span>
                  <span class="endpoint__path">/api/posts/slug/{{ post.slug }}</span>
                </a>
                <a
                  class="endpoint"
                  :href="`/api/posts/${post.id}/comments`"
                  target="_blank"
                  rel="noreferrer"
                >
                  <span class="endpoint__method">GET</span>
                  <span class="endpoint__path">/api/posts/{{ post.id }}/comments</span>
                </a>
                <div class="endpoint">
                  <span class="endpoint__method endpoint__method--post">POST</span>
                  <span class="endpoint__path">/api/posts/{{ post.id }}/comments</span>
                </div>
              </div>
              <a class="side-swagger" href="/swagger-ui/" target="_blank" rel="noreferrer">
                OPEN SWAGGER <span aria-hidden="true">↗</span>
              </a>
            </section>
          </aside>
        </div>
      </template>
    </div>
  </main>
</template>

<style scoped>
.article-page {
  position: relative;
  z-index: 1;
  padding: clamp(14px, 1.4vw, 20px) 0 clamp(26px, 4vw, 52px);
  min-height: 68vh;
}

.article-loading {
  min-height: 56vh;
}

/* ---------- breadcrumb ---------- */
.article-crumbs {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px 24px;
  flex-wrap: wrap;
  margin-bottom: clamp(22px, 3vw, 40px);
}

.crumbs {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.6;
  letter-spacing: 0.075em;
  text-transform: uppercase;
  color: var(--muted);
}

.crumbs__link {
  color: var(--muted);
  transition: color 0.2s var(--ease);
}

.crumbs__link:first-child {
  color: var(--blue-soft);
}

.crumbs__link:hover {
  color: var(--ink);
}

.crumbs__sep {
  color: var(--faint);
}

.crumbs__current {
  color: var(--ink-2);
  overflow-wrap: anywhere;
}

.article-status {
  display: inline-flex;
  align-items: center;
  gap: 9px;
}

/* ---------- title & meta ---------- */
.article-head {
  margin-bottom: clamp(18px, 2vw, 28px);
}

.article-title {
  margin: 0;
  max-width: 1120px;
  color: var(--ink);
  font-size: clamp(40px, 4.6vw, 68px);
  font-weight: 800;
  line-height: 1.1;
  letter-spacing: -0.03em;
  text-wrap: balance;
}

.article-excerpt {
  margin: 17px 0 0;
  max-width: 800px;
  color: var(--muted);
  font-size: clamp(14px, 1.12vw, 16px);
  line-height: 1.85;
}

.article-meta {
  display: grid;
  grid-template-columns: 0.9fr 1.15fr 0.6fr 1.15fr 1.35fr;
  gap: 14px 28px;
  margin: 0;
  padding: 14px 0 15px;
  border-top: 1px solid var(--line);
  border-bottom: 1px solid var(--line);
}

.article-meta__cell {
  min-width: 0;
}

.article-meta dt {
  margin-bottom: 5px;
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: 8px;
  font-weight: 400;
  line-height: 1.4;
  letter-spacing: 0.11em;
  text-transform: uppercase;
}

.article-meta dd {
  margin: 0;
  color: var(--ink-2);
  font-size: 11.5px;
  line-height: 1.7;
  letter-spacing: 0.015em;
  overflow-wrap: anywhere;
}

.article-meta__tags {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 4px;
}

.article-meta__tag {
  color: var(--ink-2);
  transition: color 0.2s var(--ease);
}

.article-meta__tag:hover {
  color: var(--blue-soft);
}

.article-meta__dot {
  color: var(--faint);
}

.article-meta__slug {
  font-family: var(--font-mono);
  font-size: 10px;
  letter-spacing: 0.01em;
}

/* ---------- layout ---------- */
.article-layout {
  display: grid;
  grid-template-columns: minmax(0, 1fr) clamp(250px, 23vw, 330px);
  gap: clamp(44px, 13vw, 200px);
  align-items: start;
  padding-top: 18px;
}

.article-main {
  min-width: 0;
  padding-top: 20px;
}

.draft-note {
  margin-bottom: 24px;
}

.draft-note p {
  margin: 4px 0 0;
  font-size: 12px;
  line-height: 1.7;
}

/* ---------- markdown body ---------- */
.article-body {
  counter-reset: section;
  color: var(--ink-2);
  font-size: 15px;
  line-height: 1.9;
  scroll-margin-top: 92px;
  overflow-wrap: anywhere;
}

.article-body > :deep(*:first-child) {
  margin-top: 0;
}

.article-body > :deep(p:first-child) {
  color: var(--ink);
  font-size: clamp(16px, 1.3vw, 18px);
  font-weight: 600;
  line-height: 1.85;
  letter-spacing: 0.005em;
}

.article-body :deep(p) {
  margin: 0 0 16px;
}

.article-body :deep(h2) {
  counter-increment: section;
  display: flex;
  align-items: baseline;
  gap: 13px;
  margin: clamp(28px, 3vw, 36px) 0 12px;
  color: var(--ink);
  font-size: clamp(20px, 1.8vw, 24px);
  font-weight: 700;
  line-height: 1.4;
  letter-spacing: -0.015em;
  scroll-margin-top: 92px;
}

.article-body :deep(h2)::before {
  content: counter(section, decimal-leading-zero);
  flex: none;
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 400;
  line-height: 1.8;
  letter-spacing: 0.05em;
}

.article-body :deep(h3) {
  margin: 26px 0 10px;
  color: var(--ink);
  font-size: 18px;
  font-weight: 650;
  line-height: 1.45;
  letter-spacing: -0.01em;
  scroll-margin-top: 92px;
}

.article-body :deep(h4) {
  margin: 24px 0 10px;
  color: var(--ink);
  font-size: 16px;
  font-weight: 600;
}

.article-body :deep(strong) {
  color: var(--ink);
  font-weight: 600;
}

.article-body :deep(em) {
  color: var(--ink);
}

.article-body :deep(a) {
  color: var(--blue-soft);
  text-decoration: underline;
  text-decoration-thickness: 1px;
  text-underline-offset: 3px;
  transition: color 0.2s var(--ease);
}

.article-body :deep(a:hover) {
  color: var(--ink);
}

.article-body :deep(ul),
.article-body :deep(ol) {
  margin: 0 0 16px;
  padding-left: 22px;
}

.article-body :deep(ul) {
  list-style: disc;
}

.article-body :deep(ol) {
  list-style: decimal;
}

.article-body :deep(li) {
  margin-bottom: 7px;
  padding-left: 3px;
}

.article-body :deep(li::marker) {
  color: var(--blue-soft);
  font-family: var(--font-mono);
  font-size: 0.85em;
}

.article-body :deep(blockquote) {
  margin: 20px 0;
  padding: 6px 0 6px 20px;
  border-left: 2px solid var(--blue);
  color: var(--ink-2);
  font-size: 16px;
  line-height: 1.9;
}

.article-body :deep(blockquote p:last-child) {
  margin-bottom: 0;
}

.article-body :deep(hr) {
  margin: 34px 0;
  border: 0;
  border-top: 1px solid var(--line);
}

.article-body :deep(img) {
  margin: 24px 0;
  border: 1px solid var(--line);
}

.article-body :deep(code) {
  padding: 1px 5px;
  border: 1px solid var(--line-soft);
  background: rgba(242, 240, 234, 0.06);
  color: var(--lime-soft);
  font-family: var(--font-mono);
  font-size: 0.86em;
}

.article-body :deep(pre) {
  position: relative;
  margin: 20px 0 24px;
  padding: 36px 16px 14px;
  border: 1px solid var(--line);
  background: #0b0b0e;
  overflow-x: auto;
  font-size: 11px;
  line-height: 1.7;
  tab-size: 2;
}

.article-body :deep(pre)::before {
  content: attr(data-lang);
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  padding: 8px 14px;
  border-bottom: 1px solid var(--line-soft);
  background: rgba(242, 240, 234, 0.025);
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: 8px;
  line-height: 1.5;
  letter-spacing: 0.1em;
  text-transform: uppercase;
}

.article-body :deep(pre code) {
  display: block;
  padding: 0;
  border: 0;
  background: transparent;
  color: #d9d6cf;
  font-size: 11px;
  line-height: 1.7;
  white-space: pre;
}

.article-body :deep(table) {
  width: 100%;
  margin: 22px 0;
  border-collapse: collapse;
  font-size: 13px;
  line-height: 1.7;
}

.article-body :deep(th),
.article-body :deep(td) {
  padding: 8px 11px;
  border: 1px solid var(--line);
  text-align: left;
  vertical-align: top;
}

.article-body :deep(th) {
  background: rgba(242, 240, 234, 0.035);
  color: var(--ink);
  font-weight: 600;
}

.article-end {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  margin-top: 24px;
  padding-top: 12px;
  border-top: 1px solid var(--line);
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 8px;
  line-height: 1.5;
  letter-spacing: 0.1em;
  text-transform: uppercase;
}

/* ---------- entry nav ---------- */
.entry-nav {
  display: flex;
  flex-wrap: wrap;
  gap: 20px 40px;
  margin-top: clamp(38px, 4.6vw, 56px);
  padding-top: 22px;
  border-top: 1px solid var(--line);
}

.entry-nav__item {
  flex: 1 1 260px;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.entry-nav__item--next {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  column-gap: 20px;
  row-gap: 7px;
  align-items: end;
}

.entry-nav__item--next .label {
  grid-column: 1 / -1;
}

.entry-nav__item .label {
  color: var(--faint);
  transition: color 0.2s var(--ease);
}

.entry-nav__title {
  color: var(--ink);
  font-size: clamp(19px, 1.6vw, 24px);
  font-weight: 700;
  line-height: 1.4;
  letter-spacing: -0.012em;
  transition: color 0.2s var(--ease);
}

.entry-nav__item:hover .entry-nav__title {
  color: var(--blue-soft);
}

.entry-nav__cta {
  color: var(--blue-soft);
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.5;
  letter-spacing: 0.09em;
  white-space: nowrap;
  transition: color 0.2s var(--ease);
}

.entry-nav__item--next:hover .entry-nav__cta {
  color: var(--ink);
}

/* ---------- sidebar ---------- */
.article-side {
  position: sticky;
  top: 88px;
  display: flex;
  flex-direction: column;
  gap: 24px;
  min-width: 0;
}

.side-block {
  padding-top: 13px;
  border-top: 1px solid var(--line);
}

.side-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 18px;
}

.side-head__title {
  margin: 0;
  color: var(--ink);
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 500;
  line-height: 1.5;
  letter-spacing: 0.085em;
  text-transform: uppercase;
}

.side-head__title em {
  margin: 0 3px;
  color: var(--faint);
  font-style: normal;
  font-weight: 400;
}

.side-head__title span {
  font-family: var(--font-body);
  font-size: 12px;
  font-weight: 500;
  letter-spacing: 0.02em;
}

.side-head__meta {
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 8px;
  line-height: 1.5;
  letter-spacing: 0.09em;
  text-transform: uppercase;
  white-space: nowrap;
}

.toc {
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.toc__item {
  position: relative;
  display: grid;
  grid-template-columns: 26px minmax(0, 1fr);
  gap: 8px;
  width: 100%;
  padding: 7px 0 7px 12px;
  border: 0;
  background: transparent;
  color: var(--muted);
  font-family: var(--font-body);
  font-size: 12px;
  line-height: 1.55;
  text-align: left;
  transition: color 0.2s var(--ease);
}

.toc__item::before {
  content: '';
  position: absolute;
  left: 0;
  top: 14px;
  width: 4px;
  height: 4px;
  background: rgba(242, 240, 234, 0.24);
  transition: background 0.2s var(--ease);
}

.toc__item:hover {
  color: var(--ink);
}

.toc__item.is-active {
  color: var(--blue-soft);
}

.toc__item.is-active::before {
  background: var(--blue);
}

.toc__item--sub {
  padding-left: 24px;
}

.toc__item--sub::before {
  left: 12px;
}

.toc__num {
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 8.5px;
  line-height: 2.1;
  letter-spacing: 0.04em;
  transition: color 0.2s var(--ease);
}

.toc__item.is-active .toc__num {
  color: var(--blue-soft);
}

.toc__text {
  overflow-wrap: anywhere;
}

.meta-table {
  display: flex;
  flex-direction: column;
  margin: 0;
}

.meta-table > div {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  padding: 8px 0;
  border-bottom: 1px solid var(--line-soft);
}

.meta-table > div:last-child {
  border-bottom: 0;
}

.meta-table dt {
  flex: none;
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 8px;
  font-weight: 400;
  line-height: 1.6;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.meta-table dd {
  margin: 0;
  min-width: 0;
  color: var(--ink-2);
  font-family: var(--font-mono);
  font-size: 8.5px;
  line-height: 1.6;
  letter-spacing: 0.01em;
  text-align: right;
  overflow-wrap: anywhere;
}

.meta-table dd.is-published {
  color: var(--lime);
}

.article-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  padding-top: 6px;
}

.endpoints {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding-top: 4px;
}

.endpoint {
  display: flex;
  align-items: baseline;
  gap: 9px;
  font-family: var(--font-mono);
  font-size: 8.5px;
  line-height: 1.6;
  letter-spacing: 0.01em;
  color: var(--ink-2);
  min-width: 0;
}

.endpoint__method {
  flex: none;
  color: var(--blue-soft);
}

.endpoint__method--post {
  color: var(--lime);
}

.endpoint__path {
  min-width: 0;
  overflow-wrap: anywhere;
  transition: color 0.2s var(--ease);
}

a.endpoint:hover .endpoint__path {
  color: var(--ink);
}

.side-swagger {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  margin-top: 15px;
  color: var(--blue-soft);
  font-family: var(--font-mono);
  font-size: 8.5px;
  letter-spacing: 0.09em;
  text-transform: uppercase;
  transition: color 0.2s var(--ease);
}

.side-swagger:hover {
  color: var(--ink);
}

/* ---------- error / 404 state ---------- */
.article-state {
  min-height: 56vh;
  padding: clamp(16px, 3vw, 40px) 0;
}

.state-title {
  margin: 0;
  color: var(--ink);
  font-family: var(--font-head);
  font-size: clamp(56px, 9vw, 126px);
  font-weight: 400;
  line-height: 0.86;
  letter-spacing: -0.04em;
  text-transform: uppercase;
}

.state-text {
  max-width: 620px;
  margin: 22px 0 0;
  color: var(--muted);
  font-size: 14px;
  line-height: 1.9;
}

.state-text code {
  padding: 1px 6px;
  border: 1px solid var(--line);
  background: rgba(242, 240, 234, 0.05);
  color: var(--lime-soft);
  font-family: var(--font-mono);
  font-size: 12px;
}

.state-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 9px;
  margin-top: 26px;
}

/* ---------- responsive ---------- */
@media (max-width: 1100px) {
  .article-layout {
    gap: clamp(36px, 7vw, 80px);
    grid-template-columns: minmax(0, 1fr) clamp(240px, 24vw, 290px);
  }
}

@media (max-width: 960px) {
  .article-layout {
    grid-template-columns: minmax(0, 1fr);
    gap: 34px;
  }
  .article-side {
    position: static;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 22px 34px;
  }
  .article-main {
    padding-top: 0;
  }
  .side-block {
    padding-top: 12px;
  }
}

@media (max-width: 860px) {
  .article-meta {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
}

@media (max-width: 640px) {
  .article-crumbs {
    margin-bottom: 22px;
  }
  .article-title {
    font-size: clamp(34px, 9.5vw, 46px);
  }
  .article-meta {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px 20px;
  }
  .article-meta__cell:last-child {
    grid-column: 1 / -1;
  }
  .article-side {
    grid-template-columns: minmax(0, 1fr);
  }
  .article-body {
    font-size: 14.5px;
    line-height: 1.9;
  }
  .article-body > :deep(p:first-child) {
    font-size: 17px;
  }
  .article-body :deep(pre) {
    padding: 38px 14px 14px;
    font-size: 11px;
  }
  .article-body :deep(pre code) {
    font-size: 11px;
  }
  .entry-nav {
    gap: 18px;
  }
  .entry-nav__item--next {
    grid-template-columns: minmax(0, 1fr);
  }
  .entry-nav__cta {
    justify-self: start;
  }
  .article-end {
    font-size: 7.5px;
  }
}
</style>
