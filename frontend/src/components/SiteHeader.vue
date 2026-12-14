<script setup>
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'

const route = useRoute()
const router = useRouter()

const query = ref('')
const menuOpen = ref(false)
const desktopSearch = ref(null)
const mobileSearch = ref(null)

watch(
  () => route.query.q,
  (value) => {
    if (route.name === 'search') query.value = typeof value === 'string' ? value : ''
  },
  { immediate: true },
)

watch(
  () => route.fullPath,
  () => {
    menuOpen.value = false
  },
)

const navItems = [
  { label: 'INDEX', to: '/', match: ['home', 'article'] },
  { label: 'TAGS', to: '/tags', match: ['tags'] },
  { label: 'ARCHIVE', to: '/archive', match: ['archive'] },
  { label: 'ADMIN', to: '/admin', match: ['admin'], admin: true },
]

function isActive(item) {
  return item.match.includes(route.name)
}

function submitSearch() {
  const keyword = query.value.trim()
  if (!keyword) {
    focusSearch()
    return
  }
  menuOpen.value = false
  router.push({ name: 'search', query: { q: keyword } })
}

function focusSearch() {
  const isCompact = window.matchMedia('(max-width: 1024px)').matches
  if (isCompact) {
    menuOpen.value = true
    nextTick(() => mobileSearch.value?.focus())
  } else {
    desktopSearch.value?.focus()
  }
}

function onKeydown(event) {
  const target = event.target
  const tag = target?.tagName
  const typing =
    tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target?.isContentEditable
  if (event.key === '/' && !typing && !event.metaKey && !event.ctrlKey && !event.altKey) {
    event.preventDefault()
    focusSearch()
  }
  if (event.key === 'Escape') {
    menuOpen.value = false
    if (document.activeElement === desktopSearch.value) desktopSearch.value.blur()
    if (document.activeElement === mobileSearch.value) mobileSearch.value.blur()
  }
}

onMounted(() => window.addEventListener('keydown', onKeydown))
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))
</script>

<template>
  <header class="site-head">
    <span class="site-head__plus site-head__plus--l" aria-hidden="true">+</span>
    <span class="site-head__plus site-head__plus--r" aria-hidden="true">+</span>

    <div class="container site-head__inner">
      <RouterLink class="brand" to="/" aria-label="CRATE 首页">
        <svg class="brand__mark" viewBox="0 0 24 24" aria-hidden="true">
          <path fill="currentColor" d="M2 2h20v20h-8V10H2z" />
        </svg>
        <span class="brand__name">CRATE</span>
        <span class="brand__slash" aria-hidden="true">/</span>
        <span class="brand__sub">技术档案 / RUST-BACKEND</span>
      </RouterLink>

      <nav class="site-nav" aria-label="主导航">
        <RouterLink
          v-for="item in navItems"
          :key="item.label"
          :to="item.to"
          class="site-nav__link"
          :class="{
            'is-active': isActive(item),
            'site-nav__link--admin': item.admin,
          }"
        >
          {{ item.label }}
        </RouterLink>
      </nav>

      <div class="site-head__right">
        <form class="head-search" role="search" @submit.prevent="submitSearch">
          <input
            ref="desktopSearch"
            v-model="query"
            class="head-search__input"
            type="search"
            name="q"
            placeholder="SEARCH ARTICLES"
            aria-label="搜索文章"
            autocomplete="off"
          />
          <kbd class="head-search__key" aria-hidden="true">/</kbd>
        </form>

        <span class="head-sys">
          <span class="head-sys__dot" aria-hidden="true"></span>
          SYS.OK
        </span>

        <button
          class="menu-toggle"
          type="button"
          :aria-expanded="menuOpen"
          aria-controls="mobile-menu"
          @click="menuOpen = !menuOpen"
        >
          {{ menuOpen ? 'CLOSE' : 'MENU' }}
          <span class="menu-toggle__icon" :class="{ 'is-open': menuOpen }" aria-hidden="true">
            <i></i>
            <i></i>
          </span>
        </button>
      </div>
    </div>

    <Transition name="menu">
      <div v-if="menuOpen" id="mobile-menu" class="mobile-menu">
        <div class="container">
          <form class="mobile-search" role="search" @submit.prevent="submitSearch">
            <input
              ref="mobileSearch"
              v-model="query"
              class="input"
              type="search"
              name="q-mobile"
              placeholder="搜索文章 / SEARCH ARTICLES"
              aria-label="搜索文章"
              autocomplete="off"
            />
            <button class="btn btn--sm" type="submit">SEARCH</button>
          </form>
          <nav class="mobile-nav" aria-label="移动端导航">
            <RouterLink
              v-for="item in navItems"
              :key="item.label"
              :to="item.to"
              class="mobile-nav__link"
              :class="{ 'is-active': isActive(item) }"
              @click="menuOpen = false"
            >
              <span>{{ item.label }}</span>
              <span class="mono">↗</span>
            </RouterLink>
          </nav>
          <div class="mobile-meta">
            <span><i class="dot"></i> SYS.OK</span>
            <span>AXUM / SQLX / SQLITE</span>
          </div>
        </div>
      </div>
    </Transition>
  </header>
</template>

<style scoped>
.site-head {
  position: sticky;
  top: 0;
  z-index: 60;
  height: var(--header-h);
  background: rgba(8, 8, 10, 0.9);
  border-bottom: 1px solid var(--line);
  backdrop-filter: blur(16px);
  -webkit-backdrop-filter: blur(16px);
}

.site-head__plus {
  position: absolute;
  top: 19px;
  font-family: var(--font-mono);
  font-size: 15px;
  line-height: 1;
  color: var(--faint);
  pointer-events: none;
  user-select: none;
}

.site-head__plus--l {
  left: 18px;
}

.site-head__plus--r {
  right: 18px;
}

.site-head__inner {
  display: flex;
  align-items: center;
  gap: 24px;
  height: 100%;
}

.brand {
  display: inline-flex;
  align-items: center;
  gap: 9px;
  flex: none;
  min-width: 0;
}

.brand__mark {
  width: 21px;
  height: 21px;
  color: var(--ink);
  flex: none;
}

.brand__name {
  font-family: var(--font-head);
  font-size: 19px;
  line-height: 1;
  letter-spacing: -0.025em;
  color: var(--ink);
}

.brand__slash {
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--faint);
  margin-inline: -2px;
}

.brand__sub {
  font-family: var(--font-mono);
  font-size: 10px;
  line-height: 1.4;
  letter-spacing: 0.08em;
  color: var(--muted);
  white-space: nowrap;
}

.site-nav {
  display: flex;
  align-items: center;
  gap: clamp(20px, 2.3vw, 34px);
  margin-left: clamp(28px, 8.4vw, 122px);
}

.site-nav__link {
  position: relative;
  padding: 6px 0;
  font-family: var(--font-mono);
  font-size: 10px;
  line-height: 1.4;
  letter-spacing: 0.11em;
  color: var(--muted);
  transition: color 0.2s var(--ease);
}

.site-nav__link:hover {
  color: var(--ink);
}

.site-nav__link.is-active {
  color: var(--ink);
}

.site-nav__link.is-active::after {
  content: '';
  position: absolute;
  left: 0;
  right: 0;
  bottom: 1px;
  height: 1px;
  background: var(--ink);
}

.site-nav__link--admin {
  color: var(--blue-soft);
}

.site-nav__link--admin:hover {
  color: var(--ink);
}

.site-nav__link--admin.is-active::after {
  background: var(--blue-soft);
}

.site-head__right {
  display: flex;
  align-items: center;
  gap: 48px;
  padding-right: 32px;
  margin-left: auto;
  flex: none;
}

.head-search {
  display: flex;
  align-items: center;
  gap: 8px;
  width: clamp(170px, 15vw, 215px);
  height: 34px;
  padding: 0 7px 0 10px;
  border: 1px solid var(--line);
  background: rgba(13, 13, 15, 0.72);
  transition: border-color 0.2s var(--ease);
}

.head-search:focus-within {
  border-color: var(--line-strong);
}

.head-search__input {
  flex: 1;
  min-width: 0;
  height: 100%;
  padding: 0;
  border: 0;
  outline: none;
  background: transparent;
  color: var(--ink);
  font-family: var(--font-mono);
  font-size: 10px;
  letter-spacing: 0.07em;
  text-transform: uppercase;
}

.head-search__input::placeholder {
  color: var(--faint);
}

.head-search__input::-webkit-search-cancel-button {
  display: none;
}

.head-search__key {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 20px;
  border: 1px solid var(--line);
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1;
  flex: none;
}

.head-sys {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.1em;
  color: var(--muted);
  white-space: nowrap;
}

.head-sys__dot {
  width: 5px;
  height: 5px;
  background: var(--blue);
  box-shadow: 0 0 0 3px rgba(39, 68, 255, 0.16);
  animation: sys-pulse 2.8s ease-in-out infinite;
}

@keyframes sys-pulse {
  0%,
  100% {
    opacity: 1;
  }
  50% {
    opacity: 0.4;
  }
}

.menu-toggle {
  display: none;
  align-items: center;
  gap: 9px;
  height: 34px;
  padding: 0 11px;
  border: 1px solid var(--line);
  background: transparent;
  color: var(--ink);
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.1em;
}

.menu-toggle__icon {
  display: flex;
  flex-direction: column;
  gap: 4px;
  width: 12px;
}

.menu-toggle__icon i {
  display: block;
  height: 1px;
  background: currentColor;
  transition: transform 0.2s var(--ease);
}

.menu-toggle__icon.is-open i:first-child {
  transform: translateY(2.5px) rotate(45deg);
}

.menu-toggle__icon.is-open i:last-child {
  transform: translateY(-2.5px) rotate(-45deg);
}

.mobile-menu {
  position: absolute;
  top: var(--header-h);
  left: 0;
  right: 0;
  padding: 18px 0 22px;
  background: rgba(10, 10, 12, 0.98);
  border-bottom: 1px solid var(--line);
  backdrop-filter: blur(18px);
}

.mobile-search {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

.mobile-nav {
  display: flex;
  flex-direction: column;
  border-top: 1px solid var(--line);
}

.mobile-nav__link {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 0;
  border-bottom: 1px solid var(--line);
  color: var(--muted);
  font-family: var(--font-mono);
  font-size: 12px;
  letter-spacing: 0.1em;
}

.mobile-nav__link.is-active {
  color: var(--ink);
}

.mobile-meta {
  display: flex;
  justify-content: space-between;
  gap: 16px;
  padding-top: 16px;
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.08em;
}

.mobile-meta .dot {
  margin-right: 6px;
}

.menu-enter-active,
.menu-leave-active {
  transition:
    opacity 0.2s var(--ease),
    transform 0.2s var(--ease);
}

.menu-enter-from,
.menu-leave-to {
  opacity: 0;
  transform: translateY(-6px);
}

@media (max-width: 1200px) {
  .site-nav {
    margin-left: 36px;
    gap: 22px;
  }
  .brand__sub {
    display: none;
  }
  .site-head__right {
    gap: 22px;
    padding-right: 0;
  }
  .site-head__plus {
    display: none;
  }
}

@media (max-width: 1024px) {
  .site-nav,
  .head-search,
  .head-sys {
    display: none;
  }
  .menu-toggle {
    display: inline-flex;
  }
  .site-head__right {
    gap: 10px;
  }
  .brand__sub {
    display: inline;
  }
}

@media (max-width: 560px) {
  .brand__sub,
  .brand__slash {
    display: none;
  }
  .brand__name {
    font-size: 18px;
  }
  .site-head__inner {
    gap: 12px;
  }
}
</style>
