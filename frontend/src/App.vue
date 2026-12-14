<script setup>
import SiteHeader from './components/SiteHeader.vue'
import SiteFooter from './components/SiteFooter.vue'
</script>

<template>
  <div class="app-frame">
    <div class="grid-overlay" aria-hidden="true"></div>
    <SiteHeader />
    <div class="app-view">
      <router-view v-slot="{ Component }">
        <transition name="page" mode="out-in">
          <component :is="Component" :key="$route.path" />
        </transition>
      </router-view>
    </div>
    <SiteFooter />
  </div>
</template>
