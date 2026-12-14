<script setup>
import { computed, nextTick, onMounted, ref } from 'vue'
import { api } from '../../api/client'
import { pad2 } from '../../utils/format'
import { errorText, useAdminSession } from '../../utils/admin'

const emit = defineEmits(['mutated'])
const session = useAdminSession()

const items = ref([])
const loading = ref(true)
const loadError = ref('')
const filter = ref('')

const newName = ref('')
const creating = ref(false)
const createError = ref('')
const createInput = ref(null)

const renameId = ref(null)
const renameValue = ref('')
const renameError = ref('')
const savingRename = ref(false)
let renameInputEl = null

const deletingId = ref(null)

let reqSeq = 0

const busy = computed(
  () => creating.value || savingRename.value || deletingId.value !== null,
)
const hasFilter = computed(() => Boolean(filter.value.trim()))
const filtered = computed(() => {
  const query = filter.value.trim().toLowerCase()
  if (!query) return items.value
  return items.value.filter((tag) => String(tag.name).toLowerCase().includes(query))
})
const maxCount = computed(() =>
  Math.max(1, ...items.value.map((tag) => Number(tag.count) || 0)),
)
const inUseCount = computed(
  () => items.value.filter((tag) => Number(tag.count) > 0).length,
)

function barWidth(tag) {
  const count = Number(tag.count) || 0
  if (count <= 0) return '0%'
  return `${Math.max(3, Math.round((count / maxCount.value) * 100))}%`
}

function focusCreateInput() {
  createInput.value?.focus()
}

function setRenameInput(el) {
  renameInputEl = el || null
}

function refresh() {
  if (loading.value) return
  loadTags()
}

/* ---------- loading ---------- */

async function loadTags() {
  const seq = ++reqSeq
  loading.value = true
  loadError.value = ''
  try {
    const data = await api.adminTags(session.token)
    if (seq !== reqSeq) return
    items.value = Array.isArray(data) ? data : []
    if (renameId.value !== null && !items.value.some((tag) => tag.id === renameId.value)) {
      renameId.value = null
      renameValue.value = ''
      renameError.value = ''
    }
  } catch (error) {
    if (seq !== reqSeq) return
    if (session.handleAuthError(error)) return
    loadError.value = errorText(error, '标签列表加载失败，请稍后重试。')
  } finally {
    if (seq === reqSeq) loading.value = false
  }
}

/* ---------- create ---------- */

async function createTag() {
  if (busy.value) return
  const name = newName.value.trim()
  if (!name) {
    createError.value = '请输入标签名称。'
    nextTick(focusCreateInput)
    return
  }

  creating.value = true
  createError.value = ''
  try {
    await api.createTag(name, session.token)
    newName.value = ''
    filter.value = ''
    session.notify(`标签已创建：${name}`, 'success')
    await loadTags()
    emit('mutated')
  } catch (error) {
    if (session.handleAuthError(error)) return
    createError.value = errorText(error, '创建标签失败，请稍后重试。')
    nextTick(focusCreateInput)
  } finally {
    creating.value = false
  }
}

/* ---------- rename ---------- */

function startRename(tag) {
  if (busy.value || loading.value) return
  renameId.value = tag.id
  renameValue.value = tag.name
  renameError.value = ''
  nextTick(() => {
    renameInputEl?.focus()
    renameInputEl?.select()
  })
}

function cancelRename() {
  if (savingRename.value) return
  renameId.value = null
  renameValue.value = ''
  renameError.value = ''
}

async function saveRename(tag) {
  if (savingRename.value || creating.value || deletingId.value !== null) return
  const name = renameValue.value.trim()
  if (!name) {
    renameError.value = '请输入标签名称。'
    nextTick(() => renameInputEl?.focus())
    return
  }
  if (name === tag.name) {
    cancelRename()
    return
  }

  savingRename.value = true
  renameError.value = ''
  try {
    await api.renameTag(tag.id, name, session.token)
    session.notify(`标签已重命名：${tag.name} → ${name}`, 'success')
    renameId.value = null
    renameValue.value = ''
    await loadTags()
    emit('mutated')
    // 若重命名后不再匹配当前筛选，标签会从列表消失，这符合预期。
  } catch (error) {
    if (session.handleAuthError(error)) return
    renameError.value = errorText(error, '重命名失败，请稍后重试。')
    nextTick(() => renameInputEl?.focus())
  } finally {
    savingRename.value = false
  }
}

/* ---------- delete ---------- */

async function removeTag(tag) {
  if (busy.value || loading.value) return
  const linked = Number(tag.count) || 0
  const note =
    linked > 0
      ? `\n\n该标签关联着 ${linked} 篇文章，删除后文章会保留，但会移除这个标签。`
      : ''
  const ok = window.confirm(
    `确定删除标签「${tag.name}」吗？${note}\n\n此操作不可撤销。`,
  )
  if (!ok) return

  deletingId.value = tag.id
  try {
    await api.deleteTag(tag.id, session.token)
    session.notify(`已删除标签：${tag.name}`, 'success')
    if (renameId.value === tag.id) {
      renameId.value = null
      renameValue.value = ''
      renameError.value = ''
    }
    await loadTags()
    emit('mutated')
  } catch (error) {
    if (session.handleAuthError(error)) return
    session.notify(errorText(error, '删除标签失败，请稍后重试。'), 'error')
  } finally {
    deletingId.value = null
  }
}

onMounted(() => {
  loadTags()
})
</script>

<template>
  <div class="tags">
    <div class="tags-layout">
      <!-- create panel -->
      <aside class="tag-create panel">
        <header class="tag-create__head">
          <span class="label label--ink">NEW TAG</span>
          <span class="label label--faint">新建标签</span>
        </header>

        <form class="tag-create__form" novalidate @submit.prevent="createTag">
          <div class="field">
            <label class="field__label" for="tag-new-name">标签名称 / NAME</label>
            <input
              id="tag-new-name"
              ref="createInput"
              v-model="newName"
              class="input"
              type="text"
              name="tag-name"
              placeholder="例如：Rust"
              autocomplete="off"
              :disabled="creating"
              @input="createError = ''"
            />
          </div>
          <button
            class="btn btn--block"
            type="submit"
            :disabled="busy || !newName.trim()"
          >
            {{ creating ? '创建中…' : '+ 添加标签' }}
          </button>
        </form>

        <div v-if="createError" class="notice notice--error tag-error" role="alert">
          <span class="tag-error__text">{{ createError }}</span>
          <button
            class="notice-x"
            type="button"
            aria-label="关闭错误提示"
            @click="createError = ''"
          >
            ×
          </button>
        </div>

        <p class="form-hint tag-create__hint">
          标签名不能包含英文逗号；若名称已存在，后端会返回 400 错误并在此显示。新建或编辑文章时直接填写新标签，也会自动创建。
        </p>

        <dl class="tag-create__stats">
          <div>
            <dt>TOTAL</dt>
            <dd>{{ pad2(items.length) }}</dd>
          </div>
          <div>
            <dt>IN USE</dt>
            <dd>{{ pad2(inUseCount) }}</dd>
          </div>
          <div>
            <dt>UNUSED</dt>
            <dd>{{ pad2(items.length - inUseCount) }}</dd>
          </div>
        </dl>
      </aside>

      <!-- tag index -->
      <section class="tag-index" aria-label="标签列表">
        <div class="list-bar">
          <div class="list-bar__title">
            <h2 class="block-title">TAG INDEX</h2>
            <span class="block-cn">标签索引</span>
            <span class="block-total">
              {{ pad2(filtered.length) }} / {{ pad2(items.length) }}
            </span>
          </div>
          <div class="list-bar__right">
            <div class="tag-filter">
              <label class="sr-only" for="tag-filter">筛选标签</label>
              <input
                id="tag-filter"
                v-model="filter"
                class="input tag-filter__input"
                type="search"
                placeholder="筛选标签…"
                autocomplete="off"
              />
              <button
                v-if="filter"
                class="tag-filter__clear"
                type="button"
                aria-label="清空筛选"
                @click="filter = ''"
              >
                ×
              </button>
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
          <span>LOADING TAGS / 正在加载标签</span>
        </div>

        <template v-else>
          <ul
            v-if="filtered.length"
            class="tag-list"
            :class="{ 'is-loading': loading }"
            :aria-busy="loading"
          >
            <li
              v-for="(tag, index) in filtered"
              :key="tag.id"
              class="tag-row"
              :class="{
                'is-editing': renameId === tag.id,
                'is-busy': deletingId === tag.id,
              }"
            >
              <span class="tag-row__num" aria-hidden="true">{{ pad2(index + 1) }}</span>

              <div class="tag-row__main">
                <template v-if="renameId === tag.id">
                  <div class="tag-edit">
                    <label class="sr-only" :for="`tag-rename-${tag.id}`">标签新名称</label>
                    <input
                      :id="`tag-rename-${tag.id}`"
                      :ref="setRenameInput"
                      v-model="renameValue"
                      class="input tag-edit__input"
                      type="text"
                      autocomplete="off"
                      :disabled="savingRename"
                      @input="renameError = ''"
                      @keydown.enter.prevent="saveRename(tag)"
                      @keydown.esc.prevent="cancelRename"
                    />
                    <button
                      class="btn btn--sm tag-edit__save"
                      type="button"
                      :disabled="savingRename || creating || deletingId !== null"
                      @click="saveRename(tag)"
                    >
                      {{ savingRename ? '保存中…' : '保存' }}
                    </button>
                    <button
                      class="btn btn--sm btn--ghost"
                      type="button"
                      :disabled="savingRename"
                      @click="cancelRename"
                    >
                      取消
                    </button>
                  </div>
                  <div
                    v-if="renameError"
                    class="notice notice--error tag-error tag-error--inline"
                    role="alert"
                  >
                    <span class="tag-error__text">{{ renameError }}</span>
                    <button
                      class="notice-x"
                      type="button"
                      aria-label="关闭错误提示"
                      @click="renameError = ''"
                    >
                      ×
                    </button>
                  </div>
                  <p v-else class="form-hint tag-edit__hint">
                    重命名后关联文章自动沿用新标签名；Enter 保存、Esc 取消。
                  </p>
                </template>

                <template v-else>
                  <div class="tag-row__name-line">
                    <span class="tag-row__name">{{ tag.name }}</span>
                    <span class="tag-row__count" :class="{ 'is-zero': !tag.count }">
                      {{ pad2(tag.count) }}<span> 篇</span>
                    </span>
                  </div>
                  <div class="tag-row__bar" aria-hidden="true">
                    <span :style="{ width: barWidth(tag) }"></span>
                  </div>
                </template>
              </div>

              <div v-if="renameId !== tag.id" class="tag-row__actions">
                <button
                  class="btn btn--sm btn--ghost"
                  type="button"
                  :disabled="busy || loading"
                  @click="startRename(tag)"
                >
                  重命名
                </button>
                <button
                  class="btn btn--sm btn--danger"
                  type="button"
                  :disabled="busy || loading"
                  @click="removeTag(tag)"
                >
                  {{ deletingId === tag.id ? '删除中…' : '删除' }}
                </button>
              </div>
              <span v-else class="tag-row__edit-mark" aria-hidden="true">EDITING</span>
            </li>
          </ul>

          <div v-else-if="!loading && !loadError" class="empty-state tags-empty">
            <p class="empty-state__title">{{ hasFilter ? 'NO MATCH' : 'NO TAGS YET' }}</p>
            <p class="empty-state__text">
              {{
                hasFilter
                  ? `没有匹配「${filter.trim()}」的标签，试试其他关键词。`
                  : '还没有任何标签。先创建一个，或在编辑文章时直接填写新标签。'
              }}
            </p>
            <div class="empty-actions">
              <button v-if="hasFilter" class="btn btn--sm" type="button" @click="filter = ''">
                清除筛选
              </button>
              <button v-else class="btn btn--sm" type="button" @click="focusCreateInput">
                + 新建第一个标签
              </button>
            </div>
          </div>
        </template>
      </section>
    </div>
  </div>
</template>

<style scoped>
.tags {
  color-scheme: dark;
}

.tags-layout {
  display: grid;
  grid-template-columns: minmax(240px, 300px) minmax(0, 1fr);
  gap: clamp(18px, 2.6vw, 34px);
  align-items: start;
}

/* ---------- create panel ---------- */

.tag-create {
  position: sticky;
  top: calc(var(--header-h) + 20px);
  padding: 18px;
  min-width: 0;
  /* Opaque so the sticky panel never lets the scrolling tag rows bleed through. */
  background: #0c0c0e;
}

.tag-create__head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 10px;
  padding-bottom: 12px;
  margin-bottom: 14px;
  border-bottom: 1px solid var(--line);
}

.tag-create__form {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.tag-create__form .btn {
  min-height: 40px;
}

.tag-create__hint {
  margin: 14px 0 0;
}

.tag-create__stats {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
  margin: 16px 0 0;
  padding-top: 14px;
  border-top: 1px solid var(--line);
}

.tag-create__stats > div {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.tag-create__stats dt {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.1em;
  color: var(--faint);
}

.tag-create__stats dd {
  margin: 0;
  font-family: var(--font-display);
  font-size: 24px;
  line-height: 1;
  letter-spacing: 0.02em;
  color: var(--ink);
}

.tag-error {
  align-items: flex-start;
  margin-top: 12px;
  font-size: 12px;
  line-height: 1.65;
}

.tag-error--inline {
  margin-top: 10px;
  margin-bottom: 2px;
}

.tag-error__text {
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

/* ---------- index header ---------- */

.tag-index {
  min-width: 0;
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

.list-bar__right {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}

.tag-filter {
  position: relative;
  width: 170px;
  max-width: 100%;
}

.tag-filter__input {
  height: 34px;
  min-height: 34px;
  padding: 6px 28px 6px 10px;
  font-size: 12px;
}

.tag-filter__input::-webkit-search-cancel-button,
.tag-filter__input::-webkit-search-decoration {
  -webkit-appearance: none;
  appearance: none;
  display: none;
}

.tag-filter__clear {
  position: absolute;
  top: 50%;
  right: 5px;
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

.tag-filter__clear:hover {
  color: var(--ink);
}

.list-bar__right .btn {
  min-height: 34px;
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

/* ---------- rows ---------- */

.tag-list {
  transition: opacity 0.2s var(--ease);
}

.tag-list.is-loading {
  opacity: 0.5;
  pointer-events: none;
}

.tag-row {
  display: grid;
  grid-template-columns: 44px minmax(0, 1fr) auto;
  gap: 10px;
  align-items: center;
  padding: 14px 8px 15px 4px;
  border-bottom: 1px solid var(--line);
  transition:
    background 0.24s var(--ease),
    border-color 0.24s var(--ease);
}

.tag-row:hover {
  background: linear-gradient(90deg, rgba(242, 240, 234, 0.045), transparent 82%);
}

.tag-row.is-editing {
  background: rgba(39, 68, 255, 0.07);
  box-shadow: inset 2px 0 0 var(--blue);
}

.tag-row.is-busy {
  opacity: 0.5;
  pointer-events: none;
}

.tag-row__num {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  font-family: var(--font-mono);
  font-size: 10px;
  line-height: 1;
  color: var(--faint);
  transition:
    background 0.22s var(--ease),
    color 0.22s var(--ease);
}

.tag-row:hover .tag-row__num {
  background: var(--ink);
  color: var(--bg);
}

.tag-row__main {
  min-width: 0;
}

.tag-row__name-line {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 4px 12px;
}

.tag-row__name {
  color: var(--ink);
  font-size: 15px;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: -0.005em;
  overflow-wrap: anywhere;
}

.tag-row__count {
  font-family: var(--font-mono);
  font-size: 10px;
  letter-spacing: 0.04em;
  color: var(--ink-2);
  white-space: nowrap;
}

.tag-row__count span {
  font-size: 8px;
  color: var(--faint);
}

.tag-row__count.is-zero {
  color: var(--faint);
}

.tag-row__bar {
  position: relative;
  height: 2px;
  max-width: 460px;
  margin-top: 9px;
  background: var(--line-soft);
  overflow: hidden;
}

.tag-row__bar span {
  display: block;
  height: 100%;
  background: var(--blue);
  transition: width 0.35s var(--ease);
}

.tag-row__actions {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 5px;
}

.tag-row__actions .btn {
  min-height: 30px;
  padding: 6px 9px;
}

.tag-row__edit-mark {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.12em;
  color: var(--blue-soft);
  white-space: nowrap;
}

/* ---------- inline edit ---------- */

.tag-edit {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
}

.tag-edit__input {
  flex: 1 1 180px;
  min-width: 0;
  height: 36px;
  min-height: 36px;
  padding: 7px 10px;
  font-size: 13px;
}

.tag-edit__save {
  min-height: 36px;
  padding: 7px 12px;
}

.tag-edit__hint {
  margin: 8px 0 0;
}

.empty-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  justify-content: center;
  margin-top: 4px;
}

/* ---------- responsive ---------- */

@media (max-width: 900px) {
  .tags-layout {
    grid-template-columns: minmax(0, 1fr);
  }

  .tag-create {
    position: static;
  }
}

@media (max-width: 640px) {
  .tag-row {
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px 10px;
    padding: 13px 4px;
  }

  .tag-row__num {
    display: none;
  }

  .tag-row__actions {
    gap: 4px;
  }

  .tag-row__actions .btn {
    min-height: 30px;
    padding: 6px 8px;
  }

  .tag-row__edit-mark {
    display: none;
  }

  .tag-edit {
    width: 100%;
  }

  .tag-edit__input {
    flex-basis: 100%;
  }

  .tag-edit > .btn {
    flex: 1;
  }

  .list-bar__right {
    width: 100%;
  }

  .tag-filter {
    flex: 1;
    width: auto;
  }
}
</style>
