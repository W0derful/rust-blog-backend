import { createApp } from 'vue'

import '@fontsource/anton/400.css'
import '@fontsource/archivo-black/400.css'
import '@fontsource/ibm-plex-mono/400.css'
import '@fontsource/ibm-plex-mono/500.css'
import '@fontsource/inter/400.css'
import '@fontsource/inter/500.css'
import '@fontsource/inter/600.css'
import '@fontsource/inter/700.css'
import '@fontsource/inter/800.css'

import './styles/base.css'
import App from './App.vue'
import router from './router'

createApp(App).use(router).mount('#app')
