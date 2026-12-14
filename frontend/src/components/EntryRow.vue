<script setup>
import { computed } from 'vue'
import { commentCount } from '../stores/blog'
import { formatDate, pad2 } from '../utils/format'

const props = defineProps({
  post: { type: Object, required: true },
  index: { type: Number, default: 0 },
  number: { type: Number, default: null },
  lead: { type: Boolean, default: null },
  comments: { type: Number, default: null },
})

const order = computed(() => pad2(props.number ?? props.index + 1))
const isLead = computed(() => (props.lead === null ? props.index === 0 : props.lead))
const commentTotal = computed(() =>
  props.comments === null ? commentCount(props.post.id) : props.comments,
)
const excerpt = computed(() => props.post.excerpt || '这篇档案暂时没有摘要。')
const date = computed(() => formatDate(props.post.created_at || props.post.updated_at))
</script>

<template>
  <RouterLink
    :to="{ name: 'article', params: { slug: post.slug } }"
    class="entry-row"
    :class="{ 'entry-row--lead': isLead }"
    :aria-label="`阅读：${post.title}`"
  >
    <span class="entry-row__num" aria-hidden="true">{{ order }}</span>

    <span class="entry-row__body">
      <span class="entry-row__title">{{ post.title }}</span>
      <span class="entry-row__excerpt">{{ excerpt }}</span>
      <span class="entry-row__tags">
        <span v-for="tag in post.tags" :key="tag" class="entry-row__tag">[ {{ tag }} ]</span>
      </span>
    </span>

    <span class="entry-row__meta">
      <span class="entry-row__date">{{ date }}</span>
      <span>BY {{ post.author || 'ANONYMOUS' }}</span>
      <span
        v-if="commentTotal > 0"
        class="entry-row__comments"
      >
        {{ pad2(commentTotal) }} {{ commentTotal === 1 ? 'COMMENT' : 'COMMENTS' }}
      </span>
    </span>
  </RouterLink>
</template>

<style scoped>
.entry-row__title,
.entry-row__excerpt,
.entry-row__tags {
  display: block;
}
</style>
