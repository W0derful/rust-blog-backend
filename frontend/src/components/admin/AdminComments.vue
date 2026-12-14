<script setup>
import { computed, onMounted, ref } from 'vue'
import { api } from '../../api/client'
import { formatDateTime, pad2 } from '../../utils/format'
import {
  PER_PAGE_OPTIONS,
  errorText,
  padId,
  previewText,
  useAdminSession,
} from '../../utils/admin'
import AdminPagination from './AdminPagination.vue'

const emit = defineEmits(['mutated'])
const session = useAdminSession()

const items = ref([])
const total = ref(0)
const page = ref(1)
const perPage = ref(10)
const loading = ref(true)
const loadError = ref('')
const deletingId = ref(null)

let reqSeq = 0

const totalPages = computed(() => Math.max(1, Math.ceil(total.value / perPage.value)))

function displayIndex(index) {
  return (page.value - 1) * perPage.value + index + 1
}

async function loadComments({ allowPageFix = true } = {}) {
  const seq = ++reqSeq
  loading.value = true
  loadError.value = ''
  try {
    const data = await api.adminComments(
      { page: page.value, per_page: perPage.value },
      session.token,
    )
    if (seq !== reqSeq) return

    const list = Array.isArray(data?.items) ? data.items : []
    const totalCount = Number(data?.total ?? 0)

    if (allowPageFix && list.length === 0 && totalCount > 0 && page.value > 1) {
      const lastPage = Math.max(1, Math.ceil(totalCount / perPage.value))
      if (lastPage !== page.value) {
        page.value = lastPage
        return loadComments({ allowPageFix: false })
      }
    }

    items.value = list
    total.value = totalCount
    if (list.length === 0 && totalCount === 0 && page.value > 1) page.value = 1
  } catch (error) {
    if (seq !== reqSeq) return
    if (session.handleAuthError(error)) return
    items.value = []
    total.value = 0
    loadError.value = errorText(error, '评论列表加载失败，请稍后重试。')
  } finally {
    if (seq === reqSeq) loading.value = false
  }
}

function goPage(target) {
  const next = Math.min(Math.max(1, Number(target) || 1), totalPages.value)
  if (next === page.value) return
  page.value = next
  loadComments()
}

function changePerPage(value) {
  const next = Number(value) || 10
  if (next === perPage.value) return
  perPage.value = next
  page.value = 1
  loadComments()
}

function refresh() {
  if (loading.value) return
  loadComments()
}

async function removeComment(comment) {
  if (deletingId.value !== null || loading.value) return
  const ok = window.confirm(
    `确定删除这条评论吗？\n\n作者：${comment.author}\n内容：${previewText(comment.content, 60)}\n\n删除后无法恢复。`,
  )
  if (!ok) return

  deletingId.value = comment.id
  try {
    await api.deleteComment(comment.id, session.token)
    session.notify('评论已删除', 'success')
    await loadComments()
    emit('mutated')
  } catch (error) {
    if (session.handleAuthError(error)) return
    session.notify(errorText(error, '删除评论失败，请稍后重试。'), 'error')
  } finally {
    deletingId.value = null
  }
}

onMounted(() => {
  loadComments()
})
</script>

<template>
  <div class="comments">
    <div class="list-bar">
      <div class="list-bar__title">
        <h2 class="block-title">COMMENT LOG</h2>
        <span class="block-cn">评论记录</span>
        <span class="block-total">TOTAL / {{ pad2(total) }}</span>
      </div>
      <button
        class="btn btn--ghost btn--sm"
        type="button"
        :disabled="loading"
        @click="refresh"
      >
        {{ loading ? 'SYNCING…' : '刷新 ↻' }}
      </button>
    </div>

    <div v-if="loadError" class="notice notice--error list-alert" role="alert">
      <div class="list-alert__body">
        <span class="list-alert__tag">ERR</span>
        <span>{{ loadError }}</span>
      </div>
      <button
        class="btn btn--sm btn--ghost list-alert__retry"
        type="button"
        :disabled="loading"
        @click="refresh"
      >
        {{ loading ? '重试中…' : '重试 ↻' }}
      </button>
    </div>

    <div v-if="loading && !items.length" class="loading-block" role="status">
      <span class="spinner" aria-hidden="true"></span>
      <span>LOADING COMMENTS / 正在加载评论</span>
    </div>

    <template v-else>
      <ul
        v-if="items.length"
        class="comment-list"
        :class="{ 'is-loading': loading }"
        :aria-busy="loading"
      >
        <li
          v-for="(comment, index) in items"
          :key="comment.id"
          class="comment-row"
          :class="{ 'is-busy': deletingId === comment.id }"
        >
          <span class="comment-row__num" aria-hidden="true">
            {{ pad2(displayIndex(index)) }}
          </span>

          <div class="comment-row__main">
            <div class="comment-row__head">
              <span class="comment-row__author">{{ comment.author }}</span>
              <span class="comment-row__post">POST #{{ padId(comment.post_id) }}</span>
              <span class="comment-row__sep" aria-hidden="true">/</span>
              <time class="comment-row__time" :datetime="comment.created_at">
                {{ formatDateTime(comment.created_at) }}
              </time>
              <span class="comment-row__id">ID #{{ padId(comment.id) }}</span>
            </div>
            <p class="comment-row__content">{{ comment.content }}</p>
          </div>

          <div class="comment-row__actions">
            <button
              class="btn btn--sm btn--danger"
              type="button"
              :disabled="deletingId !== null || loading"
              @click="removeComment(comment)"
            >
              {{ deletingId === comment.id ? '删除中…' : '删除' }}
            </button>
          </div>
        </li>
      </ul>

      <div v-else-if="!loading && !loadError" class="empty-state comments-empty">
        <p class="empty-state__title">NO COMMENTS YET</p>
        <p class="empty-state__text">
          评论区还很安静。文章发布后，读者的留言会按时间倒序出现在这里。
        </p>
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
  </div>
</template>

<style scoped>
.comments {
  color-scheme: dark;
}

.list-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 10px 16px;
  padding-bottom: 13px;
  margin-bottom: 2px;
  border-bottom: 1px solid var(--line);
}

.list-bar__title {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 6px 12px;
  min-width: 0;
}

.block-title {
  margin: 0;
  font-family: var(--font-head);
  font-size: clamp(19px, 1.8vw, 24px);
  font-weight: 400;
  line-height: 1.1;
  letter-spacing: -0.02em;
  text-transform: uppercase;
  color: var(--ink);
}

.block-cn {
  color: var(--muted);
  font-size: 12px;
  line-height: 1.5;
}

.block-total {
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.09em;
  color: var(--faint);
}

.list-alert {
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  margin-top: 14px;
  margin-bottom: 2px;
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

.comment-list {
  transition: opacity 0.2s var(--ease);
}

.comment-list.is-loading {
  opacity: 0.5;
  pointer-events: none;
}

.comment-row {
  display: grid;
  grid-template-columns: 34px minmax(0, 1fr) auto;
  gap: 14px;
  align-items: start;
  padding: 18px 8px 18px 4px;
  border-bottom: 1px solid var(--line);
  transition: background 0.24s var(--ease);
}

.comment-row:hover {
  background: linear-gradient(90deg, rgba(242, 240, 234, 0.045), transparent 80%);
}

.comment-row.is-busy {
  opacity: 0.55;
  pointer-events: none;
}

.comment-row__num {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  font-family: var(--font-body);
  font-size: 13px;
  font-weight: 700;
  line-height: 1;
  color: var(--faint);
  transition:
    background 0.22s var(--ease),
    color 0.22s var(--ease);
}

.comment-row:hover .comment-row__num {
  background: var(--ink);
  color: var(--bg);
}

.comment-row__main {
  min-width: 0;
}

.comment-row__head {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 5px 10px;
  margin-bottom: 7px;
}

.comment-row__author {
  color: var(--ink);
  font-size: 14px;
  font-weight: 700;
  line-height: 1.5;
  overflow-wrap: anywhere;
}

.comment-row__post {
  display: inline-flex;
  align-items: center;
  padding: 3px 7px;
  border: 1px solid rgba(39, 68, 255, 0.48);
  background: rgba(39, 68, 255, 0.1);
  color: var(--blue-soft);
  font-family: var(--font-mono);
  font-size: 8px;
  line-height: 1.3;
  letter-spacing: 0.08em;
  white-space: nowrap;
}

.comment-row__sep {
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 9px;
}

.comment-row__time {
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.04em;
  color: var(--muted);
  white-space: nowrap;
}

.comment-row__id {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.08em;
  color: var(--faint);
  white-space: nowrap;
}

.comment-row__content {
  margin: 0;
  max-width: 780px;
  color: var(--ink-2);
  font-size: 13.5px;
  line-height: 1.85;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}

.comment-row__actions {
  display: flex;
  align-items: center;
  gap: 6px;
  padding-top: 2px;
}

.comment-row__actions .btn {
  min-height: 30px;
  padding: 6px 9px;
}

.empty-actions {
  margin-top: 4px;
}

@media (max-width: 680px) {
  .comment-row {
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
    padding: 15px 6px 16px;
  }

  .comment-row__num {
    display: none;
  }

  .comment-row__actions {
    justify-content: flex-end;
    padding-top: 0;
  }

  .comment-row__actions .btn {
    min-width: 76px;
  }

  .comment-row__content {
    font-size: 13px;
    line-height: 1.8;
  }
}
</style>
