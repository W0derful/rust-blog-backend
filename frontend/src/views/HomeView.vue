<script setup>
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'

import EntryRow from '../components/EntryRow.vue'
import StatGrid from '../components/StatGrid.vue'
import {
  blogState,
  blogStats,
  featuredTags,
  loadBlog,
} from '../stores/blog'
import { formatIsoDate, pad2 } from '../utils/format'

const route = useRoute()
const router = useRouter()

const PER_PAGE = 5
const loading = ref(!blogState.ready)
const error = ref(null)

const activeTag = computed(() => {
  const value = route.query.tag
  return typeof value === 'string' ? value.trim() : ''
})

const requestedPage = computed(() => {
  const value = Number(route.query.page)
  return Number.isFinite(value) && value > 0 ? Math.floor(value) : 1
})

const filteredPosts = computed(() => {
  if (!activeTag.value) return blogState.published
  return blogState.published.filter((post) => post.tags.includes(activeTag.value))
})

const totalFiltered = computed(() => filteredPosts.value.length)
const totalPages = computed(() => Math.max(1, Math.ceil(totalFiltered.value / PER_PAGE)))
const currentPage = computed(() => Math.min(requestedPage.value, totalPages.value))

const pagePosts = computed(() => {
  const start = (currentPage.value - 1) * PER_PAGE
  return filteredPosts.value.slice(start, start + PER_PAGE)
})

const showingFrom = computed(() =>
  totalFiltered.value === 0 ? 0 : (currentPage.value - 1) * PER_PAGE + 1,
)
const showingTo = computed(() =>
  Math.min(currentPage.value * PER_PAGE, totalFiltered.value),
)

const filterTags = computed(() => {
  const list = [...featuredTags.value]
  if (activeTag.value && !list.some((tag) => tag.name === activeTag.value)) {
    const found = blogState.tags.find((tag) => tag.name === activeTag.value)
    list.push(found || { name: activeTag.value, count: 0 })
  }
  return list
})

const topTags = computed(() => featuredTags.value.slice(0, 6))
const maxTagCount = computed(() =>
  Math.max(1, ...topTags.value.map((tag) => tag.count)),
)

const updatedDate = computed(() => formatIsoDate(blogState.updatedAt) || '—')

const terminalQuery = computed(() => {
  const parts = ['status=published']
  if (activeTag.value) parts.push(`tag=${encodeURIComponent(activeTag.value)}`)
  parts.push(`per_page=${PER_PAGE}`)
  return `/api/posts?${parts.join('&')}`
})

const endpoints = [
  { method: 'GET', path: '/api/posts?tag=rust&page=1', href: '/api/posts?tag=rust&page=1' },
  { method: 'GET', path: '/api/posts/slug/{slug}', href: '/api/posts/slug/rust-blog-backend' },
  { method: 'GET', path: '/api/tags', href: '/api/tags' },
  { method: 'GET', path: '/swagger-ui', href: '/swagger-ui/' },
]

function barWidth(count) {
  return `${Math.max(46, Math.round((count / maxTagCount.value) * 100))}%`
}

function scrollToEntries() {
  nextTick(() => {
    const target = document.getElementById('entries')
    if (!target) return
    const top = target.getBoundingClientRect().top + window.scrollY - 84
    window.scrollTo({ top, behavior: 'smooth' })
  })
}

async function selectTag(name) {
  const next = name && name !== activeTag.value ? { tag: name } : {}
  await router.push({ name: 'home', query: next })
  scrollToEntries()
}

async function goPage(page) {
  if (page < 1 || page > totalPages.value || page === currentPage.value) return
  const query = {}
  if (activeTag.value) query.tag = activeTag.value
  if (page > 1) query.page = String(page)
  await router.push({ name: 'home', query })
  scrollToEntries()
}

async function fetchData(force = false) {
  loading.value = true
  error.value = null
  try {
    await loadBlog({ force })
  } catch (err) {
    error.value = err?.message || '加载档案失败'
  } finally {
    loading.value = false
  }
}

function retry() {
  fetchData(true)
}

watch([activeTag, totalPages], () => {
  const raw = route.query.page
  if (raw === undefined) return
  const numeric = Number(raw)
  if (numeric > totalPages.value || !Number.isFinite(numeric) || numeric < 1) {
    const query = { ...route.query }
    delete query.page
    router.replace({ name: 'home', query })
  }
})

onMounted(() => {
  if (blogState.ready) {
    loading.value = false
    return
  }
  fetchData()
})
</script>

<template>
  <main class="home">
    <div class="container">
      <!-- ============ HERO ============ -->
      <section class="hero" aria-labelledby="home-title">
        <div class="hero__meta">
          <div class="hero__meta-left">
            <span class="hero__vol">VOL.01</span>
            <span class="hero__meta-text">PERSONAL TECHNICAL ARCHIVE / 16 COL × 82</span>
          </div>
          <span class="hero__meta-right">UPDATED {{ updatedDate }} / SEC.01</span>
        </div>

        <div class="hero__grid">
          <div class="hero__word">
            <h1 id="home-title" class="wordmark hero__title">CRATE</h1>
            <div class="hero__tagline">
              <p class="hero__tagline-cn">Rust 后端技术档案</p>
              <p class="hero__tagline-en">AXUM / SQLX / SQLITE — FROM ZERO TO SWAGGER</p>
            </div>
          </div>

          <div class="hero__stats">
            <StatGrid :stats="blogStats" />
          </div>
        </div>

        <div class="terminal" aria-hidden="true">
          <p class="terminal__cmd">
            <span class="terminal__prompt">&gt;</span>
            <span>GET {{ terminalQuery }}</span>
            <span class="terminal__sep">|</span>
            <span class="terminal__ok">200 OK</span>
            <span class="terminal__sep">|</span>
            <span>{{ pad2(totalFiltered) }} RECORDS</span>
            <span class="terminal__sep">|</span>
            <span>PAGE {{ pad2(currentPage) }} / {{ pad2(totalPages) }}</span>
          </p>
          <span class="terminal__right">DB blog.db</span>
        </div>
      </section>

      <!-- ============ ENTRIES ============ -->
      <section id="entries" class="home-entries" aria-labelledby="entries-title">
        <div class="entries-head">
          <div class="entries-head__left">
            <h2 id="entries-title" class="display entries-title">ENTRIES</h2>
            <span class="entries-cn">全部文章</span>
          </div>
          <p class="entries-head__meta">
            <span><b>{{ pad2(blogStats.publishedCount) }}</b> PUBLISHED</span>
            <span class="entries-slash">/</span>
            <span><b>{{ pad2(blogStats.draftCount) }}</b> DRAFT</span>
            <span class="entries-slash">—</span>
            <span>SORT: NEWEST</span>
          </p>
        </div>

        <div class="filter-row">
          <div class="filters" role="group" aria-label="按标签筛选文章">
            <button
              type="button"
              class="filter-chip"
              :class="{ 'is-active': !activeTag }"
              :aria-pressed="!activeTag"
              @click="selectTag('')"
            >
              ALL <span class="filter-chip__count">{{ pad2(blogStats.totalEntries) }}</span>
            </button>
            <button
              v-for="tag in filterTags"
              :key="tag.name"
              type="button"
              class="filter-chip"
              :class="{ 'is-active': activeTag === tag.name }"
              :aria-pressed="activeTag === tag.name"
              @click="selectTag(tag.name)"
            >
              {{ tag.name }}
              <span class="filter-chip__count">{{ pad2(tag.count) }}</span>
            </button>
          </div>

          <span class="showing">
            SHOWING {{ pad2(showingFrom) }}–{{ pad2(showingTo) }} / {{ pad2(totalFiltered) }}
          </span>
        </div>

        <div class="entries-layout">
          <div class="entries-main">

            <!-- loading -->
            <div v-if="loading" class="loading-block">
              <span class="spinner" aria-hidden="true"></span>
              <span>LOADING ARCHIVE</span>
            </div>

            <!-- error -->
            <div v-else-if="error" class="home-error">
              <div class="notice notice--error">
                <div>
                  <strong>档案读取失败</strong>
                  <p class="home-error__text">{{ error }}</p>
                </div>
              </div>
              <button type="button" class="btn btn--ghost btn--sm" @click="retry">
                RETRY / 重试
              </button>
            </div>

            <!-- entries -->
            <template v-else>
              <div v-if="pagePosts.length" class="entries-list">
                <EntryRow
                  v-for="(post, index) in pagePosts"
                  :key="post.id"
                  :post="post"
                  :index="index"
                  :number="(currentPage - 1) * PER_PAGE + index + 1"
                  :lead="index === 0"
                />
              </div>

              <div v-else class="empty-state">
                <p class="empty-state__title">NO ENTRIES</p>
                <p class="empty-state__text">
                  <template v-if="activeTag">
                    标签「{{ activeTag }}」下还没有已发布的文章。草稿不会出现在公开索引里。
                  </template>
                  <template v-else>档案库还是空的，等待第一篇文章。</template>
                </p>
                <button
                  v-if="activeTag"
                  type="button"
                  class="btn btn--ghost btn--sm"
                  @click="selectTag('')"
                >
                  ← 查看全部文章
                </button>
              </div>

            </template>
          </div>

          <!-- ============ SIDEBAR ============ -->
          <aside class="entries-side" aria-label="档案侧栏">
            <section class="side-block">
              <div class="side-head">
                <h3 class="side-head__title">TAGS <em>/</em> 标签索引</h3>
                <span class="side-head__meta">{{ pad2(blogStats.totalTags) }} TOTAL</span>
              </div>
              <div class="tag-index">
                <button
                  v-for="tag in topTags"
                  :key="tag.name"
                  type="button"
                  class="tag-index__row"
                  :class="{ 'is-active': activeTag === tag.name }"
                  :aria-pressed="activeTag === tag.name"
                  @click="selectTag(tag.name)"
                >
                  <span class="tag-index__name">{{ tag.name }}</span>
                  <span class="tag-index__track" aria-hidden="true">
                    <span class="tag-index__bar" :style="{ width: barWidth(tag.count) }"></span>
                  </span>
                  <span class="tag-index__count">{{ pad2(tag.count) }}</span>
                </button>
              </div>
            </section>

            <section class="side-block">
              <div class="side-head">
                <h3 class="side-head__title">SYSTEM <em>/</em> 数据</h3>
                <span class="side-live"><i aria-hidden="true"></i> LIVE</span>
              </div>
              <div class="sys-grid">
                <div class="sys-cell">
                  <span class="sys-cell__label">ENTRIES</span>
                  <span class="sys-cell__value">{{ pad2(blogStats.totalEntries) }}</span>
                </div>
                <div class="sys-cell">
                  <span class="sys-cell__label">PUBLISHED</span>
                  <span class="sys-cell__value">{{ pad2(blogStats.publishedCount) }}</span>
                </div>
                <div class="sys-cell">
                  <span class="sys-cell__label">DRAFT</span>
                  <span class="sys-cell__value">{{ pad2(blogStats.draftCount) }}</span>
                </div>
                <div class="sys-cell">
                  <span class="sys-cell__label">COMMENTS</span>
                  <span class="sys-cell__value">{{ pad2(blogStats.totalComments) }}</span>
                </div>
                <div class="sys-cell">
                  <span class="sys-cell__label">TAGS</span>
                  <span class="sys-cell__value">{{ pad2(blogStats.totalTags) }}</span>
                </div>
                <div class="sys-cell">
                  <span class="sys-cell__label">AUTHORS</span>
                  <span class="sys-cell__value">{{ pad2(blogStats.totalAuthors) }}</span>
                </div>
              </div>
            </section>

            <section class="side-block side-block--api">
              <div class="side-head">
                <h3 class="side-head__title">API <em>/</em> 公开接口</h3>
                <span class="side-head__meta">v0.1.0</span>
              </div>
              <div class="api-list">
                <a
                  v-for="endpoint in endpoints"
                  :key="endpoint.path"
                  class="api-row"
                  :href="endpoint.href"
                  target="_blank"
                  rel="noreferrer"
                >
                  <span class="api-row__method">{{ endpoint.method }}</span>
                  <span class="api-row__path">{{ endpoint.path }}</span>
                  <span class="api-row__arrow" aria-hidden="true">↗</span>
                </a>
              </div>
            </section>
          </aside>
        </div>

        <div v-if="!loading && !error && totalFiltered > 0" class="pager">
          <span class="pager__label">
            PAGE <b>{{ pad2(currentPage) }}</b> / {{ pad2(totalPages) }}
          </span>
          <span class="pager__showing">
            SHOWING {{ pad2(showingFrom) }}–{{ pad2(showingTo) }} OF {{ pad2(totalFiltered) }}
            — PER PAGE {{ PER_PAGE }}
          </span>
          <div class="pager__controls">
            <button
              type="button"
              class="pager__btn"
              :disabled="currentPage <= 1"
              aria-label="上一页"
              @click="goPage(currentPage - 1)"
            >
              ←
            </button>
            <button
              v-for="pageNumber in totalPages"
              :key="pageNumber"
              type="button"
              class="pager__btn"
              :class="{ 'is-active': pageNumber === currentPage }"
              :aria-current="pageNumber === currentPage ? 'page' : undefined"
              @click="goPage(pageNumber)"
            >
              {{ pad2(pageNumber) }}
            </button>
            <button
              type="button"
              class="pager__btn pager__btn--next"
              :disabled="currentPage >= totalPages"
              @click="goPage(currentPage + 1)"
            >
              NEXT <span aria-hidden="true">→</span>
            </button>
          </div>
        </div>
      </section>
    </div>
  </main>
</template>

<style scoped>
.home {
  position: relative;
  z-index: 1;
  padding: clamp(20px, 2.2vw, 30px) 0 0;
}

/* ---------- hero ---------- */
.hero {
  position: relative;
}

.hero__meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px 24px;
  flex-wrap: wrap;
  margin-bottom: clamp(22px, 3vw, 44px);
  font-family: var(--font-mono);
  font-size: 9.5px;
  line-height: 1.5;
  letter-spacing: 0.085em;
  text-transform: uppercase;
  color: var(--faint);
}

.hero__meta-left {
  display: flex;
  align-items: center;
  gap: 14px;
  flex-wrap: wrap;
}

.hero__vol {
  display: inline-flex;
  align-items: center;
  padding: 4px 9px;
  background: var(--ink);
  color: var(--bg);
  font-weight: 500;
  font-size: 9.5px;
  letter-spacing: 0.06em;
}

.hero__meta-right {
  white-space: nowrap;
}

.hero__grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) clamp(280px, 25.5vw, 372px);
  gap: clamp(24px, 6.5vw, 96px);
  align-items: start;
}

.hero__word {
  min-width: 0;
}

.hero__title {
  margin-left: 0.032em;
  font-size: clamp(110px, 25.8vw, 376px);
  color: var(--ink);
  text-shadow: 0 0 0 rgba(0, 0, 0, 0);
  animation: title-in 0.7s var(--ease) both;
}

@keyframes title-in {
  from {
    opacity: 0;
    transform: translateY(14px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.hero__tagline {
  display: flex;
  align-items: baseline;
  gap: 10px 18px;
  flex-wrap: wrap;
  margin-top: clamp(48px, 5.5vw, 80px);
  padding-left: 3px;
}

.hero__tagline-cn {
  margin: 0;
  color: var(--ink);
  font-size: clamp(15px, 1.32vw, 19px);
  font-weight: 600;
  line-height: 1.4;
  letter-spacing: 0.015em;
}

.hero__tagline-en {
  margin: 0;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.6;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--muted);
}

.hero__stats {
  display: flex;
  justify-content: flex-end;
  padding-top: clamp(24px, 4.2vw, 62px);
}

.terminal {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px 24px;
  flex-wrap: wrap;
  margin-top: clamp(22px, 1.9vw, 28px);
  padding: 13px 0;
  border-top: 1px solid var(--line);
  border-bottom: 1px solid var(--line);
  font-family: var(--font-mono);
  font-size: 9.5px;
  line-height: 1.6;
  letter-spacing: 0.045em;
  color: var(--muted);
}

.terminal__cmd {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 7px;
  margin: 0;
  min-width: 0;
  overflow-wrap: anywhere;
}

.terminal__prompt {
  color: var(--blue-soft);
}

.terminal__sep {
  color: var(--faint);
}

.terminal__ok {
  color: var(--ink);
  font-weight: 500;
}

.terminal__right {
  color: var(--faint);
  white-space: nowrap;
}

/* ---------- entries heading ---------- */
.home-entries {
  scroll-margin-top: 84px;
  margin-top: clamp(30px, 3vw, 44px);
}

.entries-head {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 14px 24px;
  flex-wrap: wrap;
  margin-bottom: clamp(30px, 3.4vw, 48px);
}

.entries-head__left {
  display: flex;
  align-items: baseline;
  gap: clamp(18px, 3vw, 44px);
  flex-wrap: wrap;
}

.entries-title {
  font-family: var(--font-display);
  font-weight: 400;
  font-size: clamp(52px, 5.25vw, 76px);
  line-height: 0.82;
  letter-spacing: 0.008em;
}

.entries-cn {
  color: var(--ink);
  font-size: clamp(17px, 1.45vw, 21px);
  font-weight: 600;
  letter-spacing: 0.01em;
}

.entries-head__meta {
  display: flex;
  align-items: center;
  gap: 7px;
  flex-wrap: wrap;
  margin: 0;
  padding-bottom: 4px;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.5;
  letter-spacing: 0.085em;
  text-transform: uppercase;
  color: var(--faint);
  white-space: nowrap;
}

.entries-head__meta b {
  color: var(--ink-2);
  font-weight: 500;
}

.entries-slash {
  color: var(--faint);
  opacity: 0.75;
}

/* ---------- layout ---------- */
.filter-row {
  margin-bottom: clamp(18px, 1.8vw, 26px);
}

.entries-layout {
  display: grid;
  grid-template-columns: minmax(0, 1fr) clamp(280px, 24vw, 344px);
  gap: clamp(32px, 5.2vw, 76px);
  align-items: start;
}

.entries-main {
  min-width: 0;
}

.home-error {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 14px;
  padding: 12px 0 8px;
}

.home-error__text {
  margin: 4px 0 0;
  color: var(--ink-2);
  font-size: 12px;
  line-height: 1.7;
}

/* ---------- sidebar ---------- */
.entries-side {
  min-width: 0;
  padding-top: 24px;
}

.side-block {
  padding-bottom: 25px;
  margin-bottom: 25px;
  border-bottom: 1px solid var(--line);
}

.side-block:last-child {
  border-bottom: 0;
  margin-bottom: 0;
  padding-bottom: 0;
}

.side-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 15px;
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

.side-head__meta {
  font-family: var(--font-mono);
  font-size: 8.5px;
  line-height: 1.5;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--faint);
  white-space: nowrap;
}

.side-live {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-family: var(--font-mono);
  font-size: 8.5px;
  letter-spacing: 0.08em;
  color: var(--muted);
}

.side-live i {
  width: 5px;
  height: 5px;
  background: var(--blue);
  box-shadow: 0 0 0 3px rgba(39, 68, 255, 0.15);
}

.tag-index {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.tag-index__row {
  display: grid;
  grid-template-columns: minmax(64px, 1fr) minmax(80px, 148px) 24px;
  align-items: center;
  gap: 14px;
  width: 100%;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--ink-2);
  font-family: var(--font-mono);
  font-size: 10.5px;
  line-height: 1.4;
  letter-spacing: 0.025em;
  text-align: left;
  cursor: pointer;
}

.tag-index__name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  transition: color 0.2s var(--ease);
}

.tag-index__row:hover .tag-index__name,
.tag-index__row.is-active .tag-index__name {
  color: var(--ink);
}

.tag-index__track {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  height: 3px;
  background: transparent;
  overflow: hidden;
}

.tag-index__bar {
  display: block;
  height: 100%;
  min-width: 20px;
  background: var(--blue);
  transition:
    width 0.35s var(--ease),
    background 0.2s var(--ease);
}

.tag-index__row.is-active .tag-index__bar {
  background: var(--lime);
}

.tag-index__count {
  color: var(--muted);
  font-size: 9px;
  text-align: right;
}

.tag-index__row.is-active .tag-index__count {
  color: var(--lime);
}

.sys-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  border-top: 1px solid var(--line);
  border-left: 1px solid var(--line);
}

.sys-cell {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 13px 11px;
  border-right: 1px solid var(--line);
  border-bottom: 1px solid var(--line);
}

.sys-cell__label {
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: 8px;
  line-height: 1.3;
  letter-spacing: 0.1em;
  text-transform: uppercase;
}

.sys-cell__value {
  color: var(--ink);
  font-family: var(--font-display);
  font-size: 30px;
  line-height: 0.9;
  letter-spacing: 0.01em;
}

.api-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.api-row {
  display: flex;
  align-items: baseline;
  gap: 9px;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.6;
  letter-spacing: 0.015em;
  color: var(--muted);
}

.api-row__method {
  flex: none;
  color: var(--blue-soft);
}

.api-row__path {
  min-width: 0;
  color: var(--ink-2);
  overflow-wrap: anywhere;
  transition: color 0.2s var(--ease);
}

.api-row__arrow {
  margin-left: auto;
  color: var(--faint);
  font-size: 9px;
  opacity: 0;
  transition: opacity 0.2s var(--ease);
}

.api-row:hover .api-row__path {
  color: var(--ink);
}

.api-row:hover .api-row__arrow {
  opacity: 1;
}

/* ---------- responsive ---------- */
@media (max-width: 1080px) {
  .entries-layout {
    gap: 52px;
    grid-template-columns: minmax(0, 1fr) clamp(260px, 26vw, 310px);
  }
  .hero__grid {
    grid-template-columns: minmax(0, 1fr) clamp(270px, 26vw, 330px);
    gap: 32px;
  }
}

@media (max-width: 900px) {
  .entries-layout {
    grid-template-columns: minmax(0, 1fr);
    gap: 36px;
  }
  .entries-side {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 26px 38px;
    padding-top: 24px;
    border-top: 1px solid var(--line);
  }
  .side-block {
    margin: 0;
    padding: 0;
    border: 0;
  }
  .side-block--api {
    grid-column: 1 / -1;
  }
}

@media (max-width: 820px) {
  .hero__grid {
    grid-template-columns: minmax(0, 1fr);
    gap: 24px;
  }
  .hero__title {
    font-size: clamp(110px, 26vw, 260px);
  }
  .hero__stats {
    justify-content: flex-start;
    padding-top: 4px;
  }
  .terminal {
    margin-top: 22px;
  }
  .hero__meta {
    margin-bottom: 20px;
  }
  .entries-head {
    align-items: flex-start;
    flex-direction: column;
  }
}

@media (max-width: 640px) {
  .hero__meta {
    font-size: 8px;
    gap: 8px 12px;
  }
  .hero__meta-right {
    display: none;
  }
  .hero__tagline {
    margin-top: 12px;
    gap: 6px 12px;
  }
  .hero__tagline-cn {
    font-size: 15px;
  }
  .hero__tagline-en {
    font-size: 8px;
    letter-spacing: 0.05em;
  }
  .terminal {
    font-size: 8px;
    padding: 11px 0;
    align-items: flex-start;
    flex-direction: column;
    gap: 5px;
  }
  .terminal__right {
    display: none;
  }
  .entries-title {
    font-size: 48px;
  }
  .entries-cn {
    font-size: 17px;
  }
  .entries-head__meta {
    font-size: 8px;
    white-space: normal;
  }
  .entries-side {
    grid-template-columns: minmax(0, 1fr);
  }
  .side-block--api {
    grid-column: auto;
  }
  .filter-row {
    gap: 10px;
  }
  .filter-chip {
    font-size: 8.5px;
    padding: 6px 8px;
  }
  .showing {
    padding-top: 0;
    font-size: 8px;
  }
  .pager {
    align-items: flex-start;
    flex-direction: column;
    gap: 10px;
  }
  .pager__controls {
    width: 100%;
  }
  .pager__btn {
    min-width: 36px;
  }
}
</style>
