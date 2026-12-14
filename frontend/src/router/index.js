import { createRouter, createWebHistory } from 'vue-router'

import HomeView from '../views/HomeView.vue'
import ArticleView from '../views/ArticleView.vue'
import TagsView from '../views/TagsView.vue'
import ArchiveView from '../views/ArchiveView.vue'
import SearchView from '../views/SearchView.vue'
import AdminView from '../views/AdminView.vue'
import NotFoundView from '../views/NotFoundView.vue'

const routes = [
  {
    path: '/',
    name: 'home',
    component: HomeView,
    meta: { title: 'INDEX' },
  },
  {
    path: '/posts/:slug',
    name: 'article',
    component: ArticleView,
    meta: { title: 'ENTRY' },
  },
  {
    path: '/tags',
    name: 'tags',
    component: TagsView,
    meta: { title: 'TAGS' },
  },
  {
    path: '/archive',
    name: 'archive',
    component: ArchiveView,
    meta: { title: 'ARCHIVE' },
  },
  {
    path: '/search',
    name: 'search',
    component: SearchView,
    meta: { title: 'SEARCH' },
  },
  {
    path: '/admin',
    name: 'admin',
    component: AdminView,
    meta: { title: 'ADMIN' },
  },
  {
    path: '/:pathMatch(.*)*',
    name: 'not-found',
    component: NotFoundView,
    meta: { title: '404' },
  },
]

const router = createRouter({
  history: createWebHistory(),
  routes,
  scrollBehavior(to, from, savedPosition) {
    if (savedPosition) return savedPosition
    if (to.hash) return { el: to.hash, top: 86, behavior: 'smooth' }
    if (to.path === from.path) return false
    return { top: 0 }
  },
})

router.afterEach((to) => {
  document.title = `${to.meta.title || 'CRATE'} — CRATE`
})

export default router
