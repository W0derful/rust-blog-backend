<script setup>
import { computed, onMounted } from 'vue'
import { blogState, commentCount, loadBlog } from '../stores/blog'
import {
  formatDate,
  formatMonthKey,
  formatMonthLabel,
  formatYear,
  pad2,
} from '../utils/format'

const MONTH_NAMES = [
  'JAN',
  'FEB',
  'MAR',
  'APR',
  'MAY',
  'JUN',
  'JUL',
  'AUG',
  'SEP',
  'OCT',
  'NOV',
  'DEC',
]

const ready = computed(() => blogState.ready)
const loading = computed(() => blogState.loading)
const error = computed(() => blogState.error)

const showLoading = computed(() => !ready.value && (loading.value || !error.value))
const showError = computed(() => !ready.value && !loading.value && Boolean(error.value))
const errorMessage = computed(
  () =>
    error.value?.message ||
    '无法连接后端服务，请确认 Rust 后端已在 127.0.0.1:3000 启动。',
)

/**
 * Published posts only, newest first. Equal timestamps fall back to ascending
 * id, the same deterministic tie-break the shared store uses for the home list.
 */
const sortedPublished = computed(() =>
  [...blogState.published].sort(
    (a, b) =>
      String(b.created_at || '').localeCompare(String(a.created_at || '')) ||
      Number(a.id) - Number(b.id),
  ),
)

const total = computed(() => sortedPublished.value.length)

/** Group into year → month, with a global archive number (01 = newest). */
const archiveYears = computed(() => {
  const years = []
  const yearMap = new Map()

  sortedPublished.value.forEach((post, index) => {
    const year = formatYear(post.created_at) || '—'
    const monthKey = formatMonthKey(post.created_at) || '—'

    let yearEntry = yearMap.get(year)
    if (!yearEntry) {
      yearEntry = { year, posts: [], months: [], monthMap: new Map() }
      yearMap.set(year, yearEntry)
      years.push(yearEntry)
    }

    const entry = {
      post,
      index: index + 1,
      comments: commentCount(post.id),
    }
    yearEntry.posts.push(entry)

    let monthEntry = yearEntry.monthMap.get(monthKey)
    if (!monthEntry) {
      const monthNumber = Number(monthKey.split('-')[1]) || 0
      monthEntry = {
        key: monthKey,
        label: formatMonthLabel(post.created_at) || monthKey,
        en: MONTH_NAMES[monthNumber - 1] || '',
        posts: [],
      }
      yearEntry.monthMap.set(monthKey, monthEntry)
      yearEntry.months.push(monthEntry)
    }
    monthEntry.posts.push(entry)
  })

  return years.map((yearEntry) => ({
    year: yearEntry.year,
    count: yearEntry.posts.length,
    monthCount: yearEntry.months.length,
    latest: yearEntry.posts[0],
    months: yearEntry.months.map((month) => ({
      ...month,
      count: month.posts.length,
    })),
  }))
})

const monthTotal = computed(() =>
  archiveYears.value.reduce((sum, year) => sum + year.monthCount, 0),
)

const totalComments = computed(() =>
  sortedPublished.value.reduce((sum, post) => sum + commentCount(post.id), 0),
)

const authorCount = computed(() => {
  const names = new Set()
  for (const post of sortedPublished.value) {
    if (post.author) names.add(post.author)
  }
  return names.size
})

const yearSpan = computed(() => {
  const years = archiveYears.value
  if (!years.length) return '—'
  if (years.length === 1) return years[0].year
  return `${years[years.length - 1].year} — ${years[0].year}`
})

const dateRange = computed(() => {
  const list = sortedPublished.value
  if (!list.length) return '—'
  const newest = formatDate(list[0].created_at) || '—'
  const oldest = formatDate(list[list.length - 1].created_at) || '—'
  return `${oldest} — ${newest}`
})

function authorOf(post) {
  return post?.author?.trim() || 'ANONYMOUS'
}

function retry() {
  loadBlog({ force: true }).catch(() => {})
}

onMounted(() => {
  loadBlog().catch(() => {})
})
</script>

<template>
  <main class="page">
    <div class="container">
      <header class="page-head">
        <div class="page-head__top">
          <span class="kicker">ARCHIVE / 02 — TIMELINE</span>
          <span class="page-head__meta">
            <span>CRATE · ARCHIVE LEDGER</span>
            <span v-if="ready">SORT: NEWEST FIRST</span>
            <span v-else>LOADING…</span>
          </span>
        </div>
        <h1 class="page-head__title">ARCHIVE</h1>
        <p class="page-head__sub">
          <strong>归档</strong>
          <span>全部已发布文章的时间索引 — 按年份与月份分组，从最新归档倒序排列；草稿不会出现在这里。</span>
        </p>
        <div class="page-head__meta arch-meta">
          <template v-if="ready">
            <span class="arch-meta__item">
              <i class="dot" aria-hidden="true"></i>
              TOTAL ENTRIES <strong>{{ pad2(total) }}</strong>
            </span>
            <span class="arch-meta__item">YEAR RANGE <strong>{{ yearSpan }}</strong></span>
            <span class="arch-meta__item">DATE RANGE <strong>{{ dateRange }}</strong></span>
            <span class="arch-meta__item">MONTHS <strong>{{ pad2(monthTotal) }}</strong></span>
            <span class="arch-meta__item">COMMENTS <strong>{{ pad2(totalComments) }}</strong></span>
          </template>
          <span v-else class="arch-meta__item">PREPARING ARCHIVE LEDGER…</span>
        </div>
      </header>

      <div v-if="showLoading" class="loading-block" role="status" aria-live="polite">
        <span class="spinner" aria-hidden="true"></span>
        <span>LOADING ARCHIVE / 正在整理归档</span>
      </div>

      <div v-else-if="showError" class="arch-state">
        <div class="notice notice--error arch-state__notice" role="alert">
          <div class="arch-state__text">
            <strong>归档加载失败</strong>
            <p>{{ errorMessage }}</p>
          </div>
          <button class="btn btn--ghost btn--sm" type="button" @click="retry">
            RETRY / 重试
          </button>
        </div>
      </div>

      <div v-else-if="ready && !total" class="empty-state">
        <span class="label">NO PUBLISHED ENTRIES / 暂无已发布文章</span>
        <h2 class="empty-state__title">ARCHIVE EMPTY</h2>
        <p class="empty-state__text">
          还没有已发布的文章进入归档。草稿不会在这里显示；发布后会按年月自动归位。
        </p>
        <div class="arch-state__actions">
          <RouterLink class="btn btn--ghost btn--sm" to="/">返回 INDEX</RouterLink>
          <RouterLink class="btn btn--ghost btn--sm" to="/tags">浏览 TAGS</RouterLink>
        </div>
      </div>

      <div v-else-if="ready" class="arch-layout">
        <aside class="arch-rail" aria-label="归档导航">
          <div class="arch-rail__block">
            <span class="label">YEAR INDEX / 年份索引</span>
            <ul class="year-nav">
              <li v-for="year in archiveYears" :key="year.year">
                <RouterLink
                  class="year-nav__item"
                  :to="{ name: 'archive', hash: `#year-${year.year}` }"
                  :aria-label="`跳转到 ${year.year} 年归档`"
                >
                  <span class="year-nav__year">{{ year.year }}</span>
                  <span class="year-nav__count">{{ pad2(year.count) }} ENTRIES</span>
                </RouterLink>
              </li>
            </ul>
          </div>

          <div class="arch-rail__block">
            <span class="label">SUMMARY / 概览</span>
            <dl class="arch-summary">
              <div class="arch-summary__row">
                <dt>ENTRIES</dt>
                <dd>{{ pad2(total) }}</dd>
              </div>
              <div class="arch-summary__row">
                <dt>MONTHS</dt>
                <dd>{{ pad2(monthTotal) }}</dd>
              </div>
              <div class="arch-summary__row">
                <dt>COMMENTS</dt>
                <dd>{{ pad2(totalComments) }}</dd>
              </div>
              <div class="arch-summary__row">
                <dt>AUTHORS</dt>
                <dd>{{ pad2(authorCount) }}</dd>
              </div>
            </dl>
            <p class="arch-rail__note">
              仅收录 <code>published</code> 状态的文章；草稿与未发布条目不会进入归档。
            </p>
          </div>

          <div class="arch-rail__stamp">
            <span class="label">REF. NO.</span>
            <span>ARCHIVE / {{ yearSpan }}</span>
            <span>NEWEST → OLDEST</span>
          </div>
        </aside>

        <div class="arch-main">
          <section
            v-for="year in archiveYears"
            :id="`year-${year.year}`"
            :key="year.year"
            class="year-block"
            :aria-labelledby="`year-title-${year.year}`"
          >
            <header class="year-head">
              <div class="year-head__title">
                <span class="kicker">YEAR / 年份</span>
                <h2 :id="`year-title-${year.year}`" class="year-head__num">{{ year.year }}</h2>
              </div>
              <div class="year-head__meta">
                <span class="year-head__stat">
                  <strong>{{ pad2(year.count) }}</strong> ENTRIES
                </span>
                <span class="year-head__stat">
                  <strong>{{ pad2(year.monthCount) }}</strong> MONTHS
                </span>
                <span class="year-head__stat year-head__stat--muted">
                  LATEST {{ formatDate(year.latest.post.created_at) }}
                </span>
              </div>
            </header>

            <div v-for="month in year.months" :key="month.key" class="month-block">
              <div class="month-head">
                <h3 class="month-head__label">
                  {{ month.label }}
                  <span v-if="month.en" class="month-head__en">{{ month.en }}</span>
                </h3>
                <span class="month-head__count">
                  {{ pad2(month.count) }} {{ month.count === 1 ? 'ENTRY' : 'ENTRIES' }}
                </span>
              </div>

              <div class="arch-cols" aria-hidden="true">
                <span>NO.</span>
                <span>DATE</span>
                <span>TITLE &amp; TAGS</span>
                <span>AUTHOR</span>
                <span>COMMENTS</span>
                <span></span>
              </div>

              <ol class="arch-list">
                <li v-for="entry in month.posts" :key="entry.post.id">
                  <RouterLink
                    class="arch-row"
                    :class="{ 'arch-row--lead': entry.index === 1 }"
                    :to="{ name: 'article', params: { slug: entry.post.slug } }"
                    :aria-label="`阅读《${entry.post.title}》`"
                  >
                    <span class="arch-row__num">{{ pad2(entry.index) }}</span>
                    <span class="arch-row__body">
                      <span class="arch-row__title">{{ entry.post.title }}</span>
                      <span v-if="entry.post.excerpt" class="arch-row__excerpt">
                        {{ entry.post.excerpt }}
                      </span>
                      <span v-if="entry.post.tags?.length" class="arch-row__tags">
                        <span
                          v-for="tag in entry.post.tags"
                          :key="tag"
                          class="arch-row__tag"
                        >[ {{ tag }} ]</span>
                      </span>
                    </span>
                    <span class="arch-row__meta">
                      <span class="arch-row__date">{{ formatDate(entry.post.created_at) }}</span>
                      <span class="arch-row__author">
                        <span class="arch-row__by">BY</span>
                        {{ authorOf(entry.post) }}
                      </span>
                      <span
                        class="arch-row__comments"
                        :class="{ 'arch-row__comments--zero': !entry.comments }"
                      >
                        {{ pad2(entry.comments) }} {{ entry.comments === 1 ? 'COMMENT' : 'COMMENTS' }}
                      </span>
                    </span>
                    <span class="arch-row__go" aria-hidden="true">↗</span>
                  </RouterLink>
                </li>
              </ol>
            </div>
          </section>

          <div class="arch-foot">
            <span class="label">END OF ARCHIVE / 归档到此为止</span>
            <div class="arch-foot__actions">
              <RouterLink class="btn btn--ghost btn--sm" to="/search">SEARCH / 检索 →</RouterLink>
              <RouterLink class="btn btn--ghost btn--sm" to="/tags">TAGS / 标签 →</RouterLink>
            </div>
          </div>
        </div>
      </div>
    </div>
  </main>
</template>

<style scoped>
.page-head__meta strong {
  color: var(--ink);
  font-weight: 500;
  letter-spacing: 0.06em;
}

.arch-meta {
  margin-top: 18px;
  gap: 8px 20px;
}

.arch-meta__item {
  display: inline-flex;
  align-items: baseline;
  gap: 6px;
  white-space: nowrap;
}

.arch-meta__item .dot {
  align-self: center;
  margin-right: 2px;
}

/* ---------- state panels ---------- */

.arch-state__notice {
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
}

.arch-state__text {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.arch-state__text strong {
  color: var(--ink);
  font-size: 13px;
}

.arch-state__text p {
  margin: 0;
  color: var(--muted);
  font-size: 12px;
  line-height: 1.7;
}

.arch-state__actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

/* ---------- layout: sticky rail + ledger ---------- */

.arch-layout {
  display: grid;
  grid-template-columns: 200px minmax(0, 1fr);
  gap: clamp(28px, 4vw, 64px);
  align-items: start;
}

.arch-rail {
  position: sticky;
  top: calc(var(--header-h) + 26px);
  align-self: start;
  display: flex;
  flex-direction: column;
  gap: 26px;
  min-width: 0;
}

.arch-rail__block {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}

.year-nav {
  border-top: 1px solid var(--line);
}

.year-nav__item {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  padding: 10px 2px;
  border-bottom: 1px solid var(--line-soft);
  transition:
    background 0.2s var(--ease),
    padding 0.2s var(--ease);
}

.year-nav__item:hover {
  padding-left: 7px;
  background: rgba(242, 240, 234, 0.04);
}

.year-nav__year {
  font-family: var(--font-head);
  font-size: 22px;
  line-height: 1;
  letter-spacing: -0.02em;
  color: var(--ink);
}

.year-nav__count {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.06em;
  color: var(--faint);
  white-space: nowrap;
  transition: color 0.2s var(--ease);
}

.year-nav__item:hover .year-nav__count {
  color: var(--lime);
}

.arch-summary {
  display: flex;
  flex-direction: column;
  margin: 0;
  border-top: 1px solid var(--line);
}

.arch-summary__row {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  padding: 8px 2px;
  border-bottom: 1px solid var(--line-soft);
}

.arch-summary__row dt {
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.08em;
  color: var(--faint);
}

.arch-summary__row dd {
  margin: 0;
  font-family: var(--font-head);
  font-size: 18px;
  line-height: 1;
  letter-spacing: -0.01em;
  color: var(--ink);
}

.arch-rail__note {
  margin: 2px 0 0;
  font-size: 11px;
  line-height: 1.8;
  color: var(--faint);
}

.arch-rail__note code {
  font-family: var(--font-mono);
  font-size: 10px;
  color: var(--ink-2);
  background: rgba(242, 240, 234, 0.06);
  padding: 1px 4px;
}

.arch-rail__stamp {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding-top: 14px;
  border-top: 1px solid var(--line-soft);
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.08em;
  color: var(--faint);
}

/* ---------- year / month headings ---------- */

.arch-main {
  min-width: 0;
}

.year-block {
  scroll-margin-top: calc(var(--header-h) + 26px);
}

.year-block + .year-block {
  margin-top: clamp(44px, 6vw, 80px);
}

.year-head {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 16px 28px;
  flex-wrap: wrap;
  padding-bottom: 16px;
  border-bottom: 1px solid var(--line);
}

.year-head__title {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}

.year-head__num {
  margin: 0;
  font-family: var(--font-display);
  font-weight: 400;
  font-size: clamp(84px, 11vw, 152px);
  line-height: 0.78;
  letter-spacing: 0.004em;
  color: var(--ink);
}

.year-head__meta {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 5px;
  padding-bottom: 8px;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.6;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--muted);
  white-space: nowrap;
}

.year-head__stat strong {
  color: var(--ink);
  font-weight: 500;
  font-size: 11px;
}

.year-head__stat--muted {
  color: var(--faint);
}

.month-block {
  margin-top: 26px;
}

.month-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px 18px;
  flex-wrap: wrap;
  padding: 8px 6px 12px;
}

.month-head__label {
  display: inline-flex;
  align-items: baseline;
  gap: 10px;
  margin: 0;
  font-family: var(--font-head);
  font-weight: 400;
  font-size: clamp(17px, 1.7vw, 22px);
  line-height: 1.1;
  letter-spacing: -0.01em;
  color: var(--ink);
  white-space: nowrap;
}

.month-head__label::before {
  content: '';
  align-self: center;
  width: 6px;
  height: 6px;
  background: var(--blue);
  flex: none;
}

.month-head__en {
  font-family: var(--font-mono);
  font-size: 9px;
  font-weight: 400;
  letter-spacing: 0.1em;
  color: var(--blue-soft);
}

.month-head__count {
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  color: var(--faint);
}

/* ---------- ledger table ---------- */

.arch-cols,
.arch-row {
  display: grid;
  grid-template-columns: 48px 96px minmax(0, 1fr) 112px 96px 20px;
  column-gap: 16px;
}

.arch-cols {
  align-items: center;
  padding: 8px 6px 9px;
  border-bottom: 1px solid var(--line);
  font-family: var(--font-mono);
  font-size: 8px;
  line-height: 1.4;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  color: var(--faint);
}

.arch-list {
  border-bottom: 1px solid var(--line);
}

.arch-row {
  align-items: start;
  padding: 17px 6px 16px;
  border-bottom: 1px solid var(--line-soft);
  color: inherit;
  text-decoration: none;
  transition: background 0.26s var(--ease);
}

.arch-list li:last-child .arch-row {
  border-bottom: 0;
}

.arch-row:hover {
  background: linear-gradient(90deg, rgba(242, 240, 234, 0.05), transparent 80%);
}

.arch-row__num {
  grid-column: 1;
  grid-row: 1;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  margin-top: 1px;
  font-family: var(--font-body);
  font-size: 15px;
  font-weight: 700;
  line-height: 1;
  letter-spacing: -0.02em;
  color: var(--faint);
  transition:
    background 0.22s var(--ease),
    color 0.22s var(--ease);
}

.arch-row--lead .arch-row__num,
.arch-row:hover .arch-row__num {
  background: var(--ink);
  color: var(--bg);
}

.arch-row__body {
  grid-column: 3;
  grid-row: 1;
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.arch-row__title {
  display: block;
  font-size: clamp(17px, 1.55vw, 22px);
  font-weight: 700;
  line-height: 1.35;
  letter-spacing: -0.012em;
  color: var(--ink);
  overflow-wrap: anywhere;
  transition: color 0.2s var(--ease);
}

.arch-row:hover .arch-row__title {
  color: #fff;
}

.arch-row__excerpt {
  display: -webkit-box;
  -webkit-line-clamp: 1;
  -webkit-box-orient: vertical;
  overflow: hidden;
  margin-top: 5px;
  color: var(--muted);
  font-size: 12px;
  line-height: 1.7;
}

.arch-row__tags {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 10px;
  margin-top: 8px;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.6;
  letter-spacing: 0.05em;
  color: var(--faint);
}

.arch-row__tag {
  color: var(--muted);
  transition: color 0.2s var(--ease);
}

.arch-row:hover .arch-row__tag {
  color: var(--ink-2);
}

.arch-row__meta {
  display: contents;
}

.arch-row__date {
  grid-column: 2;
  grid-row: 1;
  padding-top: 7px;
  font-family: var(--font-mono);
  font-size: 10px;
  line-height: 1.5;
  letter-spacing: 0.02em;
  color: var(--ink-2);
  white-space: nowrap;
}

.arch-row__author {
  grid-column: 4;
  grid-row: 1;
  padding-top: 7px;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.6;
  letter-spacing: 0.04em;
  color: var(--muted);
  overflow-wrap: anywhere;
}

.arch-row__by {
  margin-right: 3px;
  color: var(--faint);
}

.arch-row__comments {
  grid-column: 5;
  grid-row: 1;
  padding-top: 7px;
  justify-self: start;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.6;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--blue-soft);
  white-space: nowrap;
}

.arch-row__comments--zero {
  color: var(--faint);
}

.arch-row__go {
  grid-column: 6;
  grid-row: 1;
  padding-top: 7px;
  justify-self: end;
  font-family: var(--font-mono);
  font-size: 12px;
  line-height: 1.4;
  color: var(--faint);
  transition:
    color 0.2s var(--ease),
    transform 0.24s var(--ease);
}

.arch-row:hover .arch-row__go {
  color: var(--lime);
  transform: translate(2px, -2px);
}

/* ---------- footer ---------- */

.arch-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px 24px;
  flex-wrap: wrap;
  margin-top: clamp(36px, 5vw, 64px);
  padding-top: 22px;
  border-top: 1px solid var(--line);
}

.arch-foot__actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

/* ---------- responsive ---------- */

@media (max-width: 1080px) {
  .arch-layout {
    grid-template-columns: minmax(0, 1fr);
  }
  .arch-rail {
    display: none;
  }
}

@media (max-width: 980px) {
  .arch-cols,
  .arch-row {
    grid-template-columns: 42px 90px minmax(0, 1fr) 96px 86px 18px;
    column-gap: 12px;
  }
  .arch-row__num {
    width: 30px;
    height: 30px;
    font-size: 14px;
  }
}

@media (max-width: 760px) {
  .arch-meta {
    gap: 6px 16px;
  }
  .year-head {
    align-items: flex-start;
    gap: 12px;
  }
  .year-head__num {
    font-size: clamp(64px, 22vw, 108px);
  }
  .year-head__meta {
    flex-direction: row;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 14px;
    padding-bottom: 2px;
    white-space: normal;
  }
  .month-block {
    margin-top: 22px;
  }
  .month-head {
    padding: 6px 4px 10px;
  }
  .arch-cols {
    display: none;
  }
  .arch-list {
    border-bottom: 0;
  }
  .arch-row {
    grid-template-columns: 34px minmax(0, 1fr);
    column-gap: 12px;
    row-gap: 9px;
    padding: 16px 4px 15px 2px;
  }
  .arch-row__num {
    width: 30px;
    height: 30px;
    font-size: 14px;
    grid-column: 1;
    grid-row: 1;
  }
  .arch-row__body {
    grid-column: 2;
    grid-row: 1;
  }
  .arch-row__meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
    grid-column: 2;
    grid-row: 2;
  }
  .arch-row__date,
  .arch-row__author,
  .arch-row__comments {
    padding-top: 0;
    grid-column: auto;
    grid-row: auto;
  }
  .arch-row__date {
    font-size: 9px;
  }
  .arch-row__go {
    display: none;
  }
  .arch-row__excerpt {
    -webkit-line-clamp: 2;
    margin-top: 4px;
  }
  .arch-row__tags {
    margin-top: 7px;
  }
  .arch-list li:last-child .arch-row {
    border-bottom: 1px solid var(--line-soft);
  }
  .arch-foot {
    margin-top: 34px;
  }
}

@media (max-width: 420px) {
  .year-head__num {
    font-size: 70px;
  }
  .month-head__count {
    font-size: 8px;
  }
}
</style>
