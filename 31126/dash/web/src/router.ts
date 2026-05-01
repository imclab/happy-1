import { createRouter, createWebHistory } from 'vue-router'

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', redirect: '/processes' },
    { path: '/processes', component: () => import('./views/ProcessesView.vue') },
    { path: '/system', component: () => import('./views/SystemView.vue') },
    { path: '/daemons', component: () => import('./views/DaemonsView.vue') },
    { path: '/network', component: () => import('./views/NetworkView.vue') },
    { path: '/login-items', component: () => import('./views/LoginItemsView.vue') },
    { path: '/actions', component: () => import('./views/ActionsView.vue') },
    { path: '/agents', component: () => import('./views/AgentsView.vue') },
  ],
})
