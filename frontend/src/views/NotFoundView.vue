<script setup>
import { useRoute } from 'vue-router'

const route = useRoute()
</script>

<template>
  <main class="page">
    <div class="container">
      <div class="page-head">
        <div class="page-head__top">
          <span class="kicker">ERROR / 404</span>
          <span class="page-head__meta">SYS.NOT_FOUND</span>
        </div>
        <h1 class="page-head__title">LOST<br />ENTRY</h1>
        <p class="page-head__sub">
          <strong>页面不存在</strong>
          <span>路径 {{ route.fullPath }} 没有对应的档案记录。</span>
        </p>
      </div>
      <div class="notfound-actions">
        <RouterLink class="btn" to="/">← 返回 INDEX</RouterLink>
        <RouterLink class="btn btn--ghost" to="/archive">查看 ARCHIVE</RouterLink>
      </div>
    </div>
  </main>
</template>

<style scoped>
.notfound-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}
</style>
