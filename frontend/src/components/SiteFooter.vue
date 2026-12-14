<script setup>
const marqueeWords = ['CRATE', 'RUST', 'AXUM', 'SQLX', 'SQLITE', 'UTOIPA', 'SWAGGER', 'TOKIO', 'ARCHIVE']
const marqueeRow = [...marqueeWords, ...marqueeWords, ...marqueeWords]
</script>

<template>
  <footer class="site-foot">
    <div class="foot-marquee" aria-hidden="true">
      <div class="foot-marquee__track">
        <div v-for="copy in 2" :key="copy" class="foot-marquee__group">
          <span v-for="(word, index) in marqueeRow" :key="`${copy}-${word}-${index}`" class="foot-marquee__item">
            {{ word }}
          </span>
        </div>
      </div>
    </div>

    <div class="container foot-main">
      <div class="foot-brand">
        <RouterLink class="foot-logo" to="/" aria-label="CRATE 首页">
          <svg class="foot-logo__mark" viewBox="0 0 24 24" aria-hidden="true">
            <path fill="currentColor" d="M2 2h20v20h-8V10H2z" />
          </svg>
          <span class="foot-logo__name">CRATE</span>
        </RouterLink>
        <div class="foot-lines">
          <p>
            <span class="foot-key">STACK</span>
            — RUST / AXUM / SQLX / SQLITE / UTOIPA / SWAGGER
          </p>
          <p>
            <span class="foot-key">API</span>
            — <a href="/api/posts" target="_blank" rel="noreferrer">/api/posts</a> ·
            <a href="/api/tags" target="_blank" rel="noreferrer">/api/tags</a> ·
            <a href="/api/health" target="_blank" rel="noreferrer">/api/health</a> ·
            <a href="/swagger-ui/" target="_blank" rel="noreferrer">/swagger-ui</a>
          </p>
          <p>
            <span class="foot-key">ADMIN</span>
            — X-ADMIN-TOKEN PROTECTED · v0.1.0
          </p>
        </div>
      </div>

      <div class="foot-right">
        <p class="foot-copy">© 2026 CRATE — 用 Rust 写的技术档案</p>
        <div class="barcode" aria-hidden="true"></div>
        <p class="foot-ref">REF. NO. 2026 / 1440 × 1900</p>
        <div class="foot-squares" aria-hidden="true">
          <i v-for="n in 6" :key="n"></i>
        </div>
      </div>
    </div>

    <div class="foot-watermark-wrap" aria-hidden="true">
      <div class="container foot-watermark-inner">
        <span class="foot-watermark">CRATE</span>
      </div>
    </div>
  </footer>
</template>

<style scoped>
.site-foot {
  position: relative;
  z-index: 1;
  margin-top: clamp(10px, 1.2vw, 18px);
  border-top: 1px solid var(--line);
  overflow: hidden;
}

.foot-marquee {
  height: 40px;
  border-bottom: 1px solid var(--line);
  overflow: hidden;
  display: flex;
  align-items: center;
}

.foot-marquee__track {
  display: flex;
  width: max-content;
  animation: foot-marquee 48s linear infinite;
}

.foot-marquee:hover .foot-marquee__track {
  animation-play-state: paused;
}

.foot-marquee__group {
  display: flex;
  flex: none;
}

.foot-marquee__item {
  position: relative;
  display: inline-flex;
  align-items: center;
  padding: 0 28px;
  font-family: var(--font-mono);
  font-size: 9px;
  line-height: 1;
  letter-spacing: 0.08em;
  color: var(--faint);
  white-space: nowrap;
}

.foot-marquee__item::after {
  content: '/';
  position: absolute;
  right: -2px;
  color: rgba(242, 240, 234, 0.2);
}

@keyframes foot-marquee {
  from {
    transform: translateX(0);
  }
  to {
    transform: translateX(-50%);
  }
}

.foot-main {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 40px;
  padding-top: clamp(16px, 1.8vw, 22px);
  padding-bottom: clamp(8px, 1vw, 12px);
}

.foot-brand {
  display: flex;
  flex-direction: column;
  gap: 13px;
  min-width: 0;
}

.foot-logo {
  display: inline-flex;
  align-items: center;
  gap: 9px;
  width: fit-content;
}

.foot-logo__mark {
  width: 20px;
  height: 20px;
  color: var(--ink);
}

.foot-logo__name {
  font-family: var(--font-head);
  font-size: 20px;
  line-height: 1;
  letter-spacing: -0.025em;
}

.foot-lines {
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-family: var(--font-mono);
  font-size: 8.5px;
  line-height: 1.7;
  letter-spacing: 0.055em;
  color: var(--faint);
}

.foot-lines p {
  margin: 0;
}

.foot-lines a {
  color: var(--muted);
  transition: color 0.2s var(--ease);
}

.foot-lines a:hover {
  color: var(--ink);
}

.foot-key {
  color: var(--ink-2);
}

.foot-right {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 10px;
  flex: none;
}

.foot-copy {
  margin: 0;
  color: var(--muted);
  font-size: 11px;
  line-height: 1.7;
  letter-spacing: 0.02em;
}

.barcode {
  width: 168px;
  height: 32px;
  margin-top: 4px;
  opacity: 0.82;
  background-image: repeating-linear-gradient(
    90deg,
    #d9d6cf 0 2px,
    transparent 2px 4px,
    #d9d6cf 4px 5px,
    transparent 5px 8px,
    #d9d6cf 8px 11px,
    transparent 11px 13px,
    #d9d6cf 13px 14px,
    transparent 14px 17px,
    #d9d6cf 17px 18px,
    transparent 18px 21px
  );
}

.foot-ref {
  margin: 0;
  font-family: var(--font-mono);
  font-size: 8px;
  line-height: 1.6;
  letter-spacing: 0.08em;
  color: var(--faint);
}

.foot-squares {
  display: flex;
  gap: 5px;
  margin-top: 2px;
}

.foot-squares i {
  width: 5px;
  height: 5px;
  background: rgba(242, 240, 234, 0.25);
}

.foot-squares i:nth-child(2n) {
  background: rgba(242, 240, 234, 0.42);
}

.foot-watermark-wrap {
  position: relative;
  height: clamp(120px, 15.3vw, 220px);
  overflow: hidden;
}

.foot-watermark-inner {
  position: relative;
  height: 100%;
}

.foot-watermark {
  position: absolute;
  left: var(--gutter);
  top: -0.14em;
  font-family: var(--font-display);
  font-weight: 400;
  font-size: clamp(130px, 19.5vw, 282px);
  line-height: 0.78;
  letter-spacing: 0.006em;
  color: #131316;
  user-select: none;
  white-space: nowrap;
}

@media (max-width: 760px) {
  .foot-main {
    flex-direction: column;
    gap: 28px;
  }
  .foot-right {
    align-items: flex-start;
  }
  .foot-watermark-wrap {
    height: 120px;
  }
  .foot-watermark {
    font-size: 132px;
    top: -0.12em;
  }
}
</style>
