<script setup>
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import {
  POST_STATUS,
  buildPostPayload,
  padId,
  parseTags,
  postToForm,
  validatePostForm,
} from '../../utils/admin'

const props = defineProps({
  /** Existing post (with content) when editing; null when creating. */
  post: { type: Object, default: null },
  saving: { type: Boolean, default: false },
  /** Server-side error message from the last save attempt. */
  error: { type: String, default: '' },
})

const emit = defineEmits(['submit', 'close', 'dismiss-error'])

const form = reactive(postToForm(props.post))
const initialSnapshot = JSON.stringify(form)
const errors = reactive({ title: '', content: '' })
const titleInput = ref(null)
const contentInput = ref(null)

const isEdit = computed(() => Boolean(props.post))
const tagPreview = computed(() => parseTags(form.tags))
const dirty = computed(() => JSON.stringify(form) !== initialSnapshot)
const slugHint = computed(() =>
  isEdit.value ? '留空则保持原 slug 不变' : '留空则根据标题自动生成',
)

let previousOverflow = ''

function clearFieldError(field) {
  if (errors[field]) errors[field] = ''
}

function requestClose() {
  if (props.saving) return
  if (dirty.value) {
    const ok = window.confirm('放弃尚未保存的修改？')
    if (!ok) return
  }
  emit('close')
}

function submit() {
  if (props.saving) return
  const nextErrors = validatePostForm(form)
  errors.title = nextErrors.title || ''
  errors.content = nextErrors.content || ''
  if (errors.title || errors.content) {
    nextTick(() => {
      if (errors.title) titleInput.value?.focus()
      else contentInput.value?.focus()
    })
    return
  }
  emit('submit', buildPostPayload(form))
}

function onKeydown(event) {
  if (event.key !== 'Escape') return
  if (props.saving) return
  event.preventDefault()
  requestClose()
}

onMounted(() => {
  previousOverflow = document.body.style.overflow
  document.body.style.overflow = 'hidden'
  document.addEventListener('keydown', onKeydown)
  nextTick(() => titleInput.value?.focus())
})

onBeforeUnmount(() => {
  document.removeEventListener('keydown', onKeydown)
  document.body.style.overflow = previousOverflow
})
</script>

<template>
  <div class="drawer-root" role="presentation" @click.self="requestClose">
    <aside
      class="drawer-panel"
      role="dialog"
      aria-modal="true"
      aria-labelledby="post-drawer-title"
    >
      <header class="drawer-head">
        <div class="drawer-head__main">
          <p class="kicker">
            {{ isEdit ? `EDIT ENTRY · #${padId(post.id)}` : 'NEW ENTRY · DRAFT' }}
          </p>
          <h2 id="post-drawer-title" class="drawer-title">
            {{ isEdit ? '编辑文章' : '新建文章' }}
          </h2>
          <p class="drawer-sub">
            {{ isEdit ? '保存后立即同步到站点，并刷新列表与数据看板。' : '正文支持 Markdown；创建后可在文章列表中继续编辑。' }}
          </p>
        </div>
        <button
          class="drawer-close"
          type="button"
          :disabled="saving"
          aria-label="关闭编辑器"
          @click="requestClose"
        >
          <span class="drawer-close__x" aria-hidden="true">×</span>
          <span class="drawer-close__label" aria-hidden="true">ESC</span>
        </button>
      </header>

      <div class="drawer-body">
        <div v-if="error" class="notice notice--error drawer-error" role="alert">
          <span class="drawer-error__text">{{ error }}</span>
          <button
            class="notice-x"
            type="button"
            aria-label="关闭错误提示"
            @click="emit('dismiss-error')"
          >
            ×
          </button>
        </div>

        <form
          id="admin-post-form"
          class="post-form"
          novalidate
          @submit.prevent="submit"
          @keydown.ctrl.enter.prevent="submit"
          @keydown.meta.enter.prevent="submit"
        >
          <div class="field">
            <label class="field__label" for="post-title">
              标题 / TITLE
              <span class="field__req">* 必填</span>
            </label>
            <input
              id="post-title"
              ref="titleInput"
              v-model="form.title"
              class="input"
              :class="{ 'is-invalid': errors.title }"
              type="text"
              name="title"
              placeholder="给这篇文章起个标题"
              autocomplete="off"
              :aria-invalid="Boolean(errors.title)"
              :disabled="saving"
              @input="clearFieldError('title')"
            />
            <p v-if="errors.title" class="form-error" role="alert">{{ errors.title }}</p>
          </div>

          <div class="form-row form-row--2">
            <div class="field">
              <label class="field__label" for="post-slug">
                SLUG
                <span class="field__hint">{{ slugHint }}</span>
              </label>
              <input
                id="post-slug"
                v-model="form.slug"
                class="input input--mono"
                type="text"
                name="slug"
                placeholder="my-first-post"
                autocomplete="off"
                spellcheck="false"
                :disabled="saving"
              />
            </div>
            <div class="field">
              <label class="field__label" for="post-status">状态 / STATUS</label>
              <select
                id="post-status"
                v-model="form.status"
                class="select"
                name="status"
                :disabled="saving"
              >
                <option :value="POST_STATUS.DRAFT">DRAFT / 草稿（不公开展示）</option>
                <option :value="POST_STATUS.PUBLISHED">PUBLISHED / 发布（立即公开）</option>
              </select>
            </div>
          </div>

          <div class="form-row form-row--2">
            <div class="field">
              <label class="field__label" for="post-author">
                作者 / AUTHOR
                <span class="field__hint">留空 = anonymous</span>
              </label>
              <input
                id="post-author"
                v-model="form.author"
                class="input"
                type="text"
                name="author"
                placeholder="anonymous"
                autocomplete="off"
                :disabled="saving"
              />
            </div>
            <div class="field">
              <label class="field__label" for="post-tags">
                标签 / TAGS
                <span class="field__hint">逗号分隔 · 自动去重</span>
              </label>
              <input
                id="post-tags"
                v-model="form.tags"
                class="input"
                type="text"
                name="tags"
                placeholder="Rust, Axum, sqlx"
                autocomplete="off"
                :disabled="saving"
              />
            </div>
          </div>

          <div v-if="tagPreview.length" class="tag-preview">
            <span class="tag-preview__label">将写入 {{ tagPreview.length }} 个标签</span>
            <span v-for="tag in tagPreview" :key="tag" class="tag-preview__chip">
              [ {{ tag }} ]
            </span>
            <span class="tag-preview__note">不存在的标签会自动创建</span>
          </div>

          <div class="field">
            <label class="field__label" for="post-excerpt">
              摘要 / EXCERPT
              <span class="field__hint">选填 · 用于列表与卡片</span>
            </label>
            <textarea
              id="post-excerpt"
              v-model="form.excerpt"
              class="textarea"
              name="excerpt"
              rows="2"
              placeholder="用一两句话概括文章内容"
              :disabled="saving"
            ></textarea>
          </div>

          <div class="field">
            <label class="field__label" for="post-content">
              正文 / CONTENT
              <span class="field__req">* 必填 · MARKDOWN</span>
            </label>
            <textarea
              id="post-content"
              ref="contentInput"
              v-model="form.content"
              class="textarea post-content"
              :class="{ 'is-invalid': errors.content }"
              name="content"
              rows="14"
              placeholder="使用 Markdown 撰写正文…&#10;&#10;## 小节标题&#10;&#10;段落文字，支持 **加粗**、`行内代码` 与代码块。"
              spellcheck="false"
              :aria-invalid="Boolean(errors.content)"
              :disabled="saving"
              @input="clearFieldError('content')"
            ></textarea>
            <p v-if="errors.content" class="form-error" role="alert">{{ errors.content }}</p>
            <p v-else class="form-hint">
              保存时会自动去除首尾空白；Ctrl / ⌘ + Enter 可快速提交。
            </p>
          </div>
        </form>
      </div>

      <footer class="drawer-foot">
        <span class="drawer-foot__hint">
          {{ isEdit ? `正在编辑 #${padId(post.id)} · ${post.slug}` : '新文章 · 保存后生成 slug' }}
        </span>
        <div class="drawer-foot__actions">
          <button class="btn btn--ghost" type="button" :disabled="saving" @click="requestClose">
            取消
          </button>
          <button class="btn" type="submit" form="admin-post-form" :disabled="saving">
            <template v-if="saving">
              <span class="drawer-spinner" aria-hidden="true"></span>
              保存中…
            </template>
            <template v-else>
              {{ isEdit ? '保存修改' : '创建文章' }}
              <span aria-hidden="true">→</span>
            </template>
          </button>
        </div>
      </footer>
    </aside>
  </div>
</template>

<style scoped>
/* ---------- transitions (classes applied to .drawer-root by <Transition>) ---------- */

.drawer-enter-active,
.drawer-leave-active {
  transition: opacity 0.26s var(--ease);
}

.drawer-enter-active .drawer-panel,
.drawer-leave-active .drawer-panel {
  transition: transform 0.34s var(--ease);
}

.drawer-enter-from,
.drawer-leave-to {
  opacity: 0;
}

.drawer-enter-from .drawer-panel,
.drawer-leave-to .drawer-panel {
  transform: translateX(100%);
}

/* ---------- shell ---------- */

.drawer-root {
  position: fixed;
  inset: 0;
  z-index: 120;
  display: flex;
  justify-content: flex-end;
  background: rgba(3, 3, 5, 0.72);
  backdrop-filter: blur(6px);
  -webkit-backdrop-filter: blur(6px);
  color-scheme: dark;
}

.drawer-panel {
  display: flex;
  flex-direction: column;
  width: min(760px, 100vw);
  height: 100vh;
  height: 100dvh;
  background: #0b0b0d;
  border-left: 1px solid var(--line-strong);
  box-shadow: -30px 0 80px rgba(0, 0, 0, 0.55);
  color: var(--ink);
}

.drawer-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 18px;
  flex: none;
  padding: clamp(18px, 2.4vw, 28px) clamp(18px, 2.6vw, 32px) 18px;
  border-bottom: 1px solid var(--line);
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.025), transparent);
}

.drawer-head__main {
  min-width: 0;
}

.drawer-head .kicker {
  margin-bottom: 9px;
}

.drawer-title {
  margin: 0;
  font-family: var(--font-head);
  font-size: clamp(26px, 3vw, 34px);
  font-weight: 400;
  line-height: 1.05;
  letter-spacing: -0.025em;
  text-transform: uppercase;
  color: var(--ink);
}

.drawer-sub {
  margin: 9px 0 0;
  color: var(--muted);
  font-size: 12px;
  line-height: 1.7;
}

.drawer-close {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  flex: none;
  height: 36px;
  padding: 0 10px;
  border: 1px solid var(--line);
  background: transparent;
  color: var(--ink-2);
  transition:
    border-color 0.2s var(--ease),
    color 0.2s var(--ease),
    background 0.2s var(--ease);
}

.drawer-close:hover:not(:disabled) {
  border-color: var(--line-strong);
  color: var(--ink);
  background: rgba(242, 240, 234, 0.05);
}

.drawer-close:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.drawer-close__x {
  font-family: var(--font-mono);
  font-size: 17px;
  line-height: 1;
}

.drawer-close__label {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.1em;
  color: var(--faint);
}

.drawer-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: clamp(18px, 2.4vw, 28px) clamp(18px, 2.6vw, 32px);
  overscroll-behavior: contain;
}

.drawer-error {
  align-items: flex-start;
  margin-bottom: 18px;
  font-size: 12px;
}
.drawer-error__text {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}

.notice-x {
  flex: none;
  width: 20px;
  height: 20px;
  margin: -2px -4px 0 0;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: 15px;
  line-height: 1;
  transition: color 0.2s var(--ease);
}

.notice-x:hover {
  color: var(--ink);
}

/* ---------- form ---------- */

.post-form {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.form-row {
  display: grid;
  gap: 16px;
}

.form-row--2 {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.field__req {
  color: var(--blue-soft);
  letter-spacing: 0.08em;
  white-space: nowrap;
}

.input--mono {
  font-family: var(--font-mono);
  font-size: 12px;
  letter-spacing: 0.01em;
}

.input.is-invalid,
.textarea.is-invalid {
  border-color: rgba(255, 106, 94, 0.72);
  background: rgba(255, 106, 94, 0.045);
}

.input.is-invalid:focus,
.textarea.is-invalid:focus {
  border-color: var(--danger);
}

.post-content {
  min-height: 260px;
  font-family: var(--font-mono);
  font-size: 12.5px;
  line-height: 1.85;
  resize: vertical;
}

.tag-preview {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: -4px;
  padding: 9px 11px;
  border: 1px dashed var(--line);
  background: rgba(242, 240, 234, 0.02);
}

.tag-preview__label {
  margin-right: 3px;
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.07em;
  text-transform: uppercase;
  color: var(--muted);
}

.tag-preview__chip {
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.05em;
  color: var(--ink-2);
}

.tag-preview__note {
  margin-left: auto;
  font-family: var(--font-mono);
  font-size: 9px;
  color: var(--faint);
}

/* ---------- footer ---------- */

.drawer-foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 12px 18px;
  flex: none;
  padding: 15px clamp(18px, 2.6vw, 32px);
  border-top: 1px solid var(--line);
  background: #0c0c0e;
}

.drawer-foot__hint {
  min-width: 0;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.6;
  letter-spacing: 0.05em;
  color: var(--faint);
  overflow-wrap: anywhere;
}

.drawer-foot__actions {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-left: auto;
}

.drawer-foot__actions .btn {
  min-height: 42px;
}

.drawer-spinner {
  width: 12px;
  height: 12px;
  border: 1.5px solid rgba(255, 255, 255, 0.4);
  border-top-color: #fff;
  border-radius: 50%;
  animation: spin 0.75s linear infinite;
}

@media (max-width: 640px) {
  .form-row--2 {
    grid-template-columns: minmax(0, 1fr);
  }

  .drawer-head {
    padding: 16px 16px 14px;
  }

  .drawer-body {
    padding: 16px;
  }

  .drawer-foot {
    padding: 12px 16px;
  }

  .drawer-foot__hint {
    display: none;
  }

  .drawer-foot__actions {
    width: 100%;
  }

  .drawer-foot__actions .btn {
    flex: 1;
  }

  .post-content {
    min-height: 220px;
  }

  .tag-preview__note {
    margin-left: 0;
  }
}
</style>
