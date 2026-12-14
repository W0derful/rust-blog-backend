<script setup>
import { computed } from 'vue'
import { pad2 } from '../utils/format'

const props = defineProps({
  stats: {
    type: Object,
    required: true,
  },
})

const cells = computed(() => [
  { key: 'entries', value: pad2(props.stats.totalEntries), label: 'ENTRIES' },
  { key: 'published', value: pad2(props.stats.publishedCount), label: 'PUBLISHED' },
  { key: 'draft', value: pad2(props.stats.draftCount), label: 'DRAFT' },
  { key: 'comments', value: pad2(props.stats.totalComments), label: 'COMMENTS' },
  { key: 'tags', value: pad2(props.stats.totalTags), label: 'TAGS' },
  { key: 'authors', value: pad2(props.stats.totalAuthors), label: 'AUTHORS' },
])
</script>

<template>
  <section class="stat-grid" aria-label="档案数据总览">
    <div class="stat-cell stat-cell--icon" aria-hidden="true">
      <span class="plus"></span>
    </div>
    <div class="stat-cell stat-cell--data">
      <span class="stat-num">{{ cells[0].value }}</span>
      <span class="stat-label">{{ cells[0].label }}</span>
    </div>
    <div class="stat-cell stat-cell--pattern" aria-hidden="true">
      <span class="checker"></span>
    </div>
    <div class="stat-cell stat-cell--data stat-cell--lime">
      <span class="stat-num">{{ cells[1].value }}</span>
      <span class="stat-label">{{ cells[1].label }}</span>
    </div>

    <div class="stat-cell stat-cell--pattern" aria-hidden="true">
      <span class="hatch"></span>
    </div>
    <div class="stat-cell stat-cell--data">
      <span class="stat-num">{{ cells[2].value }}</span>
      <span class="stat-label">{{ cells[2].label }}</span>
    </div>
    <div class="stat-cell stat-cell--icon" aria-hidden="true">
      <span class="target"><i></i></span>
    </div>
    <div class="stat-cell stat-cell--data">
      <span class="stat-num">{{ cells[3].value }}</span>
      <span class="stat-label">{{ cells[3].label }}</span>
    </div>

    <div class="stat-cell stat-cell--blue" aria-hidden="true"></div>
    <div class="stat-cell stat-cell--data">
      <span class="stat-num">{{ cells[4].value }}</span>
      <span class="stat-label">{{ cells[4].label }}</span>
    </div>
    <div class="stat-cell stat-cell--icon" aria-hidden="true">
      <span class="triangle"></span>
    </div>
    <div class="stat-cell stat-cell--data">
      <span class="stat-num">{{ cells[5].value }}</span>
      <span class="stat-label">{{ cells[5].label }}</span>
    </div>
  </section>
</template>

<style scoped>
.stat-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 5px;
  width: 100%;
  max-width: 372px;
  justify-self: end;
}

.stat-cell {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  justify-content: center;
  min-height: clamp(72px, 6.1vw, 88px);
  padding: 9px 11px;
  border: 1px solid var(--line-soft);
  overflow: hidden;
}

.stat-cell--icon,
.stat-cell--pattern {
  align-items: center;
  justify-content: center;
  padding: 8px;
}

.stat-cell--lime {
  background: var(--lime);
  border-color: var(--lime);
  color: #08080a;
}

.stat-cell--blue {
  background: var(--blue);
  border-color: var(--blue);
}

.stat-num {
  font-family: var(--font-display);
  font-weight: 400;
  font-size: clamp(30px, 2.9vw, 42px);
  line-height: 0.86;
  letter-spacing: 0.01em;
}

.stat-label {
  margin-top: 5px;
  font-family: var(--font-mono);
  font-size: 8px;
  line-height: 1.2;
  letter-spacing: 0.1em;
  color: var(--muted);
  white-space: nowrap;
}

.stat-cell--lime .stat-label {
  color: rgba(8, 8, 10, 0.72);
}

.plus {
  position: relative;
  display: block;
  width: 24px;
  height: 24px;
}

.plus::before,
.plus::after {
  content: '';
  position: absolute;
  background: var(--ink);
  opacity: 0.85;
}

.plus::before {
  left: 50%;
  top: 0;
  width: 1px;
  height: 100%;
  transform: translateX(-0.5px);
}

.plus::after {
  top: 50%;
  left: 0;
  height: 1px;
  width: 100%;
  transform: translateY(-0.5px);
}

.checker {
  display: block;
  width: 42px;
  height: 42px;
  background-image:
    linear-gradient(45deg, var(--ink) 25%, transparent 25%, transparent 75%, var(--ink) 75%),
    linear-gradient(45deg, var(--ink) 25%, transparent 25%, transparent 75%, var(--ink) 75%);
  background-size: 16px 16px;
  background-position:
    0 0,
    8px 8px;
}

.hatch {
  display: block;
  width: 42px;
  height: 42px;
  background-image: repeating-linear-gradient(
    -45deg,
    var(--ink) 0,
    var(--ink) 1.5px,
    transparent 1.5px,
    transparent 7px
  );
  opacity: 0.9;
}

.target {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 42px;
  height: 42px;
  border: 1.5px solid var(--ink);
  border-radius: 50%;
}

.target i {
  width: 8px;
  height: 8px;
  background: var(--ink);
  border-radius: 50%;
}

.triangle {
  display: block;
  width: 0;
  height: 0;
  border-left: 21px solid transparent;
  border-right: 21px solid transparent;
  border-bottom: 36px solid var(--ink);
}

@media (max-width: 1080px) {
  .stat-grid {
    max-width: 430px;
  }
}

@media (max-width: 560px) {
  .stat-grid {
    gap: 5px;
    max-width: none;
  }
  .stat-cell {
    min-height: 70px;
    padding: 8px 9px;
  }
  .stat-num {
    font-size: 28px;
  }
  .stat-label {
    font-size: 7px;
    letter-spacing: 0.06em;
  }
  .checker,
  .hatch,
  .target {
    width: 32px;
    height: 32px;
  }
  .checker {
    background-size: 12px 12px;
    background-position:
      0 0,
      6px 6px;
  }
  .triangle {
    border-left-width: 16px;
    border-right-width: 16px;
    border-bottom-width: 28px;
  }
}
</style>
