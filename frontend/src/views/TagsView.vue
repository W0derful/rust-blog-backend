<script setup>
import { computed, onMounted } from 'vue'
import { blogState, blogStats, loadBlog } from '../stores/blog'
import { pad2 } from '../utils/format'

const tags = computed(() => blogState.tags)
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

/** All tags, strongest signal first; ties resolved alphabetically (zh-CN). */
const rankedTags = computed(() =>
  [...tags.value]
    .map((tag) => ({ name: tag.name, count: Number(tag.count) || 0 }))
    .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name, 'zh-CN')),
)

const overview = computed(() => {
  const list = rankedTags.value
  const total = list.length
  const active = list.filter((tag) => tag.count > 0).length
  const assignments = list.reduce((sum, tag) => sum + tag.count, 0)
  const maxCount = list.reduce((max, tag) => Math.max(max, tag.count), 0)
  return {
    total,
    active,
    dormant: total - active,
    assignments,
    maxCount,
    top: list[0] || { name: '—', count: 0 },
  }
})

const topTags = computed(() => rankedTags.value.slice(0, 6))

/** Frequency buckets — how many tags sit at each usage level. */
const distribution = computed(() => {
  const buckets = [
    { key: '5+', label: '05+ ENTRIES', test: (count) => count >= 5 },
    { key: '3-4', label: '03–04 ENTRIES', test: (count) => count >= 3 && count <= 4 },
    { key: '2', label: '02 ENTRIES', test: (count) => count === 2 },
    { key: '1', label: '01 ENTRY', test: (count) => count === 1 },
    { key: '0', label: '00 ENTRIES', test: (count) => count === 0 },
  ]
  const rows = buckets.map((bucket) => ({
    key: bucket.key,
    label: bucket.label,
    tags: rankedTags.value.filter((tag) => bucket.test(tag.count)).length,
  }))
  const max = rows.reduce((peak, row) => Math.max(peak, row.tags), 0) || 1
  return rows
    .filter((row) => row.tags > 0)
    .map((row) => ({ ...row, width: `${Math.round((row.tags / max) * 100)}%` }))
})

function barWidth(count) {
  if (!overview.value.maxCount) return '0%'
  return `${Math.max(0, Math.round((count / overview.value.maxCount) * 100))}%`
}

function share(count) {
  if (!overview.value.assignments) return '0.0%'
  return `${((count / overview.value.assignments) * 100).toFixed(1)}%`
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
          <span class="kicker">INDEX / 01 — TAGS</span>
          <span class="page-head__meta">
            <span>CRATE · TAG INDEX</span>
            <span v-if="ready">SORT: ENTRY COUNT</span>
            <span v-else>LOADING…</span>
          </span>
        </div>
        <h1 class="page-head__title">TAGS</h1>
        <p class="page-head__sub">
          <strong>标签索引</strong>
          <span>按主题翻阅技术档案 — 每个标签都是一条回到 INDEX 的检索路径。</span>
        </p>
        <div class="page-head__meta tags-meta">
          <template v-if="ready">
            <span class="tags-meta__item">
              <i class="dot" aria-hidden="true"></i>
              TOTAL TAGS <strong>{{ pad2(overview.total) }}</strong>
            </span>
            <span class="tags-meta__item">ACTIVE <strong>{{ pad2(overview.active) }}</strong></span>
            <span class="tags-meta__item">UNUSED <strong>{{ pad2(overview.dormant) }}</strong></span>
            <span class="tags-meta__item">ASSIGNMENTS <strong>{{ pad2(overview.assignments) }}</strong></span>
            <span class="tags-meta__item">PUBLISHED <strong>{{ pad2(blogStats.publishedCount) }}</strong></span>
          </template>
          <span v-else class="tags-meta__item">PREPARING TAG INDEX…</span>
        </div>
      </header>

      <div v-if="showLoading" class="loading-block" role="status" aria-live="polite">
        <span class="spinner" aria-hidden="true"></span>
        <span>LOADING TAGS / 正在加载标签索引</span>
      </div>

      <div v-else-if="showError" class="tags-state">
        <div class="notice notice--error tags-state__notice" role="alert">
          <div class="tags-state__text">
            <strong>标签索引加载失败</strong>
            <p>{{ errorMessage }}</p>
          </div>
          <button class="btn btn--ghost btn--sm" type="button" @click="retry">
            RETRY / 重试
          </button>
        </div>
      </div>

      <div v-else-if="ready && !rankedTags.length" class="empty-state">
        <span class="label">NO TAGS / 暂无标签</span>
        <h2 class="empty-state__title">TAG INDEX EMPTY</h2>
        <p class="empty-state__text">
          标签库目前为空。等第一篇文章带上标签后，这里会自动生成索引。
        </p>
        <RouterLink class="btn btn--ghost btn--sm" to="/">返回 INDEX</RouterLink>
      </div>

      <template v-else-if="ready">
        <section v-if="topTags.length" class="tag-overview" aria-labelledby="tags-top-title">
          <div class="sec-head">
            <div class="sec-head__lead">
              <span class="kicker">SIGNAL / 高频标签</span>
              <h2 id="tags-top-title" class="sec-title">
                TOP TAGS
                <span class="sec-title__cn">热门标签</span>
              </h2>
            </div>
            <span class="label sec-head__note">RANKED BY ENTRY COUNT · TOP 06</span>
          </div>

          <div class="tag-overview__grid">
            <ol class="top-list">
              <li v-for="(tag, index) in topTags" :key="tag.name">
                <RouterLink
                  class="top-row"
                  :to="{ path: '/', query: { tag: tag.name } }"
                  :aria-label="`查看标签 ${tag.name} 的全部文章`"
                >
                  <span class="top-row__rank">{{ pad2(index + 1) }}</span>
                  <span class="top-row__name">{{ tag.name }}</span>
                  <span class="top-row__bar" aria-hidden="true">
                    <i :style="{ width: barWidth(tag.count) }"></i>
                  </span>
                  <span class="top-row__count">{{ pad2(tag.count) }}</span>
                  <span class="top-row__share">{{ share(tag.count) }}</span>
                  <span class="top-row__go" aria-hidden="true">↗</span>
                </RouterLink>
              </li>
            </ol>

            <aside class="tag-dist" aria-label="标签分布统计">
              <div class="tag-dist__head">
                <span class="label">DISTRIBUTION / 频次分布</span>
                <span class="label label--faint">{{ pad2(overview.total) }} TAGS</span>
              </div>
              <ul class="dist-list">
                <li v-for="row in distribution" :key="row.key" class="dist-row">
                  <span class="dist-row__label">{{ row.label }}</span>
                  <span class="dist-row__bar" aria-hidden="true">
                    <i :style="{ width: row.width }"></i>
                  </span>
                  <span class="dist-row__val">{{ pad2(row.tags) }}</span>
                </li>
              </ul>
              <div class="tag-dist__callout">
                <span class="label">MOST USED / 使用最多</span>
                <div class="tag-dist__top">
                  <strong class="tag-dist__name">{{ overview.top.name }}</strong>
                  <span class="tag-dist__count">{{ pad2(overview.top.count) }}</span>
                </div>
                <p class="tag-dist__meta">
                  {{ overview.top.count }} {{ overview.top.count === 1 ? 'ENTRY' : 'ENTRIES' }} ·
                  {{ share(overview.top.count) }} OF {{ pad2(overview.assignments) }} ASSIGNMENTS
                </p>
              </div>
              <p class="tag-dist__note">
                左侧为文章数区间，右侧为该区间的标签数量；计数口径为全部文章（含草稿）的标签引用次数，标签名大小写敏感，
                <code>Rust</code> 与 <code>rust</code> 是两个不同条目。
              </p>
            </aside>
          </div>
        </section>

        <section class="tag-index" aria-labelledby="tags-all-title">
          <div class="sec-head">
            <div class="sec-head__lead">
              <span class="kicker">INDEX / 全部标签</span>
              <h2 id="tags-all-title" class="sec-title">
                ALL TAGS
                <span class="sec-title__cn">全部标签</span>
              </h2>
            </div>
            <span class="label sec-head__note">{{ pad2(overview.total) }} TAGS · CLICK TO FILTER INDEX</span>
          </div>

          <div class="tag-grid">
            <RouterLink
              v-for="(tag, index) in rankedTags"
              :key="tag.name"
              class="tag-card"
              :class="{
                'tag-card--lead': index === 0 && tag.count > 0,
                'tag-card--dormant': tag.count === 0,
              }"
              :to="{ path: '/', query: { tag: tag.name } }"
              :aria-label="
                tag.count
                  ? `查看标签 ${tag.name} 的 ${tag.count} 篇文章`
                  : `标签 ${tag.name} 暂无文章，前往 INDEX`
              "
            >
              <span class="tag-card__top">
                <span class="tag-card__no">{{ pad2(index + 1) }}</span>
                <span v-if="tag.count === 0" class="tag-card__flag">DORMANT</span>
                <span v-else class="tag-card__go" aria-hidden="true">↗</span>
              </span>
              <span class="tag-card__name">{{ tag.name }}</span>
              <span class="tag-card__bar" aria-hidden="true">
                <i :style="{ width: barWidth(tag.count) }"></i>
              </span>
              <span class="tag-card__foot">
                <span class="tag-card__count">
                  <strong>{{ pad2(tag.count) }}</strong>
                  {{ tag.count === 1 ? 'ENTRY' : 'ENTRIES' }}
                </span>
                <span v-if="tag.count === 0" class="tag-card__share">UNUSED</span>
                <span v-else class="tag-card__share">{{ share(tag.count) }}</span>
              </span>
              <span v-if="tag.count === 0" class="tag-card__note">暂无归档文章 · 保留索引位</span>
            </RouterLink>
          </div>

          <p class="tag-index__hint">
            <span class="label">NAVIGATION</span>
            点击任意标签将回到 INDEX 并按该标签筛选文章；未使用的标签同样保留索引位，方便后续归档。
          </p>
        </section>

        <div class="tag-cta">
          <div class="tag-cta__text">
            <span class="kicker">NEXT / 继续浏览</span>
            <p>想按时间查阅？归档按年 / 月收录全部已发布文章；也可以直接检索关键词。</p>
          </div>
          <div class="tag-cta__actions">
            <RouterLink class="btn btn--ghost" to="/archive">ARCHIVE / 归档 →</RouterLink>
            <RouterLink class="btn btn--ghost" to="/search">SEARCH / 检索 →</RouterLink>
          </div>
        </div>
      </template>
    </div>
  </main>
</template>

<style scoped>
.page-head__meta strong {
  color: var(--ink);
  font-weight: 500;
  letter-spacing: 0.06em;
}

.tags-meta {
  margin-top: 18px;
  gap: 8px 20px;
}

.tags-meta__item {
  display: inline-flex;
  align-items: baseline;
  gap: 6px;
  white-space: nowrap;
}

.tags-meta__item .dot {
  align-self: center;
  margin-right: 2px;
}

/* ---------- state panels ---------- */

.tags-state__notice {
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
}

.tags-state__text {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.tags-state__text strong {
  color: var(--ink);
  font-size: 13px;
}

.tags-state__text p {
  margin: 0;
  color: var(--muted);
  font-size: 12px;
  line-height: 1.7;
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

/* ---------- top tags + distribution ---------- */

.tag-overview {
  margin-bottom: clamp(40px, 5.5vw, 76px);
}

.tag-overview__grid {
  display: grid;
  grid-template-columns: minmax(0, 1.5fr) minmax(280px, 0.62fr);
  gap: clamp(24px, 4vw, 56px);
  align-items: start;
  padding-top: 8px;
}

.top-list {
  border-bottom: 1px solid var(--line-soft);
}

.top-row {
  display: grid;
  grid-template-columns: 30px minmax(84px, 148px) minmax(0, 1fr) 40px 54px 16px;
  align-items: center;
  gap: 14px;
  padding: 14px 8px 14px 4px;
  border-top: 1px solid var(--line-soft);
  transition:
    background 0.24s var(--ease),
    padding 0.24s var(--ease);
}

.top-row:hover {
  background: linear-gradient(90deg, rgba(242, 240, 234, 0.045), transparent 78%);
  padding-left: 10px;
}

.top-row__rank {
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.08em;
  color: var(--faint);
  transition: color 0.2s var(--ease);
}

.top-row:hover .top-row__rank {
  color: var(--blue-soft);
}

.top-row__name {
  font-size: clamp(17px, 1.5vw, 20px);
  font-weight: 700;
  line-height: 1.3;
  letter-spacing: -0.01em;
  color: var(--ink);
  overflow-wrap: anywhere;
}

.top-row__bar {
  position: relative;
  height: 4px;
  background: rgba(242, 240, 234, 0.08);
  overflow: hidden;
}

.top-row__bar i {
  position: absolute;
  inset: 0 auto 0 0;
  display: block;
  background: var(--blue);
  transition:
    width 0.5s var(--ease),
    background 0.24s var(--ease);
}

.top-row:hover .top-row__bar i {
  background: var(--lime);
}

.top-row__count {
  font-family: var(--font-head);
  font-size: 18px;
  line-height: 1;
  letter-spacing: -0.01em;
  text-align: right;
  color: var(--ink);
}

.top-row__share {
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1;
  letter-spacing: 0.04em;
  text-align: right;
  color: var(--muted);
}

.top-row__go {
  font-family: var(--font-mono);
  font-size: 12px;
  line-height: 1;
  color: var(--faint);
  transition:
    color 0.2s var(--ease),
    transform 0.24s var(--ease);
}

.top-row:hover .top-row__go {
  color: var(--ink);
  transform: translate(2px, -2px);
}

.tag-dist {
  border: 1px solid var(--line);
  background: rgba(13, 13, 15, 0.72);
  padding: 18px 18px 20px;
}

.tag-dist__head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--line-soft);
}

.dist-list {
  display: flex;
  flex-direction: column;
  gap: 11px;
  padding: 16px 0 18px;
  border-bottom: 1px solid var(--line-soft);
}

.dist-row {
  display: grid;
  grid-template-columns: 100px minmax(0, 1fr) 22px;
  align-items: center;
  gap: 10px;
}

.dist-row__label {
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.05em;
  color: var(--muted);
  white-space: nowrap;
}

.dist-row__bar {
  position: relative;
  height: 3px;
  background: rgba(242, 240, 234, 0.08);
  overflow: hidden;
}

.dist-row__bar i {
  position: absolute;
  inset: 0 auto 0 0;
  display: block;
  background: var(--blue-soft);
}

.dist-row__val {
  font-family: var(--font-mono);
  font-size: 10px;
  letter-spacing: 0.04em;
  text-align: right;
  color: var(--ink-2);
}

.tag-dist__callout {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding-top: 16px;
}

.tag-dist__top {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
}

.tag-dist__name {
  font-size: clamp(22px, 2vw, 26px);
  font-weight: 800;
  line-height: 1.1;
  letter-spacing: -0.02em;
  color: var(--ink);
  overflow-wrap: anywhere;
}

.tag-dist__count {
  font-family: var(--font-head);
  font-size: 26px;
  line-height: 1;
  color: var(--lime);
}

.tag-dist__meta {
  margin: 0;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.7;
  letter-spacing: 0.05em;
  color: var(--muted);
}

.tag-dist__note {
  margin: 14px 0 0;
  padding-top: 12px;
  border-top: 1px solid var(--line-soft);
  font-size: 11px;
  line-height: 1.8;
  color: var(--faint);
}

.tag-dist__note code {
  font-family: var(--font-mono);
  font-size: 10px;
  color: var(--ink-2);
  background: rgba(242, 240, 234, 0.06);
  padding: 1px 4px;
}

/* ---------- all tags matrix ---------- */

.tag-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  margin-top: 22px;
  border-top: 1px solid var(--line);
  border-left: 1px solid var(--line);
}

.tag-card {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-height: 150px;
  padding: 15px 16px 14px;
  border-right: 1px solid var(--line);
  border-bottom: 1px solid var(--line);
  background: rgba(13, 13, 15, 0.55);
  transition: background 0.24s var(--ease);
}

.tag-card::before {
  content: '';
  position: absolute;
  left: -1px;
  top: -1px;
  bottom: -1px;
  width: 2px;
  background: var(--blue);
  transform: scaleY(0);
  transform-origin: top;
  transition: transform 0.28s var(--ease);
}

.tag-card:hover {
  background: rgba(242, 240, 234, 0.045);
}

.tag-card:hover::before {
  transform: scaleY(1);
}

.tag-card--lead {
  background: rgba(39, 68, 255, 0.08);
}

.tag-card--lead:hover {
  background: rgba(39, 68, 255, 0.13);
}

.tag-card--lead::before {
  background: var(--lime);
  transform: scaleY(1);
}

.tag-card__top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  min-height: 16px;
}

.tag-card__no {
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.08em;
  color: var(--faint);
}

.tag-card--lead .tag-card__no {
  color: var(--ink);
}

.tag-card__go {
  font-family: var(--font-mono);
  font-size: 11px;
  line-height: 1;
  color: var(--faint);
  transition:
    color 0.2s var(--ease),
    transform 0.24s var(--ease);
}

.tag-card:hover .tag-card__go {
  color: var(--ink);
  transform: translate(2px, -2px);
}

.tag-card__flag {
  padding: 2px 5px;
  border: 1px dashed var(--line);
  font-family: var(--font-mono);
  font-size: 8px;
  line-height: 1.2;
  letter-spacing: 0.1em;
  color: var(--faint);
}

.tag-card__name {
  font-size: clamp(18px, 1.6vw, 22px);
  font-weight: 700;
  line-height: 1.25;
  letter-spacing: -0.015em;
  color: var(--ink);
  overflow-wrap: anywhere;
  transition: color 0.2s var(--ease);
}

.tag-card:hover .tag-card__name {
  color: #fff;
}

.tag-card__bar {
  position: relative;
  height: 3px;
  margin-top: auto;
  background: rgba(242, 240, 234, 0.08);
  overflow: hidden;
}

.tag-card__bar i {
  position: absolute;
  inset: 0 auto 0 0;
  display: block;
  background: var(--blue);
  transition:
    width 0.5s var(--ease),
    background 0.24s var(--ease);
}

.tag-card:hover .tag-card__bar i {
  background: var(--lime);
}

.tag-card__foot {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.4;
  letter-spacing: 0.05em;
  color: var(--faint);
  white-space: nowrap;
}

.tag-card__count strong {
  font-family: var(--font-head);
  font-size: 16px;
  font-weight: 400;
  letter-spacing: 0;
  color: var(--ink);
  margin-right: 2px;
}

.tag-card--lead .tag-card__count strong {
  color: var(--lime);
}

.tag-card__share {
  color: var(--muted);
}

.tag-card--dormant {
  background: rgba(8, 8, 10, 0.55);
}

.tag-card--dormant:hover {
  background: rgba(242, 240, 234, 0.03);
}

.tag-card--dormant .tag-card__name {
  color: var(--muted);
}

.tag-card--dormant .tag-card__count strong {
  color: var(--faint);
}

.tag-card--dormant .tag-card__bar {
  background: transparent;
  border-bottom: 1px dashed var(--line);
}

.tag-card__note {
  font-family: var(--font-mono);
  font-size: 8px;
  line-height: 1.6;
  letter-spacing: 0.05em;
  color: var(--faint);
}

.tag-index__hint {
  display: flex;
  align-items: baseline;
  gap: 10px;
  flex-wrap: wrap;
  margin: 18px 0 0;
  font-size: 11px;
  line-height: 1.8;
  color: var(--faint);
}

.tag-index__hint .label {
  color: var(--muted);
  flex: none;
}

/* ---------- next links ---------- */

.tag-cta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 20px 32px;
  flex-wrap: wrap;
  margin-top: clamp(44px, 6vw, 80px);
  padding: 24px 0;
  border-top: 1px solid var(--line);
  border-bottom: 1px solid var(--line);
}

.tag-cta__text {
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-width: 0;
}

.tag-cta__text p {
  margin: 0;
  max-width: 560px;
  color: var(--muted);
  font-size: 13px;
  line-height: 1.8;
}

.tag-cta__actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}

/* ---------- responsive ---------- */

@media (max-width: 1100px) {
  .tag-grid {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  .tag-overview__grid {
    grid-template-columns: minmax(0, 1fr) 280px;
    gap: 28px;
  }
}

@media (max-width: 900px) {
  .tag-overview__grid {
    grid-template-columns: minmax(0, 1fr);
  }
  .tag-dist {
    max-width: none;
  }
}

@media (max-width: 760px) {
  .tag-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .tag-card {
    min-height: 136px;
    padding: 13px 13px 12px;
    gap: 7px;
  }
  .top-row {
    grid-template-columns: 24px minmax(0, 1fr) 38px 16px;
    gap: 6px 10px;
    padding: 12px 4px;
  }
  .top-row:hover {
    padding-left: 6px;
  }
  .top-row__rank {
    grid-area: 1 / 1;
  }
  .top-row__name {
    grid-area: 1 / 2;
    font-size: 18px;
  }
  .top-row__count {
    grid-area: 1 / 3;
    font-size: 17px;
  }
  .top-row__go {
    grid-area: 1 / 4;
  }
  .top-row__bar {
    grid-area: 2 / 2 / 3 / 4;
    margin-top: 3px;
  }
  .top-row__share {
    display: none;
  }
  .tag-dist {
    padding: 15px 14px 17px;
  }
  .tag-index__hint {
    font-size: 11px;
  }
  .tag-cta {
    flex-direction: column;
    align-items: flex-start;
    gap: 16px;
  }
  .tags-meta {
    gap: 6px 16px;
  }
}

@media (max-width: 420px) {
  .tag-card__name {
    font-size: 17px;
  }
  .tag-card__foot {
    font-size: 8px;
    gap: 6px;
  }
  .tag-card__count strong {
    font-size: 14px;
  }
  .dist-row {
    grid-template-columns: 94px minmax(0, 1fr) 20px;
    gap: 8px;
  }
}
</style>
