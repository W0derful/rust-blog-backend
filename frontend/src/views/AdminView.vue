<script setup>
import { nextTick, onBeforeUnmount, onMounted, provide, ref, watch } from 'vue'
import { RouterLink } from 'vue-router'
import { api } from '../api/client'
import { clearAdminToken, getAdminToken, setAdminToken } from '../utils/auth'
import { pad2 } from '../utils/format'
import { ADMIN_SESSION, errorText, isUnauthorized } from '../utils/admin'
import AdminLogin from '../components/admin/AdminLogin.vue'
import AdminOverview from '../components/admin/AdminOverview.vue'
import AdminPosts from '../components/admin/AdminPosts.vue'
import AdminComments from '../components/admin/AdminComments.vue'
import AdminTags from '../components/admin/AdminTags.vue'

const TABS = [
  { id: 'overview', index: '01', label: 'OVERVIEW', cn: '数据看板' },
  { id: 'posts', index: '02', label: 'POSTS', cn: '文章' },
  { id: 'comments', index: '03', label: 'COMMENTS', cn: '评论' },
  { id: 'tags', index: '04', label: 'TAGS', cn: '标签' },
]

/* ---------- auth state ---------- */

const initialToken = getAdminToken()
const token = ref(initialToken)
const authed = ref(false)
const verifying = ref(Boolean(initialToken))
const activeTab = ref('overview')
const loginNotice = ref(null) // { text, tone: 'error' | 'info' }
const autoCreatePost = ref(false)

/* ---------- dashboard data (shared by Overview + tab counters) ---------- */

const stats = ref(null)
const statsLoading = ref(false)
const statsError = ref('')
const statsSyncedAt = ref('')

let statsPromise = null
let statsSeq = 0
let sessionEpoch = 0

/* ---------- toasts ---------- */

const toasts = ref([])
const toastTimers = new Map()
let toastSeq = 0

function dismissToast(id) {
  const timer = toastTimers.get(id)
  if (timer) {
    clearTimeout(timer)
    toastTimers.delete(id)
  }
  toasts.value = toasts.value.filter((toast) => toast.id !== id)
}

function notify(message, type = 'success') {
  const text = String(message || '').trim()
  if (!text) return
  const id = ++toastSeq
  const ttl = type === 'error' ? 5600 : type === 'info' ? 3800 : 3200
  toasts.value = [...toasts.value, { id, type, text }]
  toastTimers.set(
    id,
    setTimeout(() => dismissToast(id), ttl),
  )
}

onBeforeUnmount(() => {
  for (const timer of toastTimers.values()) clearTimeout(timer)
  toastTimers.clear()
  statsSeq += 1
})

/* ---------- stats ---------- */

function clockNow() {
  const now = new Date()
  return `${pad2(now.getHours())}:${pad2(now.getMinutes())}:${pad2(now.getSeconds())}`
}

async function refreshStats({ silent = false } = {}) {
  if (!token.value) return null
  if (statsPromise) return statsPromise

  const epoch = sessionEpoch
  const seq = ++statsSeq
  statsLoading.value = true
  if (!silent) statsError.value = ''

  const promise = (async () => {
    try {
      const data = await api.adminStats(token.value)
      if (epoch !== sessionEpoch || seq !== statsSeq) return null
      stats.value = data
      statsError.value = ''
      statsSyncedAt.value = clockNow()
      return data
    } catch (error) {
      if (epoch !== sessionEpoch || seq !== statsSeq) return null
      if (isUnauthorized(error)) {
        logout({
          notice: { text: '登录已过期或令牌无效，请重新登录。', tone: 'error' },
        })
        return null
      }
      statsError.value = errorText(error, '数据看板加载失败，请稍后重试。')
      return null
    } finally {
      if (seq === statsSeq) {
        statsLoading.value = false
        statsPromise = null
      }
    }
  })()

  statsPromise = promise
  return promise
}

function onMutated() {
  // A mutation happened in POSTS / COMMENTS / TAGS: refresh counters and the
  // overview snapshot without blocking the child's own refresh.
  refreshStats({ silent: true })
}

/* ---------- session lifecycle ---------- */

function resetSessionState() {
  sessionEpoch += 1
  statsSeq += 1
  statsPromise = null
  stats.value = null
  statsError.value = ''
  statsLoading.value = false
  statsSyncedAt.value = ''
  activeTab.value = 'overview'
  autoCreatePost.value = false
}

function logout({ notice = null } = {}) {
  clearAdminToken()
  token.value = ''
  authed.value = false
  verifying.value = false
  resetSessionState()
  loginNotice.value = notice
}

function handleAuthError(error) {
  if (!isUnauthorized(error)) return false
  if (authed.value || token.value) {
    logout({
      notice: { text: '登录已过期或令牌无效，请重新登录。', tone: 'error' },
    })
  }
  return true
}

async function validateSession() {
  if (!token.value) {
    verifying.value = false
    return
  }
  verifying.value = true
  try {
    const data = await api.adminStats(token.value)
    if (!token.value) return
    stats.value = data
    statsError.value = ''
    statsSyncedAt.value = clockNow()
    authed.value = true
    activeTab.value = 'overview'
  } catch (error) {
    authed.value = false
    if (isUnauthorized(error)) {
      clearAdminToken()
      token.value = ''
      loginNotice.value = { text: '登录状态已失效，请重新登录。', tone: 'error' }
    } else {
      // Backend unreachable — keep the stored token so a reload / retry can
      // validate it once the service is back.
      loginNotice.value = {
        text: `无法验证登录状态：${errorText(error, '后端服务不可用')}`,
        tone: 'error',
      }
    }
  } finally {
    verifying.value = false
  }
}

async function onAuthenticated(newToken) {
  if (!newToken) return
  sessionEpoch += 1
  setAdminToken(newToken)
  token.value = newToken
  loginNotice.value = null
  stats.value = null
  statsError.value = ''
  statsSyncedAt.value = ''
  activeTab.value = 'overview'
  autoCreatePost.value = false
  authed.value = true
  await refreshStats()
}

function handleLogout() {
  logout({ notice: { text: '已退出登录，请重新登录。', tone: 'info' } })
}

/* ---------- tabs ---------- */

const tabButtons = ref([])

function setTabRef(el, index) {
  if (el) tabButtons.value[index] = el
}

function switchTab(id) {
  if (id === activeTab.value) return
  activeTab.value = id
}

function tabCount(id) {
  const current = stats.value
  if (!current) return ''
  if (id === 'posts') return pad2(current.total_posts)
  if (id === 'comments') return pad2(current.total_comments)
  if (id === 'tags') return pad2(current.total_tags)
  return ''
}

function onTabKeydown(event, index) {
  let next = null
  if (event.key === 'ArrowRight') next = (index + 1) % TABS.length
  else if (event.key === 'ArrowLeft') next = (index - 1 + TABS.length) % TABS.length
  else if (event.key === 'Home') next = 0
  else if (event.key === 'End') next = TABS.length - 1
  if (next === null) return
  event.preventDefault()
  switchTab(TABS[next].id)
  nextTick(() => tabButtons.value[next]?.focus())
}

function handleNavigate(tab) {
  if (TABS.some((item) => item.id === tab)) switchTab(tab)
}

function handleNewPost() {
  autoCreatePost.value = true
  activeTab.value = 'posts'
}

function handleAutoCreateConsumed() {
  autoCreatePost.value = false
}

watch(activeTab, (tab) => {
  // Keep the overview fresh when returning to it (data may have changed in
  // another tab or from another client).
  if (tab === 'overview' && authed.value) {
    refreshStats({ silent: Boolean(stats.value) })
  }
})

onMounted(() => {
  if (token.value) validateSession()
})

/* ---------- session provided to the tab components ---------- */

provide(ADMIN_SESSION, {
  get token() {
    return token.value
  },
  notify,
  handleAuthError,
  logout,
})
</script>

<template>
  <!-- verifying a stored token -->
  <main v-if="verifying" class="page admin-page admin-page--verify">
    <div class="container">
      <div class="admin-verify-wrap">
        <div class="admin-verify panel" role="status" aria-live="polite">
          <span class="spinner" aria-hidden="true"></span>
          <div class="admin-verify__body">
            <p class="kicker">AUTHENTICATING SESSION</p>
            <p class="admin-verify__text">正在校验管理令牌，请稍候…</p>
          </div>
          <span class="admin-verify__meta">X-ADMIN-TOKEN / LOCALSTORAGE</span>
        </div>
      </div>
    </div>
  </main>

  <!-- login -->
  <AdminLogin
    v-else-if="!authed"
    :notice="loginNotice"
    @authenticated="onAuthenticated"
    @dismiss-notice="loginNotice = null"
  />

  <!-- console -->
  <main v-else class="page admin-page">
    <div class="container">
      <header class="page-head admin-head">
        <div class="page-head__top">
          <span class="kicker">CONTROL ROOM / 管理后台</span>
          <div class="admin-head__actions">
            <span class="admin-session" aria-live="polite">
              <i class="admin-session__dot" aria-hidden="true"></i>
              <span class="admin-session__cn">已登录</span>
              <span class="admin-session__sep" aria-hidden="true">/</span>
              <span class="admin-session__role">ADMIN · SESSION ACTIVE</span>
            </span>
            <RouterLink class="btn btn--ghost btn--sm" to="/">← 回到站点</RouterLink>
            <a
              class="btn btn--ghost btn--sm"
              href="/swagger-ui/"
              target="_blank"
              rel="noreferrer"
            >
              SWAGGER ↗
            </a>
            <button
              class="btn btn--ghost btn--sm admin-head__logout"
              type="button"
              @click="handleLogout"
            >
              退出登录
            </button>
          </div>
        </div>

        <div class="admin-head__title-row">
          <h1 class="page-head__title admin-head__title">ADMIN</h1>
          <div class="admin-head__sub-block">
            <p class="admin-head__cn">数据看板 <span aria-hidden="true">/</span> 管理台</p>
            <p class="admin-head__desc">
              管理文章、评论与标签 — 写操作实时同步至 SQLite，看板与列表会在每次操作后刷新。
            </p>
            <div class="page-head__meta admin-head__meta">
              <span><i class="dot" aria-hidden="true"></i> SESSION / X-ADMIN-TOKEN</span>
              <span>API / /api/admin/*</span>
              <span v-if="statsSyncedAt">SYNCED / {{ statsSyncedAt }}</span>
            </div>
          </div>
        </div>
      </header>

      <nav class="admin-tabs" role="tablist" aria-label="管理后台分区">
        <button
          v-for="(tab, index) in TABS"
          :id="`admin-tab-${tab.id}`"
          :key="tab.id"
          :ref="(el) => setTabRef(el, index)"
          class="admin-tab"
          :class="{ 'is-active': activeTab === tab.id }"
          type="button"
          role="tab"
          :aria-selected="activeTab === tab.id"
          :aria-controls="`admin-panel-${tab.id}`"
          :tabindex="activeTab === tab.id ? 0 : -1"
          @click="switchTab(tab.id)"
          @keydown="onTabKeydown($event, index)"
        >
          <span class="admin-tab__idx" aria-hidden="true">{{ tab.index }}</span>
          <span class="admin-tab__label">{{ tab.label }}</span>
          <span class="admin-tab__cn">{{ tab.cn }}</span>
          <span
            v-if="tab.id === 'overview' && stats"
            class="admin-tab__live"
            aria-hidden="true"
          >
            <i></i>LIVE
          </span>
          <span v-else-if="tabCount(tab.id)" class="admin-tab__count">
            {{ tabCount(tab.id) }}
          </span>
        </button>
      </nav>

      <section
        :id="`admin-panel-${activeTab}`"
        class="admin-stage"
        role="tabpanel"
        :aria-labelledby="`admin-tab-${activeTab}`"
      >
        <AdminOverview
          v-if="activeTab === 'overview'"
          :stats="stats"
          :loading="statsLoading"
          :error="statsError"
          :synced-at="statsSyncedAt"
          @refresh="refreshStats()"
          @navigate="handleNavigate"
          @new-post="handleNewPost"
        />
        <AdminPosts
          v-else-if="activeTab === 'posts'"
          :stats="stats"
          :auto-create="autoCreatePost"
          @mutated="onMutated"
          @auto-create-consumed="handleAutoCreateConsumed"
        />
        <AdminComments v-else-if="activeTab === 'comments'" @mutated="onMutated" />
        <AdminTags v-else-if="activeTab === 'tags'" @mutated="onMutated" />
      </section>
    </div>
  </main>

  <!-- action toasts -->
  <Teleport to="body">
    <div class="toast-stack" aria-live="polite" aria-atomic="false">
      <TransitionGroup name="toast">
        <div
          v-for="toast in toasts"
          :key="toast.id"
          class="toast"
          :class="`toast--${toast.type}`"
          role="status"
        >
          <span class="toast__tag" aria-hidden="true">
            {{ toast.type === 'error' ? 'ERR' : toast.type === 'info' ? 'INFO' : 'OK' }}
          </span>
          <p class="toast__text">{{ toast.text }}</p>
          <button
            class="toast__close"
            type="button"
            aria-label="关闭提示"
            @click="dismissToast(toast.id)"
          >
            ×
          </button>
        </div>
      </TransitionGroup>
    </div>
  </Teleport>
</template>

<style scoped>
/* ---------- shared page / verifying ---------- */

.admin-page {
  color-scheme: dark;
}

.admin-page--verify {
  padding-top: clamp(40px, 8vw, 110px);
}

.admin-verify-wrap {
  max-width: 620px;
  margin-inline: auto;
}

.admin-verify {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 14px 18px;
  padding: 24px 22px;
  border-color: var(--line-strong);
  background: rgba(13, 13, 15, 0.82);
}

.admin-verify__body {
  flex: 1;
  min-width: 180px;
}

.admin-verify__body .kicker {
  margin-bottom: 6px;
}

.admin-verify__text {
  margin: 0;
  color: var(--ink-2);
  font-size: 13px;
  line-height: 1.7;
}

.admin-verify__meta {
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.09em;
  color: var(--faint);
  white-space: nowrap;
}

/* ---------- page head ---------- */

.admin-head {
  margin-bottom: clamp(20px, 2.6vw, 30px);
}

.admin-head__actions {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}

.admin-head__actions .btn {
  min-height: 34px;
}

.admin-session {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  margin-right: 4px;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.5;
  letter-spacing: 0.07em;
  text-transform: uppercase;
  color: var(--muted);
  white-space: nowrap;
}

.admin-session__dot {
  width: 6px;
  height: 6px;
  flex: none;
  background: var(--blue);
  box-shadow: 0 0 0 3px rgba(39, 68, 255, 0.16);
  animation: admin-pulse 2.8s ease-in-out infinite;
}

.admin-session__cn {
  color: var(--ink);
}

.admin-session__sep {
  color: var(--faint);
}

.admin-session__role {
  color: var(--muted);
}

.admin-head__title-row {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 14px 40px;
}

.admin-head__title {
  margin: 0;
}

.admin-head__sub-block {
  flex: 1 1 300px;
  min-width: 0;
  max-width: 620px;
  padding-bottom: 5px;
}

.admin-head__cn {
  margin: 0;
  font-size: clamp(18px, 1.8vw, 24px);
  font-weight: 700;
  line-height: 1.35;
  letter-spacing: -0.01em;
  color: var(--ink);
}

.admin-head__cn span {
  margin: 0 5px;
  color: var(--blue-soft);
}

.admin-head__desc {
  margin: 7px 0 0;
  color: var(--muted);
  font-size: 12.5px;
  line-height: 1.75;
}

.admin-head__meta {
  margin-top: 13px;
  gap: 6px 18px;
}

@keyframes admin-pulse {
  0%,
  100% {
    opacity: 1;
  }
  50% {
    opacity: 0.35;
  }
}

/* ---------- tabs ---------- */

.admin-tabs {
  display: flex;
  border: 1px solid var(--line);
  background: rgba(13, 13, 15, 0.66);
  margin-bottom: clamp(20px, 2.6vw, 30px);
}

.admin-tab {
  position: relative;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  flex: 1 1 0;
  min-width: 0;
  min-height: 52px;
  padding: 11px 16px;
  border: 0;
  border-right: 1px solid var(--line);
  background: transparent;
  color: var(--ink-2);
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 500;
  line-height: 1.3;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  text-align: left;
  transition:
    background 0.22s var(--ease),
    color 0.22s var(--ease);
}

.admin-tab:last-child {
  border-right: 0;
}

.admin-tab:hover:not(.is-active) {
  background: rgba(242, 240, 234, 0.05);
  color: var(--ink);
}

.admin-tab.is-active {
  background: var(--ink);
  color: var(--bg);
}

.admin-tab__idx {
  font-size: 8px;
  letter-spacing: 0.06em;
  color: var(--faint);
  transition: color 0.22s var(--ease);
}

.admin-tab.is-active .admin-tab__idx {
  color: rgba(8, 8, 10, 0.55);
}

.admin-tab__cn {
  font-family: var(--font-body);
  font-size: 11px;
  font-weight: 400;
  letter-spacing: 0.02em;
  text-transform: none;
  color: var(--muted);
  transition: color 0.22s var(--ease);
}

.admin-tab.is-active .admin-tab__cn {
  color: rgba(8, 8, 10, 0.62);
}

.admin-tab__count {
  margin-left: auto;
  padding: 2px 6px;
  border: 1px solid var(--line);
  font-size: 8px;
  line-height: 1.4;
  letter-spacing: 0.05em;
  color: var(--ink-2);
  transition:
    border-color 0.22s var(--ease),
    color 0.22s var(--ease);
}

.admin-tab.is-active .admin-tab__count {
  border-color: rgba(8, 8, 10, 0.3);
  color: #08080a;
}

.admin-tab__live {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  margin-left: auto;
  font-size: 8px;
  letter-spacing: 0.08em;
  color: var(--lime);
}

.admin-tab__live i {
  width: 5px;
  height: 5px;
  background: var(--lime);
  animation: admin-pulse 2.4s ease-in-out infinite;
}

.admin-tab.is-active .admin-tab__live {
  color: #08080a;
}

.admin-tab.is-active .admin-tab__live i {
  background: #08080a;
}

.admin-stage {
  min-height: 40vh;
}

/* ---------- toasts ---------- */

.toast-stack {
  position: fixed;
  top: calc(var(--header-h) + 14px);
  right: 18px;
  z-index: 200;
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 8px;
  width: min(380px, calc(100vw - 28px));
  pointer-events: none;
}

.toast {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  width: 100%;
  padding: 11px 12px;
  border: 1px solid var(--line-strong);
  border-left: 2px solid var(--lime);
  background: #111114;
  box-shadow: 0 16px 44px rgba(0, 0, 0, 0.55);
  pointer-events: auto;
}

.toast--error {
  border-left-color: var(--danger);
}

.toast--info {
  border-left-color: var(--blue);
}

.toast__tag {
  flex: none;
  margin-top: 1px;
  font-family: var(--font-mono);
  font-size: 8px;
  line-height: 1.7;
  letter-spacing: 0.1em;
  color: var(--lime);
}

.toast--error .toast__tag {
  color: var(--danger);
}

.toast--info .toast__tag {
  color: var(--blue-soft);
}

.toast__text {
  flex: 1;
  min-width: 0;
  margin: 0;
  color: var(--ink);
  font-size: 12px;
  line-height: 1.65;
  overflow-wrap: anywhere;
}

.toast__close {
  flex: none;
  width: 20px;
  height: 20px;
  margin: -2px -3px 0 0;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: 15px;
  line-height: 1;
  transition: color 0.2s var(--ease);
}

.toast__close:hover {
  color: var(--ink);
}

.toast-enter-active,
.toast-leave-active {
  transition:
    opacity 0.24s var(--ease),
    transform 0.24s var(--ease);
}

.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translateX(14px);
}

.toast-move {
  transition: transform 0.24s var(--ease);
}

/* ---------- responsive ---------- */

@media (max-width: 1024px) {
  .admin-head__title-row {
    align-items: flex-start;
  }
}

@media (max-width: 720px) {
  .admin-tabs {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .admin-tab {
    flex: none;
    min-height: 46px;
    padding: 9px 12px;
    border-right: 1px solid var(--line);
    border-bottom: 1px solid var(--line);
  }

  .admin-tab:nth-child(2n) {
    border-right: 0;
  }

  .admin-tab:nth-last-child(-n + 2) {
    border-bottom: 0;
  }

  .admin-tab__cn {
    display: none;
  }

  .admin-tab__count,
  .admin-tab__live {
    margin-left: auto;
  }

  .admin-session {
    margin-right: 0;
  }

  .admin-session__sep,
  .admin-session__role {
    display: none;
  }

  .admin-head__meta {
    gap: 4px 12px;
  }

  .toast-stack {
    top: calc(var(--header-h) + 10px);
    right: 12px;
    left: 12px;
    width: auto;
    align-items: stretch;
  }
}

@media (max-width: 480px) {
  .admin-head__actions {
    width: 100%;
    gap: 6px;
  }

  .admin-head__actions .btn {
    flex: 1 1 auto;
    padding-inline: 10px;
  }

  .admin-session {
    width: 100%;
    margin-bottom: 2px;
  }

  .admin-head__actions .admin-head__logout {
    flex-basis: 100%;
  }
}
</style>
