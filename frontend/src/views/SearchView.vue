<script setup>
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api } from '../api/client'
import { blogState, commentCount, loadBlog } from '../stores/blog'
import { excerptOf, formatDate, pad2, plainText } from '../utils/format'

const PER_PAGE = 10

const route = useRoute()
const router = useRouter()

const inputEl = ref(null)
const resultsHead = ref(null)

/** Text currently in the search box (kept in sync with ?q=). */
const keyword = ref('')
/** Latest successful response for the active query/page. */
const results = ref([])
const total = ref(0)
const loading = ref(false)
const error = ref(null)
const focused = ref(false)

/** Monotonic token: any response older than the latest request is dropped. */
let requestSeq = 0

function normalizeQuery(value) {
  if (Array.isArray(value)) value = value[0]
  return typeof value === 'string' ? value.trim() : ''
}

function normalizePage(value) {
  if (Array.isArray(value)) value = value[0]
  const parsed = Number.parseInt(value, 10)
  return Number.isFinite(parsed) && parsed > 0 ? parsed : 1
}

const activeQuery = computed(() => normalizeQuery(route.query.q))
const activePage = computed(() => normalizePage(route.query.page))
const hasQuery = computed(() => activeQuery.value.length > 0)

const totalPages = computed(() => Math.max(1, Math.ceil(total.value / PER_PAGE)))
const pageNumbers = computed(() => buildPages(activePage.value, totalPages.value))
const rangeStart = computed(() =>
  total.value ? (Math.min(activePage.value, totalPages.value) - 1) * PER_PAGE + 1 : 0,
)
const rangeEnd = computed(() =>
  Math.min(total.value, Math.min(activePage.value, totalPages.value) * PER_PAGE),
)

const errorMessage = computed(
  () => error.value?.message || '检索失败，请稍后重试。',
)

const blogReady = computed(() => blogState.ready)
const showBlogLoading = computed(
  () => !blogState.ready && (blogState.loading || !blogState.error),
)
const blogErrorMessage = computed(
  () => blogState.error?.message || '无法连接后端服务，请确认 Rust 后端已启动。',
)

/** Popular tags for the guide state / result refinement (case preserved). */
const popularTags = computed(() =>
  [...blogState.tags]
    .filter((tag) => (Number(tag.count) || 0) > 0)
    .sort(
      (a, b) =>
        (Number(b.count) || 0) - (Number(a.count) || 0) ||
        a.name.localeCompare(b.name, 'zh-CN'),
    )
    .slice(0, 10),
)

const refineTags = computed(() =>
  popularTags.value
    .filter((tag) => tag.name.toLowerCase() !== activeQuery.value.toLowerCase())
    .slice(0, 8),
)

const emptySuggestions = computed(() => refineTags.value.slice(0, 6))

const latestPosts = computed(() =>
  [...blogState.published]
    .sort((a, b) =>
      String(b.created_at || '').localeCompare(String(a.created_at || '')),
    )
    .slice(0, 5),
)

function buildPages(current, count) {
  if (count <= 1) return [1]
  if (count <= 5) return Array.from({ length: count }, (_, index) => index + 1)
  const wanted = new Set([1, count, current - 1, current, current + 1])
  const pages = [...wanted]
    .filter((page) => page >= 1 && page <= count)
    .sort((a, b) => a - b)
  const output = []
  let previous = 0
  for (const page of pages) {
    if (page - previous > 1) output.push('…')
    output.push(page)
    previous = page
  }
  return output
}

function rowNumber(index) {
  return (activePage.value - 1) * PER_PAGE + index + 1
}

function summaryOf(post) {
  const raw = post?.excerpt || plainText(post?.content || '')
  return excerptOf(raw, 150)
}

/* Highlighting is done by escaping every chunk before wrapping the match, so
   backend-provided titles/excerpts can never inject markup through v-html. */
const HTML_ESCAPES = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }

function escapeHtml(value) {
  return String(value ?? '').replace(/[&<>"']/g, (char) => HTML_ESCAPES[char])
}

function highlight(text) {
  const raw = String(text ?? '')
  const term = activeQuery.value
  if (!term) return escapeHtml(raw)
  const haystack = raw.toLowerCase()
  const needle = term.toLowerCase()
  let cursor = 0
  let output = ''
  while (cursor < raw.length) {
    const found = haystack.indexOf(needle, cursor)
    if (found === -1) {
      output += escapeHtml(raw.slice(cursor))
      break
    }
    output += escapeHtml(raw.slice(cursor, found))
    output += `<mark class="search-hl">${escapeHtml(raw.slice(found, found + needle.length))}</mark>`
    cursor = found + needle.length
  }
  return output
}

async function runSearch() {
  const term = activeQuery.value
  const page = activePage.value
  const seq = ++requestSeq
  error.value = null

  if (!term) {
    loading.value = false
    results.value = []
    total.value = 0
    return
  }

  loading.value = true
  results.value = []
  total.value = 0

  try {
    const data = await api.listPosts({
      status: 'published',
      q: term,
      page,
      per_page: PER_PAGE,
    })
    if (seq !== requestSeq) return

    const items = Array.isArray(data?.items) ? data.items : []
    const count = Number.isFinite(Number(data?.total))
      ? Number(data.total)
      : items.length
    const lastPage = Math.max(1, Math.ceil(count / PER_PAGE))

    // A stale/hand-edited page number beyond the last page: jump to the end.
    if (page > lastPage) {
      const query = { q: term }
      if (lastPage > 1) query.page = String(lastPage)
      await router.replace({ name: 'search', query })
      return
    }

    // Same reading order as the home / archive lists: newest first, with
    // equal timestamps ordered by ascending id so the numbering stays stable.
    results.value = [...items].sort(
      (a, b) =>
        String(b.created_at || '').localeCompare(String(a.created_at || '')) ||
        Number(a.id) - Number(b.id),
    )
    total.value = count
  } catch (err) {
    if (seq !== requestSeq) return
    error.value = err
    results.value = []
    total.value = 0
  } finally {
    if (seq === requestSeq) loading.value = false
  }
}

function scrollToResults() {
  const el = resultsHead.value
  if (!el) return
  const reduceMotion = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
  const top = el.getBoundingClientRect().top + window.scrollY - (64 + 20)
  window.scrollTo({ top, behavior: reduceMotion ? 'auto' : 'smooth' })
}

async function submit() {
  const next = keyword.value.trim()
  keyword.value = next
  const currentQ = activeQuery.value
  const currentPage = activePage.value

  // Same query, already on page 1: the route watcher will not fire, so retry
  // (or clear stale results on an empty submit) directly.
  if (next === currentQ && currentPage === 1) {
    if (next) {
      await runSearch()
    } else {
      requestSeq += 1
      loading.value = false
      error.value = null
      results.value = []
      total.value = 0
      inputEl.value?.focus()
    }
    return
  }

  if (!next) {
    await router.push({ name: 'search' })
    await nextTick()
    inputEl.value?.focus()
    return
  }

  await router.push({ name: 'search', query: { q: next } })
  await nextTick()
  scrollToResults()
}

async function goToPage(page) {
  const target = Math.min(Math.max(1, Number(page) || 1), totalPages.value)
  if (target === activePage.value) return
  const query = { q: activeQuery.value }
  if (target > 1) query.page = String(target)
  await router.push({ name: 'search', query })
  await nextTick()
  scrollToResults()
}

async function clearKeyword() {
  keyword.value = ''
  if (activeQuery.value || route.query.page) {
    await router.push({ name: 'search' })
  } else {
    requestSeq += 1
    loading.value = false
    error.value = null
    results.value = []
    total.value = 0
  }
  await nextTick()
  inputEl.value?.focus()
}

function retrySearch() {
  runSearch()
}

function retryBlog() {
  loadBlog({ force: true }).catch(() => {})
}

// Keep the box in sync with the URL (header search, back/forward, deep links).
watch(
  () => normalizeQuery(route.query.q),
  (value) => {
    if (value !== keyword.value.trim()) keyword.value = value
  },
  { immediate: true },
)

// Any change of ?q= or ?page= triggers a fresh request; older ones are dropped.
watch(
  () => [normalizeQuery(route.query.q), normalizePage(route.query.page)],
  () => {
    runSearch()
  },
  { immediate: true },
)

onMounted(() => {
  loadBlog().catch(() => {})
  if (!activeQuery.value && window.matchMedia?.('(min-width: 761px)').matches) {
    nextTick(() => inputEl.value?.focus())
  }
})

onBeforeUnmount(() => {
  // Ignore any in-flight response after leaving the page.
  requestSeq += 1
})
</script>

<template>
  <main class="page">
    <div class="container">
      <header class="page-head">
        <div class="page-head__top">
          <span class="kicker">SEARCH / 03 — RETRIEVAL</span>
          <span class="page-head__meta">
            <span>CRATE · FULL-TEXT LOOKUP</span>
            <span>SCOPE: TITLE / BODY / EXCERPT</span>
          </span>
        </div>
        <h1 class="page-head__title">SEARCH</h1>
        <p class="page-head__sub">
          <strong>检索</strong>
          <span>输入关键词，在已发布文章的标题、正文与摘要中查找；结果按发布时间倒序，每页 10 条。</span>
        </p>
        <div class="page-head__meta search-meta">
          <span class="search-meta__item">
            <i class="dot" aria-hidden="true"></i>
            INDEXED <strong>{{ blogReady ? pad2(blogState.published.length) : '--' }}</strong> PUBLISHED
          </span>
          <span class="search-meta__item">PAGE SIZE <strong>{{ PER_PAGE }}</strong></span>
          <span class="search-meta__item">SORT <strong>NEWEST FIRST</strong></span>
        </div>
      </header>

      <section class="search-hero" aria-label="文章检索">
        <form class="search-form" role="search" @submit.prevent="submit">
          <div class="search-box" :class="{ 'is-focused': focused }">
            <span class="search-box__prompt" aria-hidden="true">&gt;</span>
            <label class="sr-only" for="search-keyword">搜索关键词</label>
            <input
              id="search-keyword"
              ref="inputEl"
              v-model="keyword"
              class="search-box__input"
              type="search"
              name="q"
              placeholder="输入关键词 / TYPE A KEYWORD"
              autocomplete="off"
              autocapitalize="off"
              spellcheck="false"
              enterkeyhint="search"
              @focus="focused = true"
              @blur="focused = false"
            />
            <button
              v-if="keyword"
              class="search-box__clear"
              type="button"
              aria-label="清空关键词"
              title="清空关键词"
              @click="clearKeyword()"
            >
              <span aria-hidden="true">×</span>
            </button>
            <button class="btn search-box__submit" type="submit">
              SEARCH <span aria-hidden="true">→</span>
            </button>
          </div>
          <div class="search-hints">
            <span class="search-hints__item"><span class="label">SCOPE</span> 标题 / 正文 / 摘要</span>
            <span class="search-hints__item"><span class="label">FILTER</span> 仅已发布文章</span>
            <span class="search-hints__item"><span class="label">SUBMIT</span> Enter / SEARCH 按钮</span>
            <span v-if="activeQuery" class="search-hints__item search-hints__item--active">
              <span class="label">QUERY</span> “{{ activeQuery }}”
            </span>
          </div>
        </form>
      </section>

      <!-- Empty keyword: guidance + entry points -->
      <section v-if="!hasQuery" class="guide" aria-labelledby="search-guide-title">
        <div class="sec-head">
          <div class="sec-head__lead">
            <span class="kicker">START HERE / 开始检索</span>
            <h2 id="search-guide-title" class="sec-title">
              NO KEYWORD
              <span class="sec-title__cn">输入关键词，或从下面开始</span>
            </h2>
          </div>
          <span class="label sec-head__note">
            INDEXED {{ blogReady ? pad2(blogState.published.length) : '--' }} ENTRIES
          </span>
        </div>

        <div class="guide__grid">
          <div class="guide__panel">
            <div class="panel-head">
              <span class="label">POPULAR TAGS / 热门标签</span>
              <span class="label label--faint">TAP TO SEARCH</span>
            </div>

            <div v-if="blogReady && popularTags.length" class="tag-chips">
              <RouterLink
                v-for="tag in popularTags"
                :key="tag.name"
                class="tag-chip"
                :to="{ name: 'search', query: { q: tag.name } }"
              >
                <span class="tag-chip__hash" aria-hidden="true">#</span>
                <span class="tag-chip__name">{{ tag.name }}</span>
                <span class="tag-chip__count">{{ pad2(tag.count) }}</span>
              </RouterLink>
            </div>
            <div v-else-if="showBlogLoading" class="guide__loading" role="status">
              <span class="spinner" aria-hidden="true"></span>
              <span class="label">LOADING TAGS…</span>
            </div>
            <div v-else-if="blogState.error" class="guide__fallback">
              <p>标签与最新文章暂时不可用（{{ blogErrorMessage }}）。搜索本身仍可使用，直接输入关键词即可。</p>
              <button class="btn btn--ghost btn--sm" type="button" @click="retryBlog">
                RETRY / 重试
              </button>
            </div>
            <p v-else class="guide__note">暂时没有可用的标签数据，直接输入关键词检索即可。</p>

            <p v-if="blogReady && popularTags.length" class="guide__note">
              点击标签直接检索相关文章；也可以到
              <RouterLink class="text-link" to="/tags">TAG INDEX</RouterLink>
              查看全部 {{ blogState.tags.length }} 个标签。
            </p>

            <div class="guide__actions">
              <RouterLink class="btn btn--ghost btn--sm" to="/archive">
                ARCHIVE / 归档 →
              </RouterLink>
              <RouterLink class="btn btn--ghost btn--sm" to="/tags">
                TAG INDEX / 标签 →
              </RouterLink>
            </div>
          </div>

          <div class="guide__panel">
            <div class="panel-head">
              <span class="label">LATEST ENTRIES / 最新文章</span>
              <RouterLink class="text-link label guide__all" to="/archive">ALL →</RouterLink>
            </div>

            <div v-if="showBlogLoading" class="guide__loading" role="status">
              <span class="spinner" aria-hidden="true"></span>
              <span class="label">LOADING ENTRIES…</span>
            </div>
            <ol v-else-if="latestPosts.length" class="latest-list">
              <li v-for="(post, index) in latestPosts" :key="post.id">
                <RouterLink
                  class="latest-row"
                  :to="{ name: 'article', params: { slug: post.slug } }"
                >
                  <span class="latest-row__num">{{ pad2(index + 1) }}</span>
                  <span class="latest-row__body">
                    <span class="latest-row__title">{{ post.title }}</span>
                    <span class="latest-row__meta">
                      <span>{{ formatDate(post.created_at) }}</span>
                      <span>BY {{ post.author || 'ANONYMOUS' }}</span>
                      <span v-if="post.tags?.length">{{ post.tags.join(' / ') }}</span>
                    </span>
                  </span>
                  <span class="latest-row__go" aria-hidden="true">↗</span>
                </RouterLink>
              </li>
            </ol>
            <p v-else-if="blogState.error" class="guide__note">
              最新文章暂时不可用，可前往 <RouterLink class="text-link" to="/archive">ARCHIVE</RouterLink> 稍后再试。
            </p>
            <p v-else class="guide__note">暂无已发布文章，先输入关键词试试看。</p>
          </div>
        </div>
      </section>

      <!-- Keyword present: results -->
      <section v-else class="results" aria-labelledby="search-results-title">
        <div ref="resultsHead" class="results__head">
          <div class="results__lead">
            <span class="kicker">RESULTS / 检索结果</span>
            <h2 id="search-results-title" class="results__query">
              <span class="results__quote" aria-hidden="true">“</span>{{ activeQuery }}<span class="results__quote" aria-hidden="true">”</span>
            </h2>
          </div>
          <div class="results__stats">
            <div class="results__stat">
              <span class="label">MATCHES / 结果</span>
              <strong>{{ loading || error ? '--' : pad2(total) }}</strong>
            </div>
            <div class="results__stat">
              <span class="label">PAGE / 页码</span>
              <strong>{{ loading || error ? '--' : `${pad2(activePage)} / ${pad2(totalPages)}` }}</strong>
            </div>
          </div>
        </div>

        <div v-if="loading" class="loading-block" role="status" aria-live="polite">
          <span class="spinner" aria-hidden="true"></span>
          <span>SEARCHING / 正在检索 “{{ activeQuery }}”</span>
        </div>

        <div v-else-if="error" class="results__error">
          <div class="notice notice--error results__notice" role="alert">
            <div class="results__notice-text">
              <strong>检索失败</strong>
              <p>{{ errorMessage }}</p>
            </div>
            <button class="btn btn--ghost btn--sm" type="button" @click="retrySearch">
              RETRY / 重试
            </button>
          </div>
          <p class="results__error-hint">
            可以检查关键词后重试，或直接前往
            <RouterLink class="text-link" to="/archive">ARCHIVE</RouterLink>
            浏览全部已发布文章。
          </p>
        </div>

        <div v-else-if="!results.length" class="empty-state results__empty">
          <span class="label">NO MATCH / 未找到匹配文章</span>
          <h3 class="empty-state__title">NOTHING FOUND</h3>
          <p class="empty-state__text">
            没有找到与 “<strong>{{ activeQuery }}</strong>” 匹配的已发布文章。试试更短的关键词、检查拼写，或换一个主题。
          </p>
          <div class="results__empty-actions">
            <button class="btn btn--ghost btn--sm" type="button" @click="clearKeyword()">
              CLEAR QUERY / 清空关键词
            </button>
            <RouterLink class="btn btn--ghost btn--sm" to="/tags">TAGS / 浏览标签</RouterLink>
            <RouterLink class="btn btn--ghost btn--sm" to="/archive">ARCHIVE / 查看归档</RouterLink>
          </div>
          <div v-if="emptySuggestions.length" class="results__suggest">
            <span class="label">TRY / 试试这些标签</span>
            <div class="tag-chips tag-chips--center">
              <RouterLink
                v-for="tag in emptySuggestions"
                :key="tag.name"
                class="tag-chip"
                :to="{ name: 'search', query: { q: tag.name } }"
              >
                <span class="tag-chip__hash" aria-hidden="true">#</span>
                <span class="tag-chip__name">{{ tag.name }}</span>
                <span class="tag-chip__count">{{ pad2(tag.count) }}</span>
              </RouterLink>
            </div>
          </div>
        </div>

        <template v-else>
          <div class="results__bar">
            <span class="label">
              SHOWING {{ pad2(rangeStart) }}–{{ pad2(rangeEnd) }} OF {{ pad2(total) }} MATCHES
            </span>
            <span class="label label--faint">
              SORT: NEWEST FIRST
              <template v-if="blogState.error"> · 评论计数暂不可用</template>
            </span>
          </div>

          <div class="entries-list search-list">
            <RouterLink
              v-for="(post, index) in results"
              :key="post.id"
              class="entry-row"
              :class="{ 'entry-row--lead': index === 0 }"
              :to="{ name: 'article', params: { slug: post.slug } }"
              :aria-label="`阅读《${post.title}》`"
            >
              <span class="entry-row__num">{{ pad2(rowNumber(index)) }}</span>
              <div class="entry-row__body">
                <h3 class="entry-row__title" v-html="highlight(post.title)"></h3>
                <p
                  v-if="summaryOf(post)"
                  class="entry-row__excerpt"
                  v-html="highlight(summaryOf(post))"
                ></p>
                <div v-if="post.tags?.length" class="entry-row__tags">
                  <span
                    v-for="tag in post.tags"
                    :key="tag"
                    class="entry-row__tag"
                  >[ {{ tag }} ]</span>
                </div>
              </div>
              <div class="entry-row__meta">
                <span class="entry-row__date">{{ formatDate(post.created_at) }}</span>
                <span>BY {{ post.author || 'ANONYMOUS' }}</span>
                <span
                  class="entry-row__comments"
                  :class="{ 'entry-row__comments--zero': !commentCount(post.id) }"
                >
                  {{ pad2(commentCount(post.id)) }}
                  {{ commentCount(post.id) === 1 ? 'COMMENT' : 'COMMENTS' }}
                </span>
              </div>
            </RouterLink>
          </div>

          <nav class="pager" aria-label="搜索结果分页">
            <div class="pager__info">
              <span class="pager__page">
                PAGE <strong>{{ pad2(activePage) }}</strong> / {{ pad2(totalPages) }}
              </span>
              <span class="label pager__range">
                {{ pad2(rangeStart) }}–{{ pad2(rangeEnd) }} OF {{ pad2(total) }}
              </span>
            </div>
            <div class="pager__controls">
              <button
                class="pager__btn"
                type="button"
                :disabled="activePage <= 1"
                @click="goToPage(activePage - 1)"
              >
                ← PREV
              </button>
              <template v-for="(page, index) in pageNumbers" :key="`${page}-${index}`">
                <span v-if="page === '…'" class="pager__gap" aria-hidden="true">…</span>
                <button
                  v-else
                  class="pager__btn pager__btn--num"
                  :class="{ 'is-active': page === activePage }"
                  type="button"
                  :aria-current="page === activePage ? 'page' : undefined"
                  :aria-label="`第 ${page} 页`"
                  @click="goToPage(page)"
                >
                  {{ pad2(page) }}
                </button>
              </template>
              <button
                class="pager__btn"
                type="button"
                :disabled="activePage >= totalPages"
                @click="goToPage(activePage + 1)"
              >
                NEXT →
              </button>
            </div>
          </nav>

          <div v-if="refineTags.length" class="refine">
            <div class="refine__head">
              <span class="kicker">REFINE / 换个关键词</span>
              <span class="label label--faint">RELATED TAGS</span>
            </div>
            <div class="tag-chips">
              <RouterLink
                v-for="tag in refineTags"
                :key="tag.name"
                class="tag-chip"
                :to="{ name: 'search', query: { q: tag.name } }"
              >
                <span class="tag-chip__hash" aria-hidden="true">#</span>
                <span class="tag-chip__name">{{ tag.name }}</span>
                <span class="tag-chip__count">{{ pad2(tag.count) }}</span>
              </RouterLink>
            </div>
            <div class="refine__actions">
              <button class="btn btn--ghost btn--sm" type="button" @click="clearKeyword()">
                CLEAR QUERY / 清空
              </button>
              <RouterLink class="btn btn--ghost btn--sm" to="/archive">
                ARCHIVE / 归档 →
              </RouterLink>
            </div>
          </div>
        </template>
      </section>
    </div>
  </main>
</template>

<style scoped>
.page-head__meta strong {
  color: var(--ink);
  font-weight: 500;
  letter-spacing: 0.06em;
}

.search-meta {
  margin-top: 18px;
  gap: 8px 20px;
}

.search-meta__item {
  display: inline-flex;
  align-items: baseline;
  gap: 6px;
  white-space: nowrap;
}

.search-meta__item .dot {
  align-self: center;
  margin-right: 2px;
}

/* ---------- big search box ---------- */

.search-hero {
  margin-bottom: clamp(34px, 4.6vw, 58px);
}

.search-form {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.search-box {
  display: flex;
  align-items: center;
  gap: 12px;
  min-height: 84px;
  padding: 10px 12px 10px 20px;
  border: 1px solid var(--line-strong);
  background: linear-gradient(180deg, rgba(16, 16, 18, 0.94), rgba(10, 10, 12, 0.94));
  transition:
    border-color 0.22s var(--ease),
    background 0.22s var(--ease);
}

.search-box.is-focused {
  border-color: var(--blue-soft);
  background: #0e0e12;
}

.search-box__prompt {
  flex: none;
  font-family: var(--font-mono);
  font-size: 20px;
  line-height: 1;
  color: var(--blue-soft);
  user-select: none;
  transition: color 0.22s var(--ease);
}

.search-box.is-focused .search-box__prompt {
  color: var(--lime);
}

.search-box__input {
  flex: 1;
  min-width: 0;
  height: 56px;
  padding: 0;
  border: 0;
  outline: none;
  background: transparent;
  color: var(--ink);
  font-family: var(--font-body);
  font-size: clamp(20px, 2.7vw, 30px);
  font-weight: 700;
  line-height: 1.2;
  letter-spacing: -0.02em;
  appearance: none;
  -webkit-appearance: none;
}

.search-box__input::placeholder {
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 400;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  color: var(--faint);
}

.search-box__input::-webkit-search-cancel-button,
.search-box__input::-webkit-search-decoration {
  display: none;
  -webkit-appearance: none;
}

.search-box__clear {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex: none;
  width: 34px;
  height: 34px;
  border: 1px solid var(--line);
  background: transparent;
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: 15px;
  line-height: 1;
  transition:
    border-color 0.2s var(--ease),
    color 0.2s var(--ease),
    background 0.2s var(--ease);
}

.search-box__clear:hover {
  border-color: var(--line-strong);
  color: var(--ink);
  background: rgba(242, 240, 234, 0.05);
}

.search-box__submit {
  flex: none;
  min-height: 48px;
  padding: 14px 22px;
  font-size: 11px;
}

.search-hints {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px 22px;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.7;
  letter-spacing: 0.07em;
  text-transform: uppercase;
  color: var(--faint);
}

.search-hints__item {
  display: inline-flex;
  align-items: baseline;
  gap: 6px;
}

.search-hints__item .label {
  color: var(--muted);
  font-size: 9px;
}

.search-hints__item--active {
  color: var(--ink-2);
  text-transform: none;
  letter-spacing: 0.03em;
  overflow-wrap: anywhere;
}

.search-hints__item--active .label {
  color: var(--lime);
}

/* ---------- shared section head ---------- */

.sec-head {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 14px 28px;
  flex-wrap: wrap;
  padding-bottom: 16px;
  border-bottom: 1px solid var(--line);
}

.sec-head__lead {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}

.sec-title {
  display: flex;
  align-items: baseline;
  gap: 14px;
  flex-wrap: wrap;
  margin: 0;
  font-family: var(--font-head);
  font-weight: 400;
  font-size: clamp(28px, 3.4vw, 44px);
  line-height: 0.92;
  letter-spacing: -0.032em;
  text-transform: uppercase;
}

.sec-title__cn {
  font-family: var(--font-body);
  font-weight: 700;
  font-size: clamp(13px, 1.2vw, 16px);
  line-height: 1.4;
  letter-spacing: 0.02em;
  color: var(--muted);
}

.sec-head__note {
  padding-bottom: 4px;
}

/* ---------- guide state ---------- */

.guide__grid {
  display: grid;
  grid-template-columns: minmax(0, 1.15fr) minmax(0, 0.85fr);
  gap: clamp(18px, 2.4vw, 32px);
  align-items: start;
  margin-top: 22px;
}

.guide__panel {
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-width: 0;
  padding: 18px 18px 20px;
  border: 1px solid var(--line);
  background: rgba(13, 13, 15, 0.72);
}

.panel-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding-bottom: 12px;
  border-bottom: 1px solid var(--line-soft);
}

.guide__all {
  color: var(--blue-soft);
  transition: color 0.2s var(--ease);
}

.guide__all:hover {
  color: var(--ink);
}

.guide__note {
  margin: 0;
  color: var(--muted);
  font-size: 12px;
  line-height: 1.85;
}

.guide__loading {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 16px 0;
  color: var(--muted);
}

.guide__loading .spinner {
  width: 14px;
  height: 14px;
  border-width: 1.5px;
}

.guide__fallback {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 10px;
  padding: 12px 13px;
  border: 1px solid rgba(255, 106, 94, 0.32);
  background: rgba(255, 106, 94, 0.06);
}

.guide__fallback p {
  margin: 0;
  color: var(--ink-2);
  font-size: 12px;
  line-height: 1.75;
}

.guide__actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: auto;
  padding-top: 4px;
}

/* tag chips (case preserved: Rust / rust are different tags) */

.tag-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.tag-chips--center {
  justify-content: center;
}

.tag-chip {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 7px 10px;
  border: 1px solid var(--line);
  background: rgba(13, 13, 15, 0.72);
  font-family: var(--font-mono);
  font-size: 10px;
  line-height: 1.3;
  letter-spacing: 0.02em;
  color: var(--ink-2);
  transition:
    border-color 0.2s var(--ease),
    color 0.2s var(--ease),
    background 0.2s var(--ease);
}

.tag-chip:hover {
  border-color: var(--ink);
  color: var(--ink);
  background: rgba(242, 240, 234, 0.05);
}

.tag-chip__hash {
  color: var(--blue-soft);
  transition: color 0.2s var(--ease);
}

.tag-chip:hover .tag-chip__hash {
  color: var(--lime);
}

.tag-chip__count {
  margin-left: 1px;
  padding-left: 7px;
  border-left: 1px solid var(--line-soft);
  font-size: 9px;
  color: var(--faint);
}

/* latest entries list */

.latest-list {
  display: flex;
  flex-direction: column;
}

.latest-row {
  display: flex;
  align-items: baseline;
  gap: 12px;
  padding: 11px 2px;
  border-bottom: 1px solid var(--line-soft);
  transition:
    background 0.2s var(--ease),
    padding 0.2s var(--ease);
}

.latest-list li:last-child .latest-row {
  border-bottom: 0;
}

.latest-row:hover {
  padding-left: 7px;
  padding-right: 7px;
  background: rgba(242, 240, 234, 0.04);
}

.latest-row__num {
  flex: none;
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.06em;
  color: var(--faint);
  transition: color 0.2s var(--ease);
}

.latest-row:hover .latest-row__num {
  color: var(--blue-soft);
}

.latest-row__body {
  display: flex;
  flex-direction: column;
  gap: 4px;
  flex: 1;
  min-width: 0;
}

.latest-row__title {
  font-size: 15px;
  font-weight: 700;
  line-height: 1.45;
  letter-spacing: -0.01em;
  color: var(--ink);
  overflow-wrap: anywhere;
  transition: color 0.2s var(--ease);
}

.latest-row:hover .latest-row__title {
  color: #fff;
}

.latest-row__meta {
  display: flex;
  flex-wrap: wrap;
  gap: 3px 10px;
  font-family: var(--font-mono);
  font-size: 8.5px;
  line-height: 1.6;
  letter-spacing: 0.04em;
  color: var(--faint);
}

.latest-row__go {
  flex: none;
  font-family: var(--font-mono);
  font-size: 11px;
  line-height: 1.4;
  color: var(--faint);
  transition:
    color 0.2s var(--ease),
    transform 0.24s var(--ease);
}

.latest-row:hover .latest-row__go {
  color: var(--lime);
  transform: translate(2px, -2px);
}

/* ---------- results ---------- */

.results {
  min-height: 40vh;
}

.results__head {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 18px 28px;
  flex-wrap: wrap;
  padding-bottom: 18px;
  border-bottom: 1px solid var(--line);
  scroll-margin-top: calc(var(--header-h) + 20px);
}

.results__lead {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
  max-width: 100%;
}

.results__query {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  margin: 0;
  font-family: var(--font-body);
  font-weight: 800;
  font-size: clamp(28px, 4.4vw, 56px);
  line-height: 1.14;
  letter-spacing: -0.03em;
  color: var(--ink);
  overflow-wrap: anywhere;
  word-break: break-word;
}

.results__quote {
  font-family: var(--font-body);
  font-weight: 700;
  color: var(--faint);
}

.results__stats {
  display: flex;
  align-items: flex-end;
  gap: clamp(18px, 2.6vw, 34px);
  padding-bottom: 4px;
}

.results__stat {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 7px;
}

.results__stat strong {
  font-family: var(--font-head);
  font-weight: 400;
  font-size: clamp(22px, 2.2vw, 30px);
  line-height: 1;
  letter-spacing: -0.02em;
  color: var(--ink);
  white-space: nowrap;
}

.results__stat:first-child strong {
  color: var(--lime);
}

.results__error {
  margin-top: 24px;
}

.results__notice {
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
}

.results__notice-text {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.results__notice-text strong {
  color: var(--ink);
  font-size: 13px;
}

.results__notice-text p {
  margin: 0;
  color: var(--muted);
  font-size: 12px;
  line-height: 1.7;
}

.results__error-hint {
  margin: 12px 0 0;
  color: var(--faint);
  font-size: 12px;
  line-height: 1.8;
}

.results__empty {
  margin-top: 24px;
  gap: 12px;
}

.results__empty-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 8px;
  margin-top: 4px;
}

.results__suggest {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  width: 100%;
  max-width: 620px;
  margin-top: 6px;
  padding-top: 16px;
  border-top: 1px solid var(--line-soft);
}

.results__bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px 20px;
  flex-wrap: wrap;
  padding: 13px 0 11px;
}

.search-list {
  border-bottom-color: var(--line);
}

:deep(.search-hl) {
  background: var(--blue);
  color: #fff;
  padding: 0 2px;
  -webkit-box-decoration-break: clone;
  box-decoration-break: clone;
}

/* pagination */

.pager {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px 24px;
  flex-wrap: wrap;
  padding-top: 20px;
}

.pager__info {
  display: flex;
  align-items: baseline;
  gap: 8px 16px;
  flex-wrap: wrap;
}

.pager__page {
  font-family: var(--font-mono);
  font-size: 10px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--muted);
}

.pager__page strong {
  margin: 0 2px;
  font-family: var(--font-head);
  font-weight: 400;
  font-size: 22px;
  line-height: 1;
  letter-spacing: 0;
  color: var(--ink);
}

.pager__controls {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
}

.pager__btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 40px;
  height: 40px;
  padding: 0 12px;
  border: 1px solid var(--line);
  background: transparent;
  color: var(--ink-2);
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  transition:
    border-color 0.2s var(--ease),
    color 0.2s var(--ease),
    background 0.2s var(--ease);
}

.pager__btn:hover:not(:disabled) {
  border-color: var(--ink);
  color: var(--ink);
  background: rgba(242, 240, 234, 0.05);
}

.pager__btn:disabled {
  opacity: 0.35;
  cursor: not-allowed;
}

.pager__btn.is-active {
  border-color: var(--ink);
  background: var(--ink);
  color: var(--bg);
}

.pager__btn.is-active:hover {
  background: var(--ink);
  border-color: var(--ink);
  color: var(--bg);
}

.pager__btn--num {
  min-width: 40px;
  padding: 0 8px;
}

.pager__gap {
  padding: 0 2px;
  font-family: var(--font-mono);
  font-size: 10px;
  color: var(--faint);
}

/* refine strip */

.refine {
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-top: clamp(30px, 4vw, 48px);
  padding-top: 18px;
  border-top: 1px solid var(--line);
}

.refine__head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
}

.refine__actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

/* ---------- responsive ---------- */

@media (max-width: 900px) {
  .guide__grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

@media (max-width: 760px) {
  .search-meta {
    gap: 6px 16px;
  }
  .search-box {
    flex-wrap: wrap;
    min-height: 0;
    gap: 10px;
    padding: 13px 12px;
  }
  .search-box__prompt {
    font-size: 16px;
  }
  .search-box__input {
    height: 40px;
    font-size: 20px;
  }
  .search-box__clear {
    width: 30px;
    height: 30px;
  }
  .search-box__submit {
    flex: 1 1 100%;
    min-height: 44px;
  }
  .search-hints {
    gap: 5px 16px;
  }
  .guide__panel {
    padding: 15px 14px 17px;
  }
  .results__head {
    align-items: flex-start;
    gap: 14px;
    padding-bottom: 14px;
  }
  .results__stats {
    align-items: flex-start;
    padding-bottom: 0;
    gap: 24px;
  }
  .results__stat {
    align-items: flex-start;
  }
  .results__query {
    font-size: clamp(26px, 7.4vw, 40px);
  }
  .results__empty {
    padding: 36px 16px;
  }
  .pager {
    flex-direction: column;
    align-items: stretch;
    gap: 12px;
  }
  .pager__controls {
    justify-content: space-between;
  }
  .pager__btn {
    flex: 1;
  }
  .pager__btn--num {
    flex: 0 0 40px;
  }
}

@media (max-width: 420px) {
  .latest-row__meta span:last-child {
    display: none;
  }
  .results__empty-actions .btn {
    flex: 1 1 100%;
  }
}
</style>
