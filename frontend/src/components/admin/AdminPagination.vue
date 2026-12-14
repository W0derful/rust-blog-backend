<script setup>
import { computed } from 'vue'
import { pad2 } from '../../utils/format'
import { PER_PAGE_OPTIONS } from '../../utils/admin'

const props = defineProps({
  page: { type: Number, default: 1 },
  perPage: { type: Number, default: 10 },
  total: { type: Number, default: 0 },
  perPageOptions: { type: Array, default: () => PER_PAGE_OPTIONS },
  loading: { type: Boolean, default: false },
})

const emit = defineEmits(['change-page', 'change-per-page'])

const totalPages = computed(() => Math.max(1, Math.ceil(props.total / Math.max(1, props.perPage))))
const rangeStart = computed(() => (props.total === 0 ? 0 : (props.page - 1) * props.perPage + 1))
const rangeEnd = computed(() => Math.min(props.total, props.page * props.perPage))
const pages = computed(() => buildPages(props.page, totalPages.value))

function buildPages(current, count) {
  if (count <= 7) return Array.from({ length: count }, (_, index) => index + 1)
  const wanted = new Set([1, 2, current - 1, current, current + 1, count - 1, count])
  const numbers = [...wanted].filter((n) => n >= 1 && n <= count).sort((a, b) => a - b)
  const result = []
  let previous = 0
  for (const n of numbers) {
    if (previous && n - previous > 1) result.push('…')
    result.push(n)
    previous = n
  }
  return result
}

function go(target) {
  if (props.loading) return
  if (target < 1 || target > totalPages.value || target === props.page) return
  emit('change-page', target)
}

function changePer(value) {
  if (props.loading || value === props.perPage) return
  emit('change-per-page', value)
}
</script>

<template>
  <nav class="pager" aria-label="分页">
    <p class="pager__info">
      SHOWING <strong>{{ pad2(rangeStart) }}–{{ pad2(rangeEnd) }}</strong> / {{ pad2(total) }}
      <span class="pager__sep" aria-hidden="true">·</span>
      PAGE {{ pad2(page) }} / {{ pad2(totalPages) }}
    </p>

    <div class="pager__controls">
      <button
        class="pager__nav"
        type="button"
        :disabled="loading || page <= 1"
        aria-label="上一页"
        @click="go(page - 1)"
      >
        ← PREV
      </button>

      <template v-for="(item, index) in pages" :key="`${item}-${index}`">
        <span v-if="item === '…'" class="pager__gap" aria-hidden="true">…</span>
        <button
          v-else
          class="pager__num"
          type="button"
          :class="{ 'is-active': item === page }"
          :aria-current="item === page ? 'page' : undefined"
          :aria-label="`第 ${item} 页`"
          :disabled="loading"
          @click="go(item)"
        >
          {{ pad2(item) }}
        </button>
      </template>

      <button
        class="pager__nav"
        type="button"
        :disabled="loading || page >= totalPages"
        aria-label="下一页"
        @click="go(page + 1)"
      >
        NEXT →
      </button>
    </div>

    <div class="pager__size" role="group" aria-label="每页条数">
      <span class="pager__size-label">PER PAGE</span>
      <button
        v-for="option in perPageOptions"
        :key="option"
        class="pager__opt"
        type="button"
        :class="{ 'is-active': option === perPage }"
        :aria-pressed="option === perPage"
        :disabled="loading"
        @click="changePer(option)"
      >
        {{ option }}
      </button>
    </div>
  </nav>
</template>

<style scoped>
.pager {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px 20px;
  padding: 18px 0 2px;
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--faint);
}

.pager__info {
  margin: 0;
  line-height: 1.7;
  white-space: nowrap;
}

.pager__info strong {
  color: var(--ink);
  font-weight: 500;
}

.pager__sep {
  margin: 0 5px;
  color: var(--faint);
}

.pager__controls {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 5px;
}

.pager__nav,
.pager__num,
.pager__opt {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 32px;
  border: 1px solid var(--line);
  border-radius: 0;
  background: transparent;
  color: var(--ink-2);
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  transition:
    background 0.2s var(--ease),
    border-color 0.2s var(--ease),
    color 0.2s var(--ease);
}

.pager__nav {
  padding: 0 11px;
}

.pager__num {
  min-width: 32px;
  padding: 0 6px;
}

.pager__nav:hover:not(:disabled),
.pager__num:hover:not(:disabled),
.pager__opt:hover:not(:disabled) {
  border-color: var(--line-strong);
  color: var(--ink);
  background: rgba(242, 240, 234, 0.04);
}

.pager__nav:disabled,
.pager__num:disabled,
.pager__opt:disabled {
  opacity: 0.38;
  cursor: not-allowed;
}

.pager__num.is-active,
.pager__num.is-active:hover:not(:disabled) {
  background: var(--ink);
  border-color: var(--ink);
  color: var(--bg);
}

.pager__nav:focus-visible,
.pager__num:focus-visible,
.pager__opt:focus-visible {
  outline: 2px solid var(--blue-soft);
  outline-offset: 2px;
}

.pager__gap {
  padding: 0 2px;
  color: var(--faint);
}

.pager__size {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  white-space: nowrap;
}

.pager__size-label {
  margin-right: 3px;
  color: var(--faint);
}

.pager__opt {
  min-width: 30px;
  padding: 0 6px;
}

.pager__opt.is-active,
.pager__opt.is-active:hover:not(:disabled) {
  background: var(--blue);
  border-color: var(--blue);
  color: #fff;
}

@media (max-width: 720px) {
  .pager {
    flex-direction: column;
    align-items: flex-start;
    gap: 12px;
  }

  .pager__controls {
    width: 100%;
  }

  .pager__nav {
    flex: 1;
  }

  .pager__size {
    align-self: flex-end;
  }
}
</style>
