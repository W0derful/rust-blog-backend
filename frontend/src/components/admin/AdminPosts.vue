<script setup>
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { api } from '../../api/client'
import { excerptOf, formatDate, pad2 } from '../../utils/format'
import {
  PER_PAGE_OPTIONS,
  STATUS_FILTERS,
  errorText,
  padId,
  useAdminSession,
} from '../../utils/admin'
import AdminPagination from './AdminPagination.vue'
import AdminPostForm from './AdminPostForm.vue'

const props = defineProps({
  stats: { type: Object, default: null },
  /** Set by OVERVIEW's "新建文章" shortcut: opens the editor right after mount. */
  autoCreate: { type: Boolean, default: false },
})

const emit = defineEmits(['mutated', 'auto-create-consumed'])
const session = useAdminSession()

const items = ref([])
const total = ref(0)
const page = ref(1)
const perPage = ref(10)
const status = ref('')
const keyword = ref('')
const loading = ref(true)
const loadError = ref('')
const selectedIds = ref([])
const batchBusy = ref('')
const deletingId = ref(null)

const formOpen = ref(false)
const editingPost = ref(null)
const saving = ref(false)
const formError = ref('')

let appliedKeyword = ''
let reqSeq = 0
let searchTimer = null

const hasFilters = computed(() => Boolean(status.value) || Boolean(appliedKeyword))
const totalPages = computed(() => Math.max(1, Math.ceil(total.value / perPage.value)))
const allOnPageSelected = computed(
  () => items.value.length > 0 && items.value.every((post) => selectedIds.value.includes(post.id)),
)
const someOnPageSelected = computed(
  () => !allOnPageSelected.value && items.value.some((post) => selectedIds.value.includes(post.id)),
)
const busy = computed(
  () => Boolean(batchBusy.value) || deletingId.value !== null || saving.value,
)
const statusCounts = computed(() => (props.stats ? true : false))

function statusCount(value) {
  const stats = props.stats
  if (!stats) return 0
  if (value === 'published') return stats.published_posts
  if (value === 'draft') return stats.draft_posts
  return stats.total_posts
}

function postHref(post) {
  return `/posts/${encodeURIComponent(post.slug || '')}`
}

function displayExcerpt(post) {
  const excerpt = String(post.excerpt || '').trim()
  if (excerpt) return excerpt
  const fallback = excerptOf(post.content || '', 110)
  return fallback || '暂无摘要'
}

/* ---------- list loading ---------- */

async function loadPosts({ allowPageFix = true } = {}) {
  const seq = ++reqSeq
  loading.value = true
  loadError.value = ''
  try {
    const data = await api.adminPosts(
      {
        page: page.value,
        per_page: perPage.value,
        status: status.value || undefined,
        q: keyword.value.trim() || undefined,
      },
      session.token,
    )
    if (seq !== reqSeq) return

    const list = Array.isArray(data?.items) ? data.items : []
    const totalCount = Number(data?.total ?? 0)

    // A delete / batch / filter change can leave the current page out of range.
    if (allowPageFix && list.length === 0 && totalCount > 0 && page.value > 1) {
      const lastPage = Math.max(1, Math.ceil(totalCount / perPage.value))
      if (lastPage !== page.value) {
        page.value = lastPage
        return loadPosts({ allowPageFix: false })
      }
    }

    items.value = list
    total.value = totalCount
    if (list.length === 0 && totalCount === 0 && page.value > 1) page.value = 1
    const pageIds = new Set(list.map((post) => post.id))
    selectedIds.value = selectedIds.value.filter((id) => pageIds.has(id))
  } catch (error) {
    if (seq !== reqSeq) return
    if (session.handleAuthError(error)) return
    items.value = []
    total.value = 0
    selectedIds.value = []
    loadError.value = errorText(error, '文章列表加载失败，请稍后重试。')
  } finally {
    if (seq === reqSeq) loading.value = false
  }
}

/* ---------- filters ---------- */

function applyFilters() {
  if (searchTimer) {
    clearTimeout(searchTimer)
    searchTimer = null
  }
  appliedKeyword = keyword.value.trim()
  page.value = 1
  loadPosts()
}

function submitSearch() {
  applyFilters()
}

function clearKeyword() {
  keyword.value = ''
  applyFilters()
}

function setStatus(value) {
  if (status.value === value) return
  status.value = value
  applyFilters()
}

function clearFilters() {
  keyword.value = ''
  status.value = ''
  applyFilters()
}

function changePerPage(value) {
  const next = Number(value) || 10
  if (next === perPage.value) return
  perPage.value = next
  applyFilters()
}

function goPage(target) {
  const next = Math.min(Math.max(1, Number(target) || 1), totalPages.value)
  if (next === page.value) return
  if (searchTimer) {
    clearTimeout(searchTimer)
    searchTimer = null
  }
  appliedKeyword = keyword.value.trim()
  page.value = next
  loadPosts()
}

watch(keyword, () => {
  if (searchTimer) {
    clearTimeout(searchTimer)
    searchTimer = null
  }
  if (keyword.value.trim() === appliedKeyword) return
  searchTimer = setTimeout(() => {
    searchTimer = null
    applyFilters()
  }, 340)
})

/* ---------- selection ---------- */

function toggleSelect(id) {
  if (busy.value || loading.value) return
  if (selectedIds.value.includes(id)) {
    selectedIds.value = selectedIds.value.filter((item) => item !== id)
  } else {
    selectedIds.value = [...selectedIds.value, id]
  }
}

function toggleAll() {
  if (busy.value || loading.value) return
  if (allOnPageSelected.value) {
    selectedIds.value = []
  } else {
    selectedIds.value = items.value.map((post) => post.id)
  }
}

function clearSelection() {
  if (busy.value) return
  selectedIds.value = []
}

/* ---------- mutations ---------- */

async function runBatch(kind) {
  if (busy.value || loading.value) return
  const ids = [...selectedIds.value]
  if (!ids.length) return

  const label = kind === 'delete' ? '删除' : kind === 'publish' ? '发布' : '转为草稿'
  if (kind === 'delete') {
    const ok = window.confirm(
      `确定删除选中的 ${ids.length} 篇文章吗？\n\n删除后，这些文章及其评论将一并移除，且无法恢复。`,
    )
    if (!ok) return
  }

  batchBusy.value = kind
  try {
    const result =
      kind === 'delete'
        ? await api.batchDeletePosts(ids, session.token)
        : await api.batchStatusPosts(ids, kind === 'publish' ? 'published' : 'draft', session.token)
    const affected = Number(result?.affected ?? ids.length)
    selectedIds.value = []
    session.notify(`已${label} ${affected} 篇文章`, 'success')
    await loadPosts()
    emit('mutated')
  } catch (error) {
    if (session.handleAuthError(error)) return
    session.notify(errorText(error, `批量${label}失败，请稍后重试。`), 'error')
  } finally {
    batchBusy.value = ''
  }
}

async function removePost(post) {
  if (busy.value || loading.value) return
  const ok = window.confirm(
    `确定删除文章《${post.title}》吗？\n\n删除后，该文章及其评论将一并移除，且无法恢复。`,
  )
  if (!ok) return

  deletingId.value = post.id
  try {
    await api.deletePost(post.id, session.token)
    session.notify(`已删除文章：${post.title}`, 'success')
    selectedIds.value = selectedIds.value.filter((id) => id !== post.id)
    if (editingPost.value?.id === post.id) {
      formOpen.value = false
      editingPost.value = null
    }
    await loadPosts()
    emit('mutated')
  } catch (error) {
    if (session.handleAuthError(error)) return
    session.notify(errorText(error, '删除文章失败，请稍后重试。'), 'error')
  } finally {
    deletingId.value = null
  }
}

/* ---------- editor ---------- */

function openCreate() {
  if (busy.value) return
  formError.value = ''
  editingPost.value = null
  formOpen.value = true
}

function openEdit(post) {
  if (busy.value || loading.value) return
  formError.value = ''
  editingPost.value = post
  formOpen.value = true
}

function closeForm() {
  if (saving.value) return
  formOpen.value = false
  editingPost.value = null
  formError.value = ''
}

async function handleSave(payload) {
  if (saving.value) return
  const editing = editingPost.value
  saving.value = true
  formError.value = ''
  try {
    if (editing) {
      await api.updatePost(editing.id, payload, session.token)
      session.notify(`文章已更新：${payload.title}`, 'success')
      formOpen.value = false
      editingPost.value = null
      await loadPosts()
    } else {
      const created = await api.createPost(payload, session.token)
      session.notify(`文章已创建：${created?.title || payload.title}`, 'success')
      formOpen.value = false
      editingPost.value = null
      // Newest posts sort first: clear filters and jump to page 1 so the new
      // entry is visible right away.
      if (searchTimer) {
        clearTimeout(searchTimer)
        searchTimer = null
      }
      keyword.value = ''
      status.value = ''
      appliedKeyword = ''
      page.value = 1
      await loadPosts()
    }
    emit('mutated')
  } catch (error) {
    if (session.handleAuthError(error)) return
    formError.value = errorText(error, '保存失败，请稍后重试。')
  } finally {
    saving.value = false
  }
}

onMounted(() => {
  loadPosts()
  if (props.autoCreate) {
    emit('auto-create-consumed')
    openCreate()
  }
})

onBeforeUnmount(() => {
  if (searchTimer) {
    clearTimeout(searchTimer)
    searchTimer = null
  }
  reqSeq += 1
})
</script>

<template>
  <div class="posts">
    <!-- toolbar: search + status filters + create -->
    <div class="posts-toolbar">
      <form class="posts-search" role="search" @submit.prevent="submitSearch">
        <div class="posts-search__box">
          <label class="sr-only" for="admin-posts-q">搜索文章</label>
          <input
            id="admin-posts-q"
            v-model="keyword"
            class="input posts-search__input"
            type="search"
            name="q"
            placeholder="搜索标题 / 正文 / 摘要…"
            autocomplete="off"
          />
          <button
            v-if="keyword"
            class="posts-search__clear"
            type="button"
            aria-label="清空关键词"
            @click="clearKeyword"
          >
            ×
          </button>
        </div>
        <button class="btn btn--sm posts-search__btn" type="submit">搜索</button>
      </form>

      <div class="posts-filters" role="group" aria-label="按发布状态筛选">
        <button
          v-for="filter in STATUS_FILTERS"
          :key="filter.value || 'all'"
          class="chip posts-filter"
          :class="{ 'chip--active': status === filter.value }"
          type="button"
          :aria-pressed="status === filter.value"
          :title="filter.cn"
          @click="setStatus(filter.value)"
        >
          {{ filter.label }}
          <span v-if="statusCounts" class="posts-filter__count">{{ pad2(statusCount(filter.value)) }}</span>
        </button>
      </div>

      <button class="btn btn--sm posts-new" type="button" :disabled="busy" @click="openCreate">
        + 新建文章
      </button>
    </div>

    <!-- bulk action bar -->
    <div
      v-if="items.length"
      class="bulk-bar"
      :class="{ 'is-active': selectedIds.length > 0 }"
    >
      <label class="bulk-check">
        <input
          type="checkbox"
          :checked="allOnPageSelected"
          :indeterminate.prop="someOnPageSelected"
          :disabled="busy || loading"
          @change="toggleAll"
        />
        <span>全选本页</span>
      </label>
      <span class="bulk-count">
        已选 <strong>{{ pad2(selectedIds.length) }}</strong> / {{ pad2(items.length) }}
      </span>
      <button
        v-if="selectedIds.length"
        class="bulk-clear"
        type="button"
        :disabled="busy"
        @click="clearSelection"
      >
        清除选择
      </button>

      <div class="bulk-actions">
        <button
          class="btn btn--sm"
          type="button"
          :disabled="!selectedIds.length || busy || loading"
          @click="runBatch('publish')"
        >
          {{ batchBusy === 'publish' ? '发布中…' : '发布所选' }}
        </button>
        <button
          class="btn btn--sm btn--ghost"
          type="button"
          :disabled="!selectedIds.length || busy || loading"
          @click="runBatch('draft')"
        >
          {{ batchBusy === 'draft' ? '处理中…' : '转为草稿' }}
        </button>
        <button
          class="btn btn--sm btn--danger"
          type="button"
          :disabled="!selectedIds.length || busy || loading"
          @click="runBatch('delete')"
        >
          {{ batchBusy === 'delete' ? '删除中…' : '批量删除' }}
        </button>
      </div>
    </div>

    <!-- load error -->
    <div v-if="loadError" class="notice notice--error list-alert" role="alert">
      <div class="list-alert__body">
        <span class="list-alert__tag">ERR</span>
        <span>{{ loadError }}</span>
      </div>
      <button
        class="btn btn--sm btn--ghost list-alert__retry"
        type="button"
        :disabled="loading"
        @click="loadPosts()"
      >
        {{ loading ? '重试中…' : '重试 ↻' }}
      </button>
    </div>

    <!-- initial loading -->
    <div v-if="loading && !items.length" class="loading-block" role="status">
      <span class="spinner" aria-hidden="true"></span>
      <span>LOADING POSTS / 正在加载文章</span>
    </div>

    <template v-else>
      <div v-if="items.length" class="list-head">
        <span class="label label--ink">ENTRIES / 文章列表</span>
        <span class="label label--faint">
          {{ loading ? 'SYNCING…' : 'SORT / NEWEST · 最新优先' }}
        </span>
      </div>

      <ul v-if="items.length" class="posts-list" :class="{ 'is-loading': loading }" :aria-busy="loading">
        <li
          v-for="(post, index) in items"
          :key="post.id"
          class="post-row"
          :class="{
            'is-selected': selectedIds.includes(post.id),
            'is-busy': deletingId === post.id,
          }"
        >
          <label class="post-row__check">
            <input
              type="checkbox"
              :checked="selectedIds.includes(post.id)"
              :disabled="busy || loading"
              :aria-label="`选择文章：${post.title}`"
              @change="toggleSelect(post.id)"
            />
          </label>

          <span class="post-row__num" aria-hidden="true">
            {{ pad2((page - 1) * perPage + index + 1) }}
          </span>

          <div class="post-row__main">
            <div class="post-row__title-line">
              <span
                class="status"
                :class="post.status === 'published' ? 'status--published' : 'status--draft'"
              >
                {{ post.status === 'published' ? 'PUBLISHED' : 'DRAFT' }}
              </span>
              <button
                class="post-row__title"
                type="button"
                :disabled="busy || loading"
                @click="openEdit(post)"
              >
                {{ post.title }}
              </button>
            </div>

            <p class="post-row__excerpt" :class="{ 'is-empty': !post.excerpt && !post.content }">
              {{ displayExcerpt(post) }}
            </p>

            <div class="post-row__meta">
              <span class="post-row__id">#{{ padId(post.id) }}</span>
              <span class="post-row__slug">{{ post.slug }}</span>
              <span v-if="post.author" class="post-row__author">BY {{ post.author }}</span>
              <span v-if="post.tags?.length" class="post-row__tags">
                <span v-for="tag in post.tags" :key="tag">[ {{ tag }} ]</span>
              </span>
            </div>
          </div>

          <div class="post-row__side">
            <time class="post-row__date" :datetime="post.created_at">
              {{ formatDate(post.created_at) }}
            </time>
            <div class="post-row__actions">
              <a
                v-if="post.slug"
                class="post-row__link"
                :href="postHref(post)"
                target="_blank"
                rel="noreferrer"
              >
                {{ post.status === 'published' ? '查看 ↗' : '预览 ↗' }}
              </a>
              <button
                class="btn btn--sm btn--ghost"
                type="button"
                :disabled="busy || loading"
                @click="openEdit(post)"
              >
                编辑
              </button>
              <button
                class="btn btn--sm btn--danger"
                type="button"
                :disabled="busy || loading"
                @click="removePost(post)"
              >
                {{ deletingId === post.id ? '删除中…' : '删除' }}
              </button>
            </div>
          </div>
        </li>
      </ul>

      <!-- empty states -->
      <div v-else-if="!loading && !loadError" class="empty-state posts-empty">
        <p class="empty-state__title">{{ hasFilters ? 'NO MATCH' : 'NO POSTS YET' }}</p>
        <p class="empty-state__text">
          {{
            hasFilters
              ? '没有符合当前筛选条件的文章，换个关键词或状态再试试。'
              : '档案库还是空的。写下第一篇文章，让它开始运转。'
          }}
        </p>
        <div class="empty-actions">
          <button v-if="hasFilters" class="btn btn--sm" type="button" @click="clearFilters">
            清除筛选
          </button>
          <button v-else class="btn btn--sm" type="button" @click="openCreate">
            + 新建第一篇文章
          </button>
        </div>
      </div>

      <AdminPagination
        v-if="total > 0 && !loadError"
        :page="page"
        :per-page="perPage"
        :total="total"
        :per-page-options="PER_PAGE_OPTIONS"
        :loading="loading"
        @change-page="goPage"
        @change-per-page="changePerPage"
      />
    </template>

    <!-- editor drawer (teleported so it can cover the sticky header) -->
    <Teleport to="body">
      <Transition name="drawer">
        <AdminPostForm
          v-if="formOpen"
          :post="editingPost"
          :saving="saving"
          :error="formError"
          @submit="handleSave"
          @close="closeForm"
          @dismiss-error="formError = ''"
        />
      </Transition>
    </Teleport>
  </div>
</template>

<style scoped>
.posts {
  color-scheme: dark;
}

/* ---------- toolbar ---------- */

.posts-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px 12px;
  margin-bottom: 12px;
}

.posts-search {
  display: flex;
  align-items: center;
  gap: 6px;
  flex: 1 1 260px;
  max-width: 400px;
  min-width: 0;
}

.posts-search__box {
  position: relative;
  flex: 1;
  min-width: 0;
}

.posts-search__input {
  height: 38px;
  min-height: 38px;
  padding: 8px 30px 8px 12px;
  font-size: 12px;
}

.posts-search__input::-webkit-search-cancel-button,
.posts-search__input::-webkit-search-decoration {
  -webkit-appearance: none;
  appearance: none;
  display: none;
}

.posts-search__clear {
  position: absolute;
  top: 50%;
  right: 6px;
  transform: translateY(-50%);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 22px;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: 15px;
  line-height: 1;
  transition: color 0.2s var(--ease);
}

.posts-search__clear:hover {
  color: var(--ink);
}

.posts-search__btn {
  min-height: 38px;
  flex: none;
}

.posts-filters {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.posts-filter {
  height: 34px;
  padding: 0 10px;
  cursor: pointer;
}

.posts-filter__count {
  color: var(--faint);
  font-size: 8px;
  letter-spacing: 0.06em;
}

.posts-filter.chip--active .posts-filter__count {
  color: rgba(8, 8, 10, 0.62);
}

.posts-new {
  margin-left: auto;
  min-height: 38px;
}

/* ---------- bulk bar ---------- */

.bulk-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 14px;
  padding: 10px 12px;
  border: 1px solid var(--line);
  background: rgba(13, 13, 15, 0.6);
  margin-bottom: 14px;
  transition:
    border-color 0.24s var(--ease),
    background 0.24s var(--ease),
    box-shadow 0.24s var(--ease);
}

.bulk-bar.is-active {
  border-color: rgba(39, 68, 255, 0.5);
  background: rgba(39, 68, 255, 0.08);
  box-shadow: inset 2px 0 0 var(--blue);
}

.bulk-check {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--ink-2);
  cursor: pointer;
  user-select: none;
}

.bulk-check input,
.post-row__check input {
  width: 14px;
  height: 14px;
  margin: 0;
  accent-color: var(--blue);
  cursor: pointer;
}

.bulk-check input:disabled,
.post-row__check input:disabled {
  cursor: not-allowed;
  opacity: 0.5;
}

.bulk-count {
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.07em;
  color: var(--muted);
  white-space: nowrap;
}

.bulk-count strong {
  color: var(--ink);
  font-weight: 500;
}

.bulk-bar.is-active .bulk-count strong {
  color: var(--blue-soft);
}

.bulk-clear {
  padding: 2px 0;
  border: 0;
  background: transparent;
  color: var(--blue-soft);
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.05em;
  transition: color 0.2s var(--ease);
}

.bulk-clear:hover:not(:disabled) {
  color: var(--ink);
}

.bulk-clear:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.bulk-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-left: auto;
}

.bulk-actions .btn {
  min-height: 32px;
}

/* ---------- shared list bits ---------- */

.list-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
  padding: 10px 0 9px;
  border-top: 1px solid var(--line);
}

.list-alert {
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  margin-bottom: 14px;
  font-size: 12px;
}

.list-alert__body {
  display: flex;
  align-items: baseline;
  gap: 10px;
  flex: 1;
  min-width: 180px;
  overflow-wrap: anywhere;
}

.list-alert__tag {
  flex: none;
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.12em;
  color: var(--danger);
}

.list-alert__retry {
  flex: none;
}

.empty-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  justify-content: center;
  margin-top: 4px;
}

/* ---------- rows ---------- */

.posts-list {
  border-bottom: 1px solid var(--line);
  transition: opacity 0.2s var(--ease);
}

.posts-list.is-loading {
  opacity: 0.5;
  pointer-events: none;
}

.post-row {
  position: relative;
  display: grid;
  grid-template-columns: 16px 34px minmax(0, 1fr) 178px;
  gap: 14px;
  align-items: start;
  padding: 17px 12px 17px 10px;
  border-top: 1px solid var(--line);
  transition:
    background 0.24s var(--ease),
    box-shadow 0.24s var(--ease);
}

.post-row:hover {
  background: linear-gradient(90deg, rgba(242, 240, 234, 0.045), transparent 78%);
}

.post-row.is-selected {
  background: rgba(39, 68, 255, 0.1);
  box-shadow: inset 2px 0 0 var(--blue);
}

.post-row.is-selected:hover {
  background: rgba(39, 68, 255, 0.14);
}

.post-row.is-busy {
  opacity: 0.55;
  pointer-events: none;
}

.post-row__check {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 24px;
  cursor: pointer;
}

.post-row__num {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  margin-top: 1px;
  font-family: var(--font-body);
  font-size: 13px;
  font-weight: 700;
  line-height: 1;
  letter-spacing: -0.01em;
  color: var(--faint);
  transition:
    background 0.22s var(--ease),
    color 0.22s var(--ease);
}

.post-row:hover .post-row__num {
  background: var(--ink);
  color: var(--bg);
}

.post-row.is-selected .post-row__num,
.post-row.is-selected:hover .post-row__num {
  background: var(--blue);
  color: #fff;
}

.post-row__main {
  min-width: 0;
}

.post-row__title-line {
  display: flex;
  align-items: flex-start;
  flex-wrap: wrap;
  gap: 8px 10px;
}

.post-row__title-line .status {
  margin-top: 2px;
  flex: none;
}

.post-row__title {
  min-width: 0;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--ink);
  font-family: var(--font-body);
  font-size: clamp(16px, 1.5vw, 20px);
  font-weight: 700;
  line-height: 1.35;
  letter-spacing: -0.012em;
  text-align: left;
  overflow-wrap: anywhere;
  transition: color 0.2s var(--ease);
}

.post-row__title:hover:not(:disabled) {
  color: var(--blue-soft);
}

.post-row__title:disabled {
  cursor: default;
}

.post-row__excerpt {
  margin: 7px 0 10px;
  max-width: 660px;
  color: var(--muted);
  font-size: 12.5px;
  line-height: 1.75;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  overflow-wrap: anywhere;
}

.post-row__excerpt.is-empty {
  color: var(--faint);
  font-style: italic;
}

.post-row__meta {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 4px 12px;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.7;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--faint);
}

.post-row__id {
  color: var(--ink-2);
}

.post-row__slug {
  color: var(--muted);
  text-transform: none;
  letter-spacing: 0.01em;
  overflow-wrap: anywhere;
}

.post-row__author {
  color: var(--muted);
}

.post-row__tags {
  display: inline-flex;
  flex-wrap: wrap;
  gap: 3px 8px;
  color: var(--faint);
}

.post-row__side {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 12px;
  padding-top: 1px;
  min-width: 0;
}

.post-row__date {
  font-family: var(--font-mono);
  font-size: 10px;
  line-height: 1.6;
  letter-spacing: 0.06em;
  color: var(--ink-2);
  white-space: nowrap;
}

.post-row__actions {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 5px;
}

.post-row__actions .btn {
  min-height: 30px;
  padding: 6px 9px;
}

.post-row__link {
  padding: 4px 2px;
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.04em;
  color: var(--blue-soft);
  white-space: nowrap;
  transition: color 0.2s var(--ease);
}

.post-row__link:hover {
  color: var(--ink);
}

/* ---------- responsive ---------- */

@media (max-width: 980px) {
  .post-row {
    grid-template-columns: 16px 30px minmax(0, 1fr);
    gap: 10px 12px;
  }

  .post-row__side {
    grid-column: 3;
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 12px;
    padding-top: 0;
  }

  .post-row__actions {
    justify-content: flex-start;
  }

  .posts-new {
    margin-left: 0;
  }
}

@media (max-width: 640px) {
  .posts-toolbar {
    gap: 8px;
  }

  .posts-search {
    max-width: none;
    flex-basis: 100%;
  }

  .posts-new {
    flex: 1;
  }

  .bulk-bar {
    padding: 9px 10px;
    gap: 8px 10px;
  }

  .bulk-actions {
    width: 100%;
    margin-left: 0;
  }

  .bulk-actions .btn {
    flex: 1 1 auto;
  }

  .post-row {
    grid-template-columns: 16px minmax(0, 1fr);
    padding: 15px 8px 15px 8px;
    gap: 8px 10px;
  }

  .post-row__num {
    display: none;
  }

  .post-row__check {
    height: 24px;
  }

  .post-row__side {
    grid-column: 2;
  }

  .post-row__title {
    font-size: 16px;
  }

  .post-row__excerpt {
    font-size: 12px;
  }

  .post-row__actions .btn {
    flex: 1;
  }

  .post-row__link {
    display: inline-flex;
    align-items: center;
    min-height: 30px;
  }
}
</style>
