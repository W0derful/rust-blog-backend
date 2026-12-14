<script setup>
import { computed, nextTick, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { api } from '../../api/client'
import { errorText } from '../../utils/admin'

const props = defineProps({
  /** { text, tone: 'error' | 'info' } — session-expired / logged-out feedback. */
  notice: { type: Object, default: null },
})

const emit = defineEmits(['authenticated', 'dismiss-notice'])

const username = ref('admin')
const password = ref('')
const showPassword = ref(false)
const loading = ref(false)
const errorMessage = ref('')
const passwordInput = ref(null)
const usernameInput = ref(null)

const noticeClass = computed(() =>
  props.notice?.tone === 'error' ? 'notice notice--error' : 'notice',
)

function fillDefault() {
  username.value = 'admin'
  password.value = 'admin123'
  errorMessage.value = ''
  nextTick(() => passwordInput.value?.focus())
}

function clearError() {
  if (errorMessage.value) errorMessage.value = ''
}

async function submit() {
  if (loading.value) return
  const user = username.value.trim()
  const pass = password.value
  if (!user || !pass) {
    errorMessage.value = '请输入管理员账号和密码。'
    nextTick(() => {
      if (!user) usernameInput.value?.focus()
      else passwordInput.value?.focus()
    })
    return
  }

  loading.value = true
  errorMessage.value = ''
  emit('dismiss-notice')
  try {
    const result = await api.adminLogin(user, pass)
    const nextToken = result?.token
    if (!nextToken) throw new Error('登录响应缺少令牌（token）')
    emit('authenticated', nextToken)
  } catch (error) {
    if (error?.status === 401) {
      errorMessage.value = '账号或密码错误，请检查后重试。'
    } else {
      errorMessage.value = errorText(error, '登录失败，请稍后重试。')
    }
    nextTick(() => passwordInput.value?.focus())
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  // Username already defaults to "admin" — focus the password for a fast login.
  passwordInput.value?.focus()
})
</script>

<template>
  <main class="page admin-login">
    <div class="container">
      <div class="login-grid">
        <section class="login-hero">
          <div class="login-hero__top">
            <span class="kicker">RESTRICTED ACCESS / 管理入口</span>
            <span class="label label--faint">SEC. 01 — AUTH</span>
          </div>

          <h1 class="login-hero__title">ADMIN</h1>
          <p class="login-hero__cn">数据看板 <span aria-hidden="true">/</span> 管理台</p>
          <p class="login-hero__desc">
            文章、评论与标签的唯一写入口。使用管理员账号登录后获取
            <code>X-Admin-Token</code>，所有管理端请求都会携带该令牌。
          </p>

          <dl class="login-specs">
            <div class="login-spec">
              <dt>ENDPOINT</dt>
              <dd>POST /api/admin/login</dd>
            </div>
            <div class="login-spec">
              <dt>SESSION</dt>
              <dd>X-Admin-Token · localStorage</dd>
            </div>
            <div class="login-spec">
              <dt>SCOPE</dt>
              <dd>POSTS / COMMENTS / TAGS</dd>
            </div>
            <div class="login-spec">
              <dt>ACCESS</dt>
              <dd>ADMIN ONLY · 受保护</dd>
            </div>
          </dl>

          <div class="login-marks" aria-hidden="true">
            <span class="login-mark login-mark--blue"></span>
            <span class="login-mark login-mark--lime"></span>
            <span class="login-mark login-mark--stripe"></span>
            <span class="login-mark login-mark--plus">+</span>
            <span class="login-mark login-mark--dot"></span>
          </div>
        </section>

        <section class="login-card panel" aria-labelledby="login-title">
          <header class="login-card__head">
            <div>
              <p class="kicker">SECURE LOGIN / 管理员登录</p>
              <h2 id="login-title" class="login-card__title">登录控制台</h2>
            </div>
            <span class="login-card__idx" aria-hidden="true">01</span>
          </header>

          <div v-if="notice" class="notice login-notice" :class="noticeClass" role="status">
            <span class="login-notice__text">{{ notice.text }}</span>
            <button
              class="notice-x"
              type="button"
              aria-label="关闭提示"
              @click="emit('dismiss-notice')"
            >
              ×
            </button>
          </div>

          <form class="login-form" novalidate @submit.prevent="submit">
            <div class="field">
              <label class="field__label" for="admin-username">账号 / USERNAME</label>
              <input
                id="admin-username"
                ref="usernameInput"
                v-model="username"
                class="input"
                type="text"
                name="username"
                autocomplete="username"
                placeholder="admin"
                :disabled="loading"
                @input="clearError"
              />
            </div>

            <div class="field">
              <label class="field__label" for="admin-password">
                密码 / PASSWORD
                <span class="field__hint">默认 admin123</span>
              </label>
              <div class="login-pw">
                <input
                  id="admin-password"
                  ref="passwordInput"
                  v-model="password"
                  class="input login-pw__input"
                  :type="showPassword ? 'text' : 'password'"
                  name="password"
                  autocomplete="current-password"
                  placeholder="输入管理员密码"
                  :disabled="loading"
                  @input="clearError"
                />
                <button
                  class="login-pw__toggle"
                  type="button"
                  :aria-pressed="showPassword"
                  :aria-label="showPassword ? '隐藏密码' : '显示密码'"
                  :disabled="loading"
                  @click="showPassword = !showPassword"
                >
                  {{ showPassword ? 'HIDE' : 'SHOW' }}
                </button>
              </div>
            </div>

            <div v-if="errorMessage" class="notice notice--error login-error" role="alert">
              <span class="login-error__text">{{ errorMessage }}</span>
              <button
                class="notice-x"
                type="button"
                aria-label="关闭错误提示"
                @click="errorMessage = ''"
              >
                ×
              </button>
            </div>

            <button class="btn login-submit" type="submit" :disabled="loading">
              <template v-if="loading">
                <span class="login-spinner" aria-hidden="true"></span>
                正在验证 / VERIFYING…
              </template>
              <template v-else>
                进入控制台 / ENTER CONSOLE
                <span aria-hidden="true">→</span>
              </template>
            </button>
          </form>

          <div class="login-hint">
            <div class="login-hint__head">
              <span class="label label--ink">DEFAULT CREDENTIALS</span>
              <span class="label label--faint">默认账号</span>
            </div>
            <div class="login-hint__body">
              <code class="login-hint__code">admin</code>
              <span class="login-hint__slash" aria-hidden="true">/</span>
              <code class="login-hint__code">admin123</code>
              <button
                class="login-hint__fill"
                type="button"
                :disabled="loading"
                @click="fillDefault"
              >
                填入默认账号 ↗
              </button>
            </div>
            <p class="login-hint__note">
              本地开发默认账号，可通过后端环境变量 ADMIN_USER / ADMIN_PASSWORD / ADMIN_TOKEN 覆盖。
            </p>
          </div>

          <footer class="login-card__foot">
            <RouterLink class="text-link" to="/">← 回到站点</RouterLink>
            <a class="text-link" href="/swagger-ui/" target="_blank" rel="noreferrer">
              Swagger 文档 ↗
            </a>
          </footer>
        </section>
      </div>
    </div>
  </main>
</template>

<style scoped>
.admin-login {
  color-scheme: dark;
  padding-top: clamp(30px, 4.6vw, 64px);
}

.login-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.15fr) minmax(360px, 460px);
  gap: clamp(28px, 5vw, 76px);
  align-items: center;
}

/* ---------- hero ---------- */

.login-hero {
  min-width: 0;
}

.login-hero__top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  flex-wrap: wrap;
  padding-bottom: 18px;
  margin-bottom: clamp(18px, 2.4vw, 30px);
  border-bottom: 1px solid var(--line);
}

.login-hero__title {
  margin: 0;
  font-family: var(--font-head);
  font-weight: 400;
  font-size: clamp(64px, 10.4vw, 166px);
  line-height: 0.82;
  letter-spacing: -0.045em;
  text-transform: uppercase;
  color: var(--ink);
}

.login-hero__cn {
  margin: clamp(16px, 2vw, 26px) 0 0;
  font-size: clamp(19px, 1.9vw, 26px);
  font-weight: 700;
  letter-spacing: -0.01em;
  line-height: 1.35;
  color: var(--ink);
}

.login-hero__cn span {
  margin: 0 6px;
  color: var(--blue-soft);
}

.login-hero__desc {
  margin: 14px 0 0;
  max-width: 520px;
  color: var(--muted);
  font-size: 13px;
  line-height: 1.85;
}

.login-hero__desc code {
  padding: 1px 6px;
  border: 1px solid var(--line);
  background: rgba(242, 240, 234, 0.04);
  color: var(--ink-2);
  font-family: var(--font-mono);
  font-size: 11px;
  white-space: nowrap;
}

.login-specs {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0 clamp(18px, 3vw, 40px);
  margin: clamp(24px, 3vw, 38px) 0 0;
}

.login-spec {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 11px 0 12px;
  border-top: 1px solid var(--line);
  min-width: 0;
}

.login-spec dt {
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.11em;
  text-transform: uppercase;
  color: var(--faint);
}

.login-spec dd {
  margin: 0;
  font-family: var(--font-mono);
  font-size: 11px;
  line-height: 1.6;
  letter-spacing: 0.01em;
  color: var(--ink-2);
  overflow-wrap: anywhere;
}

.login-marks {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: clamp(22px, 3vw, 34px);
}

.login-mark {
  position: relative;
  display: block;
  width: 24px;
  height: 24px;
  flex: none;
}

.login-mark--blue {
  background: var(--blue);
}

.login-mark--lime {
  background: var(--lime);
}

.login-mark--stripe {
  background: repeating-linear-gradient(
    45deg,
    var(--ink) 0 1px,
    transparent 1px 4px
  );
  border: 1px solid var(--line);
}

.login-mark--plus {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--line);
  font-family: var(--font-mono);
  font-size: 14px;
  line-height: 1;
  color: var(--muted);
}

.login-mark--dot {
  width: 24px;
  height: 24px;
  border: 1px solid var(--line-strong);
  border-radius: 50%;
}

.login-mark--dot::after {
  content: '';
  position: absolute;
  inset: 7px;
  border-radius: 50%;
  background: var(--ink);
}

/* ---------- card ---------- */

.login-card {
  min-width: 0;
  padding: clamp(22px, 2.6vw, 32px);
  background: linear-gradient(180deg, rgba(17, 17, 20, 0.94), rgba(11, 11, 13, 0.94));
  border-color: var(--line-strong);
  box-shadow: 0 30px 80px rgba(0, 0, 0, 0.45);
}

.login-card__head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  padding-bottom: 18px;
  margin-bottom: 20px;
  border-bottom: 1px solid var(--line);
}

.login-card__head .kicker {
  margin-bottom: 10px;
}

.login-card__title {
  margin: 0;
  font-family: var(--font-head);
  font-size: clamp(24px, 2.2vw, 30px);
  font-weight: 400;
  line-height: 1.1;
  letter-spacing: -0.02em;
  text-transform: uppercase;
  color: var(--ink);
}

.login-card__idx {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 42px;
  height: 42px;
  flex: none;
  background: var(--blue);
  color: #fff;
  font-family: var(--font-display);
  font-size: 22px;
  line-height: 1;
  letter-spacing: 0.02em;
}

.login-notice,
.login-error {
  align-items: flex-start;
  margin-bottom: 16px;
  font-size: 12px;
  line-height: 1.7;
}

.login-notice__text,
.login-error__text {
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

.login-form {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.login-pw {
  position: relative;
  display: flex;
  align-items: center;
}

.login-pw__input {
  padding-right: 62px;
}

.login-pw__input::-ms-reveal,
.login-pw__input::-ms-clear {
  display: none;
}

.login-pw__toggle {
  position: absolute;
  top: 50%;
  right: 8px;
  transform: translateY(-50%);
  height: 28px;
  padding: 0 8px;
  border: 1px solid var(--line);
  background: transparent;
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: 8px;
  letter-spacing: 0.1em;
  transition:
    color 0.2s var(--ease),
    border-color 0.2s var(--ease);
}

.login-pw__toggle:hover:not(:disabled) {
  color: var(--ink);
  border-color: var(--line-strong);
}

.login-pw__toggle:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.login-submit {
  width: 100%;
  min-height: 46px;
  margin-top: 4px;
  font-size: 11px;
  letter-spacing: 0.12em;
}

.login-spinner {
  width: 12px;
  height: 12px;
  border: 1.5px solid rgba(255, 255, 255, 0.4);
  border-top-color: #fff;
  border-radius: 50%;
  animation: spin 0.75s linear infinite;
}

.login-hint {
  margin-top: 22px;
  padding: 14px 15px;
  border: 1px dashed var(--line);
  background: rgba(242, 240, 234, 0.025);
}

.login-hint__head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 10px;
}

.login-hint__body {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}

.login-hint__code {
  padding: 3px 8px;
  border: 1px solid var(--line);
  background: #0c0c0e;
  color: var(--lime);
  font-family: var(--font-mono);
  font-size: 12px;
  line-height: 1.5;
}

.login-hint__slash {
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 11px;
}

.login-hint__fill {
  margin-left: auto;
  padding: 4px 8px;
  border: 1px solid var(--line);
  background: transparent;
  color: var(--blue-soft);
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.05em;
  transition:
    color 0.2s var(--ease),
    border-color 0.2s var(--ease),
    background 0.2s var(--ease);
}

.login-hint__fill:hover:not(:disabled) {
  color: var(--ink);
  border-color: var(--line-strong);
  background: rgba(242, 240, 234, 0.05);
}

.login-hint__fill:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.login-hint__note {
  margin: 10px 0 0;
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.75;
  letter-spacing: 0.01em;
}

.login-card__foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
  margin-top: 20px;
  padding-top: 16px;
  border-top: 1px solid var(--line);
  font-family: var(--font-mono);
  font-size: 10px;
  letter-spacing: 0.05em;
}

@media (max-width: 960px) {
  .login-grid {
    grid-template-columns: minmax(0, 1fr);
    gap: 28px;
    align-items: start;
  }

  .login-hero__title {
    font-size: clamp(64px, 16vw, 140px);
  }

  .login-card {
    max-width: 560px;
  }
}

@media (max-width: 560px) {
  .login-hero__top {
    padding-bottom: 12px;
    margin-bottom: 16px;
  }

  .login-specs {
    grid-template-columns: minmax(0, 1fr);
  }

  .login-spec {
    padding: 9px 0;
  }

  .login-card {
    padding: 18px 16px;
  }

  .login-card__idx {
    width: 36px;
    height: 36px;
    font-size: 19px;
  }

  .login-hint__fill {
    margin-left: 0;
  }
}
</style>
