<script setup>
import { onBeforeUnmount, ref, watch } from 'vue'

import { api } from '../api/client'
import { syncPostComments } from '../stores/blog'
import { formatDateTime, pad2 } from '../utils/format'

const props = defineProps({
  postId: { type: Number, required: true },
  initialComments: { type: Array, default: () => [] },
})

const emit = defineEmits(['update:count'])

const comments = ref([...props.initialComments])
const author = ref('')
const content = ref('')
const submitting = ref(false)
const error = ref('')
const success = ref('')
let successTimer = null

watch(
  () => props.initialComments,
  (list) => {
    comments.value = Array.isArray(list) ? [...list] : []
    emit('update:count', comments.value.length)
  },
  { immediate: true },
)

function clearTimer() {
  if (successTimer) {
    clearTimeout(successTimer)
    successTimer = null
  }
}

async function submit() {
  clearTimer()
  error.value = ''
  success.value = ''

  const cleanAuthor = author.value.trim()
  const cleanContent = content.value.trim()
  if (!cleanAuthor || !cleanContent) {
    error.value = '请填写名字和评论内容。'
    return
  }
  if (cleanAuthor.length > 40) {
    error.value = '名字最多 40 个字符。'
    return
  }
  if (cleanContent.length > 1000) {
    error.value = '评论内容最多 1000 个字符。'
    return
  }

  submitting.value = true
  try {
    const created = await api.createComment(props.postId, {
      author: cleanAuthor,
      content: cleanContent,
    })
    comments.value = [...comments.value, created]
    author.value = ''
    content.value = ''
    success.value = '评论已发布。'
    emit('update:count', comments.value.length)
    syncPostComments(props.postId, comments.value)
    successTimer = setTimeout(() => {
      success.value = ''
    }, 4200)
  } catch (err) {
    error.value = err?.message || '评论发布失败，请稍后再试。'
  } finally {
    submitting.value = false
  }
}

onBeforeUnmount(clearTimer)
</script>

<template>
  <section id="comments" class="comments" aria-labelledby="comments-title">
    <div class="comments__head">
      <h2 id="comments-title" class="comments__title">
        COMMENTS <em>/</em> <span>评论</span>
      </h2>
      <span class="comments__count">
        {{ pad2(comments.length) }} {{ comments.length === 1 ? 'RESPONSE' : 'RESPONSES' }}
      </span>
    </div>

    <div v-if="comments.length" class="comment-list">
      <article v-for="(comment, index) in comments" :key="comment.id" class="comment">
        <span class="comment__num" aria-hidden="true">{{ pad2(index + 1) }}</span>
        <div class="comment__body">
          <div class="comment__meta">
            <strong class="comment__author">{{ comment.author }}</strong>
            <time class="comment__time" :datetime="comment.created_at">
              {{ formatDateTime(comment.created_at) }}
            </time>
          </div>
          <p class="comment__text">{{ comment.content }}</p>
        </div>
      </article>
    </div>

    <p v-else class="comments__empty">还没有评论。写下第一条，留下你的阅读记录。</p>

    <form class="comment-form" novalidate @submit.prevent="submit">
      <div class="comment-form__row">
        <input
          v-model="author"
          class="input"
          type="text"
          name="author"
          maxlength="40"
          placeholder="你的名字"
          aria-label="你的名字"
          autocomplete="name"
          :disabled="submitting"
        />
        <textarea
          v-model="content"
          class="textarea"
          name="content"
          rows="1"
          maxlength="1000"
          placeholder="写下你的评论…"
          aria-label="评论内容"
          :disabled="submitting"
        ></textarea>
        <button class="btn comment-form__submit" type="submit" :disabled="submitting">
          {{ submitting ? 'POSTING…' : 'POST COMMENT' }}
        </button>
      </div>
      <div class="comment-form__foot">
        <p v-if="error" class="form-error" role="alert">{{ error }}</p>
        <p v-else-if="success" class="form-success" role="status">{{ success }}</p>
        <p v-else class="form-hint">评论会立即公开显示 · 请保持友善</p>
        <span class="form-hint comment-form__limit">MAX 1000 CHARS</span>
      </div>
    </form>
  </section>
</template>

<style scoped>
.comments {
  margin-top: clamp(30px, 3.6vw, 46px);
  scroll-margin-top: 92px;
}

.comments__head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 16px;
  padding-bottom: 13px;
  border-bottom: 1px solid var(--line);
}

.comments__title {
  margin: 0;
  color: var(--ink);
  font-family: var(--font-mono);
  font-size: 11px;
  font-weight: 500;
  line-height: 1.5;
  letter-spacing: 0.09em;
  text-transform: uppercase;
}

.comments__title em {
  margin: 0 3px;
  color: var(--faint);
  font-style: normal;
  font-weight: 400;
}

.comments__title span {
  font-family: var(--font-body);
  font-size: 13px;
  font-weight: 500;
  letter-spacing: 0.02em;
}

.comments__count {
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 8.5px;
  line-height: 1.5;
  letter-spacing: 0.09em;
  white-space: nowrap;
}

.comment {
  display: grid;
  grid-template-columns: 32px minmax(0, 1fr);
  gap: 12px;
  padding: 17px 0 15px;
  border-bottom: 1px solid var(--line-soft);
}

.comment__num {
  padding-top: 2px;
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1.6;
  letter-spacing: 0.05em;
}

.comment__meta {
  display: flex;
  align-items: baseline;
  flex-wrap: wrap;
  gap: 4px 10px;
}

.comment__author {
  color: var(--ink);
  font-size: 12.5px;
  font-weight: 600;
  line-height: 1.5;
  letter-spacing: 0.01em;
}

.comment__time {
  color: var(--faint);
  font-family: var(--font-mono);
  font-size: 8.5px;
  line-height: 1.5;
  letter-spacing: 0.04em;
}

.comment__text {
  margin: 5px 0 0;
  color: var(--ink-2);
  font-size: 13px;
  line-height: 1.8;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}

.comments__empty {
  margin: 0;
  padding: 22px 0;
  border-bottom: 1px solid var(--line-soft);
  color: var(--muted);
  font-size: 12.5px;
  line-height: 1.8;
}

.comment-form {
  margin-top: 22px;
}

.comment-form__row {
  display: grid;
  grid-template-columns: 180px minmax(0, 1fr) auto;
  gap: 8px;
  align-items: stretch;
}

.comment-form__row .input,
.comment-form__row .textarea {
  height: 46px;
  min-height: 46px;
  padding-block: 11px;
  font-size: 12.5px;
}

.comment-form__row .textarea {
  resize: vertical;
}

.comment-form__submit {
  min-height: 46px;
  padding-inline: 24px;
}

.comment-form__foot {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
  margin-top: 9px;
}

.comment-form__foot p {
  margin: 0;
}

.comment-form__limit {
  white-space: nowrap;
}

.form-success {
  color: var(--lime);
  font-family: var(--font-mono);
  font-size: 10px;
  line-height: 1.6;
  letter-spacing: 0.02em;
}

@media (max-width: 760px) {
  .comment-form__row {
    grid-template-columns: minmax(0, 1fr);
  }
  .comment-form__row .textarea {
    height: 78px;
    min-height: 78px;
  }
  .comment-form__submit {
    width: 100%;
  }
  .comment-form__limit {
    display: none;
  }
  .comment {
    grid-template-columns: 26px minmax(0, 1fr);
    gap: 8px;
    padding: 14px 0;
  }
}
</style>
