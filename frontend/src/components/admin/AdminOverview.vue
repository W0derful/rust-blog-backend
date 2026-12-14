<script setup>
import { computed } from 'vue'
import { excerptOf, formatDate, pad2 } from '../../utils/format'
import { padId } from '../../utils/admin'

const props = defineProps({
  stats: { type: Object, default: null },
  loading: { type: Boolean, default: false },
  error: { type: String, default: '' },
  syncedAt: { type: String, default: '' },
})

const emit = defineEmits(['refresh', 'navigate', 'new-post'])

const num = (value) => Number(value) || 0

const tiles = computed(() => {
  const stats = props.stats || {}
  return [
    {
      key: 'posts',
      index: '01',
      label: 'TOTAL POSTS',
      cn: '文章总数',
      value: num(stats.total_posts),
      mark: 'plus',
      tone: '',
    },
    {
      key: 'published',
      index: '02',
      label: 'PUBLISHED',
      cn: '已发布',
      value: num(stats.published_posts),
      mark: 'checker',
      tone: 'lime',
    },
    {
      key: 'draft',
      index: '03',
      label: 'DRAFT',
      cn: '草稿',
      value: num(stats.draft_posts),
      mark: 'stripes',
      tone: 'draft',
    },
    {
      key: 'comments',
      index: '04',
      label: 'COMMENTS',
      cn: '评论',
      value: num(stats.total_comments),
      mark: 'ring',
      tone: '',
    },
    {
      key: 'tags',
      index: '05',
      label: 'TAGS',
      cn: '标签',
      value: num(stats.total_tags),
      mark: 'triangle',
      tone: '',
    },
    {
      key: 'views',
      index: '06',
      label: 'TOTAL VIEWS',
      cn: '总阅读量',
      value: num(stats.total_views),
      mark: 'square',
      tone: 'views',
    },
  ]
})

const recent = computed(() =>
  Array.isArray(props.stats?.recent_posts) ? props.stats.recent_posts : [],
)

const total = computed(() => num(props.stats?.total_posts))
const published = computed(() => num(props.stats?.published_posts))
const draft = computed(() => num(props.stats?.draft_posts))
const pubPct = computed(() =>
  total.value > 0 ? Math.round((published.value / total.value) * 100) : 0,
)
const draftPct = computed(() => (total.value > 0 ? 100 - pubPct.value : 0))
const ratioNote = computed(() => {
  if (total.value === 0) return '还没有文章数据，发布第一篇后这里会显示发布占比。'
  return `共 ${total.value} 篇文章：已发布 ${published.value} 篇，草稿 ${draft.value} 篇。`
})
</script>

<template>
  <div class="overview">
    <div v-if="loading && !stats" class="loading-block" role="status">
      <span class="spinner" aria-hidden="true"></span>
      <span>LOADING DASHBOARD / 正在加载数据看板</span>
    </div>

    <template v-else>
      <div v-if="error" class="notice notice--error overview-alert" role="alert">
        <div class="overview-alert__body">
          <span class="overview-alert__tag">ERR</span>
          <span>{{ error }}</span>
        </div>
        <button
          class="btn btn--sm btn--ghost overview-alert__retry"
          type="button"
          :disabled="loading"
          @click="emit('refresh')"
        >
          {{ loading ? '重试中…' : '重试 ↻' }}
        </button>
      </div>

      <template v-if="stats">
        <div class="overview-bar">
          <span class="kicker">DATA SNAPSHOT / 数据快照</span>
          <div class="overview-bar__right">
            <span class="overview-bar__meta">
              <span v-if="syncedAt">SYNCED {{ syncedAt }}</span>
              <span class="overview-bar__sep" aria-hidden="true">/</span>
              <span>SOURCE · API.ADMIN.STATS</span>
            </span>
            <button
              class="btn btn--ghost btn--sm overview-bar__refresh"
              type="button"
              :disabled="loading"
              @click="emit('refresh')"
            >
              {{ loading ? 'SYNCING…' : '刷新 ↻' }}
            </button>
          </div>
        </div>

        <!-- stat matrix -->
        <div class="stat-grid">
          <article
            v-for="tile in tiles"
            :key="tile.key"
            class="stat"
            :class="[`stat--${tile.key}`, tile.tone ? `stat--${tile.tone}` : '']"
          >
            <div class="stat__top">
              <span class="stat__idx">{{ tile.index }}</span>
              <span
                class="stat__mark"
                :class="`stat__mark--${tile.mark}`"
                aria-hidden="true"
              ></span>
            </div>
            <div class="stat__num" :class="{ 'is-long': String(pad2(tile.value)).length > 4 }">
              {{ pad2(tile.value) }}
            </div>
            <div class="stat__label">
              {{ tile.label }} <span>/ {{ tile.cn }}</span>
            </div>
          </article>
        </div>

        <div class="overview-grid">
          <!-- recent posts -->
          <section class="recent-block" aria-label="最近文章">
            <header class="block-head">
              <div class="block-head__left">
                <h2 class="block-title">RECENT POSTS</h2>
                <span class="block-cn">最近文章</span>
                <span class="block-count">{{ pad2(recent.length) }} / 05</span>
              </div>
              <button
                class="btn btn--ghost btn--sm"
                type="button"
                @click="emit('navigate', 'posts')"
              >
                全部文章 →
              </button>
            </header>

            <ul v-if="recent.length" class="recent-list">
              <li v-for="(post, index) in recent" :key="post.id" class="recent-row">
                <span class="recent-row__num" aria-hidden="true">{{ pad2(index + 1) }}</span>
                <div class="recent-row__body">
                  <div class="recent-row__top">
                    <h3 class="recent-row__title">{{ post.title }}</h3>
                    <span
                      class="status"
                      :class="post.status === 'published' ? 'status--published' : 'status--draft'"
                    >
                      {{ post.status === 'published' ? 'PUBLISHED' : 'DRAFT' }}
                    </span>
                  </div>
                  <p v-if="post.excerpt" class="recent-row__excerpt">
                    {{ excerptOf(post.excerpt, 96) }}
                  </p>
                  <div class="recent-row__meta">
                    <span class="recent-row__id">#{{ padId(post.id) }}</span>
                    <span class="recent-row__slug">{{ post.slug }}</span>
                    <span v-if="post.author" class="recent-row__author">BY {{ post.author }}</span>
                    <span v-if="post.tags?.length" class="recent-row__tags">
                      <span v-for="tag in post.tags" :key="tag">[ {{ tag }} ]</span>
                    </span>
                  </div>
                </div>
                <div class="recent-row__side">
                  <time class="recent-row__date" :datetime="post.created_at">
                    {{ formatDate(post.created_at) }}
                  </time>
                </div>
              </li>
            </ul>

            <div v-else class="empty-state overview-empty">
              <p class="empty-state__title">NO POSTS YET</p>
              <p class="empty-state__text">
                档案库还是空的。写下第一篇文章，数据看板就会热闹起来。
              </p>
              <button class="btn btn--sm" type="button" @click="emit('new-post')">
                + 新建文章
              </button>
            </div>
          </section>

          <!-- side column -->
          <aside class="overview-side">
            <section class="panel side-card ratio-card" aria-label="发布占比">
              <header class="side-card__head">
                <span class="label label--ink">PUBLISH RATIO</span>
                <span class="label label--faint">发布占比</span>
              </header>
              <div class="ratio">
                <div class="ratio__big">
                  {{ pubPct }}<span class="ratio__pct">%</span>
                </div>
                <div class="ratio__legend">
                  <div class="ratio__leg">
                    <i class="ratio__swatch ratio__swatch--lime" aria-hidden="true"></i>
                    <span>PUBLISHED</span>
                    <strong>{{ pad2(published) }}</strong>
                  </div>
                  <div class="ratio__leg">
                    <i class="ratio__swatch ratio__swatch--dim" aria-hidden="true"></i>
                    <span>DRAFT</span>
                    <strong>{{ pad2(draft) }}</strong>
                  </div>
                </div>
              </div>
              <div
                class="ratio__bar"
                role="img"
                :aria-label="`已发布 ${published} 篇，草稿 ${draft} 篇`"
              >
                <span class="ratio__bar-pub" :style="{ width: `${pubPct}%` }"></span>
                <span class="ratio__bar-draft" :style="{ width: `${draftPct}%` }"></span>
              </div>
              <p class="side-note">{{ ratioNote }}</p>
            </section>

            <section class="panel side-card" aria-label="快捷操作">
              <header class="side-card__head">
                <span class="label label--ink">QUICK ACTIONS</span>
                <span class="label label--faint">快捷操作</span>
              </header>
              <button class="btn btn--block side-new" type="button" @click="emit('new-post')">
                + 新建文章
                <span class="side-new__en">/ NEW POST</span>
              </button>
              <div class="quick-grid">
                <button
                  class="btn btn--ghost btn--sm"
                  type="button"
                  @click="emit('navigate', 'posts')"
                >
                  文章管理
                </button>
                <button
                  class="btn btn--ghost btn--sm"
                  type="button"
                  @click="emit('navigate', 'comments')"
                >
                  评论管理
                </button>
                <button
                  class="btn btn--ghost btn--sm"
                  type="button"
                  @click="emit('navigate', 'tags')"
                >
                  标签管理
                </button>
                <a
                  class="btn btn--ghost btn--sm"
                  href="/swagger-ui/"
                  target="_blank"
                  rel="noreferrer"
                >
                  Swagger ↗
                </a>
              </div>
            </section>

            <section class="panel side-card side-card--system" aria-label="运行环境">
              <header class="side-card__head">
                <span class="label label--ink">SYSTEM</span>
                <span class="label label--faint">运行环境</span>
              </header>
              <dl class="sys-list">
                <div>
                  <dt>RUNTIME</dt>
                  <dd>Axum · SQLite</dd>
                </div>
                <div>
                  <dt>AUTH</dt>
                  <dd>X-Admin-Token</dd>
                </div>
                <div>
                  <dt>DATA API</dt>
                  <dd>/api/admin/*</dd>
                </div>
                <div>
                  <dt>DOCS</dt>
                  <dd>
                    <a class="text-link" href="/swagger-ui/" target="_blank" rel="noreferrer">
                      /swagger-ui/ ↗
                    </a>
                  </dd>
                </div>
              </dl>
            </section>
          </aside>
        </div>
      </template>

      <div v-else-if="!loading && !error" class="empty-state">
        <p class="empty-state__title">NO DATA</p>
        <p class="empty-state__text">暂时没有可展示的数据，请稍后重试。</p>
        <button class="btn btn--sm" type="button" @click="emit('refresh')">重新加载</button>
      </div>
    </template>
  </div>
</template>

<style scoped>
.overview {
  color-scheme: dark;
}

/* ---------- top strip ---------- */

.overview-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 8px 16px;
  margin-bottom: 12px;
}

.overview-bar__right {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px 14px;
}

.overview-bar__meta {
  display: inline-flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.09em;
  text-transform: uppercase;
  color: var(--faint);
}

.overview-bar__sep {
  color: var(--faint);
  opacity: 0.7;
}

.overview-bar__refresh {
  min-height: 32px;
}

.overview-alert {
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  margin-bottom: 14px;
  font-size: 12px;
}

.overview-alert__body {
  display: flex;
  align-items: baseline;
  gap: 10px;
  flex: 1;
  min-width: 180px;
  overflow-wrap: anywhere;
}

.overview-alert__tag {
  flex: none;
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.12em;
  color: var(--danger);
}

.overview-alert__retry {
  flex: none;
}

/* ---------- stat matrix ---------- */

.stat-grid {
  display: grid;
  grid-template-columns: repeat(6, minmax(0, 1fr));
  gap: 1px;
  background: var(--line);
  border: 1px solid var(--line);
}

.stat {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 9px;
  min-width: 0;
  min-height: 150px;
  padding: 15px 16px 16px;
  background: #0c0c0e;
  transition:
    background 0.24s var(--ease),
    box-shadow 0.24s var(--ease);
}

.stat:hover {
  background: #111114;
  box-shadow: inset 0 -2px 0 var(--blue);
}

.stat__top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.stat__idx {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.12em;
  color: var(--faint);
}

.stat__mark {
  position: relative;
  display: block;
  width: 14px;
  height: 14px;
  flex: none;
  color: var(--muted);
}

.stat__mark--plus::before,
.stat__mark--plus::after {
  content: '';
  position: absolute;
  background: currentColor;
}

.stat__mark--plus::before {
  top: 6px;
  left: 0;
  width: 14px;
  height: 1px;
}

.stat__mark--plus::after {
  top: 0;
  left: 6px;
  width: 1px;
  height: 14px;
}

.stat__mark--checker {
  background-image: conic-gradient(
    currentColor 25%,
    transparent 0 50%,
    currentColor 0 75%,
    transparent 0
  );
  background-size: 7px 7px;
  color: var(--ink);
}

.stat__mark--stripes {
  background: repeating-linear-gradient(
    45deg,
    currentColor 0 1px,
    transparent 1px 4px
  );
  border: 1px solid var(--line);
}

.stat__mark--ring {
  border: 1.5px solid currentColor;
  border-radius: 50%;
}

.stat__mark--ring::after {
  content: '';
  position: absolute;
  inset: 4px;
  border-radius: 50%;
  background: currentColor;
}

.stat__mark--triangle {
  background: currentColor;
  clip-path: polygon(50% 0, 100% 100%, 0 100%);
}

.stat__mark--square {
  background: var(--blue);
}

.stat__num {
  margin-top: auto;
  font-family: var(--font-display);
  font-size: clamp(46px, 4.4vw, 66px);
  font-weight: 400;
  line-height: 0.82;
  letter-spacing: 0.012em;
  color: var(--ink);
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

.stat__num.is-long {
  font-size: clamp(32px, 3vw, 44px);
  letter-spacing: 0;
}

.stat__label {
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.6;
  letter-spacing: 0.09em;
  text-transform: uppercase;
  color: var(--ink-2);
}

.stat__label span {
  display: block;
  margin-top: 1px;
  font-size: 8.5px;
  letter-spacing: 0.06em;
  color: var(--muted);
}

/* published: acid lime highlight */
.stat--lime {
  background: var(--lime);
  color: #08080a;
}

.stat--lime:hover {
  background: var(--lime-soft);
  box-shadow: none;
}

.stat--lime .stat__idx {
  color: rgba(8, 8, 10, 0.55);
}

.stat--lime .stat__mark--checker {
  color: #08080a;
}

.stat--lime .stat__num {
  color: #08080a;
}

.stat--lime .stat__label {
  color: #08080a;
}

.stat--lime .stat__label span {
  color: rgba(8, 8, 10, 0.62);
}

/* draft: faint diagonal hatch */
.stat--draft {
  background-image: repeating-linear-gradient(
    135deg,
    transparent 0 7px,
    rgba(242, 240, 234, 0.035) 7px 8px
  );
  background-color: #0c0c0e;
}

/* views: blue-soft numeral */
.stat--views .stat__num {
  color: var(--blue-soft);
}

/* ---------- main grid ---------- */

.overview-grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(280px, 336px);
  gap: clamp(20px, 2.6vw, 34px);
  align-items: start;
  margin-top: clamp(22px, 2.8vw, 34px);
}

/* recent posts */

.recent-block {
  min-width: 0;
}

.block-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 10px 16px;
  padding-bottom: 12px;
  border-bottom: 1px solid var(--line);
}

.block-head__left {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 6px 12px;
  min-width: 0;
}

.block-title {
  margin: 0;
  font-family: var(--font-head);
  font-size: clamp(20px, 2vw, 26px);
  font-weight: 400;
  line-height: 1.05;
  letter-spacing: -0.02em;
  text-transform: uppercase;
  color: var(--ink);
}

.block-cn {
  color: var(--muted);
  font-size: 12px;
  line-height: 1.5;
}

.block-count {
  font-family: var(--font-mono);
  font-size: 8.5px;
  letter-spacing: 0.09em;
  color: var(--faint);
}

.recent-list {
  border-bottom: 1px solid var(--line);
}

.recent-row {
  display: grid;
  grid-template-columns: 32px minmax(0, 1fr) auto;
  gap: 12px;
  align-items: start;
  padding: 16px 6px 16px 2px;
  border-bottom: 1px solid var(--line);
  transition: background 0.24s var(--ease);
}

.recent-row:last-child {
  border-bottom: 0;
}

.recent-row:hover {
  background: linear-gradient(90deg, rgba(242, 240, 234, 0.045), transparent 82%);
}

.recent-row__num {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  font-family: var(--font-body);
  font-size: 12px;
  font-weight: 700;
  line-height: 1;
  color: var(--faint);
  transition:
    background 0.22s var(--ease),
    color 0.22s var(--ease);
}

.recent-row:hover .recent-row__num {
  background: var(--ink);
  color: var(--bg);
}

.recent-row__body {
  min-width: 0;
}

.recent-row__top {
  display: flex;
  align-items: flex-start;
  flex-wrap: wrap;
  gap: 6px 9px;
}

.recent-row__title {
  margin: 0;
  color: var(--ink);
  font-size: clamp(14px, 1.3vw, 17px);
  font-weight: 700;
  line-height: 1.45;
  letter-spacing: -0.008em;
  overflow-wrap: anywhere;
}

.recent-row__top .status {
  margin-top: 2px;
  flex: none;
}

.recent-row__excerpt {
  margin: 5px 0 8px;
  max-width: 520px;
  color: var(--muted);
  font-size: 12px;
  line-height: 1.7;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.recent-row__meta {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 3px 11px;
  padding-top: 1px;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.7;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--faint);
}

.recent-row__id {
  color: var(--ink-2);
}

.recent-row__slug {
  color: var(--muted);
  text-transform: none;
  letter-spacing: 0.01em;
  overflow-wrap: anywhere;
}

.recent-row__author {
  color: var(--muted);
}

.recent-row__tags {
  display: inline-flex;
  flex-wrap: wrap;
  gap: 2px 7px;
  color: var(--faint);
}

.recent-row__side {
  padding-top: 3px;
}

.recent-row__date {
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.6;
  letter-spacing: 0.05em;
  color: var(--ink-2);
  white-space: nowrap;
}

.overview-empty {
  margin-top: 16px;
  padding: 40px 20px;
}

/* ---------- side column ---------- */

.overview-side {
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-width: 0;
}

.side-card {
  padding: 16px 17px 17px;
  min-width: 0;
}

.side-card__head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  padding-bottom: 10px;
  margin-bottom: 14px;
  border-bottom: 1px solid var(--line);
}

.ratio {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 10px 16px;
  margin-bottom: 14px;
}

.ratio__big {
  font-family: var(--font-display);
  font-size: clamp(48px, 4.4vw, 62px);
  line-height: 0.8;
  letter-spacing: 0.015em;
  color: var(--ink);
  white-space: nowrap;
}

.ratio__pct {
  margin-left: 3px;
  font-family: var(--font-mono);
  font-size: 13px;
  letter-spacing: 0;
  color: var(--muted);
}

.ratio__legend {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding-bottom: 3px;
}

.ratio__leg {
  display: flex;
  align-items: center;
  gap: 7px;
  font-family: var(--font-mono);
  font-size: 8.5px;
  line-height: 1.5;
  letter-spacing: 0.07em;
  color: var(--muted);
}

.ratio__leg strong {
  margin-left: auto;
  padding-left: 10px;
  color: var(--ink);
  font-weight: 500;
}

.ratio__swatch {
  display: inline-block;
  width: 8px;
  height: 8px;
  flex: none;
}

.ratio__swatch--lime {
  background: var(--lime);
}

.ratio__swatch--dim {
  background: rgba(242, 240, 234, 0.22);
  border: 1px solid var(--line);
}

.ratio__bar {
  display: flex;
  height: 8px;
  background: var(--line-soft);
  overflow: hidden;
}

.ratio__bar-pub {
  background: var(--lime);
  transition: width 0.4s var(--ease);
}

.ratio__bar-draft {
  background: rgba(242, 240, 234, 0.18);
  transition: width 0.4s var(--ease);
}

.side-note {
  margin: 11px 0 0;
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.75;
  letter-spacing: 0.01em;
}

.side-new {
  min-height: 42px;
  margin-bottom: 8px;
}

.side-new__en {
  font-size: 8px;
  letter-spacing: 0.1em;
  opacity: 0.72;
}

.quick-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 6px;
}

.quick-grid .btn {
  min-height: 34px;
  padding: 8px 8px;
  letter-spacing: 0.06em;
}

.side-card--system {
  padding-bottom: 8px;
}

.sys-list {
  margin: 0;
}

.sys-list > div {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  padding: 7px 0;
  border-bottom: 1px solid var(--line-soft);
  min-width: 0;
}

.sys-list > div:last-child {
  border-bottom: 0;
}

.sys-list dt {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.1em;
  color: var(--faint);
  flex: none;
}

.sys-list dd {
  margin: 0;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.6;
  letter-spacing: 0.02em;
  color: var(--ink-2);
  text-align: right;
  overflow-wrap: anywhere;
}

.sys-list dd .text-link {
  font-family: var(--font-mono);
  font-size: 9px;
}

/* ---------- responsive ---------- */

@media (max-width: 1180px) {
  .stat-grid {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }

  .stat {
    min-height: 138px;
  }
}

@media (max-width: 960px) {
  .overview-grid {
    grid-template-columns: minmax(0, 1fr);
  }

  .overview-side {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    align-items: start;
  }

  .side-card--system {
    grid-column: 1 / -1;
  }
}

@media (max-width: 640px) {
  .overview-side {
    grid-template-columns: minmax(0, 1fr);
  }

  .overview-bar__meta {
    display: none;
  }

  .stat-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .stat {
    min-height: 124px;
    padding: 13px 13px 14px;
  }

  .stat__num {
    font-size: clamp(40px, 12vw, 54px);
  }

  .recent-row {
    grid-template-columns: 26px minmax(0, 1fr);
    gap: 8px 9px;
    padding: 13px 4px 13px 0;
  }

  .recent-row__num {
    width: 24px;
    height: 24px;
    font-size: 11px;
  }

  .recent-row__side {
    grid-column: 2;
    padding-top: 4px;
  }

  .recent-row__date {
    color: var(--faint);
  }
}
</style>
