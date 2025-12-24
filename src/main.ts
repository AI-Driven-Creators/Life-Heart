import { createApp } from "vue";
import { createPinia } from "pinia";
import { createRouter, createWebHistory } from "vue-router";
import App from "./App.vue";
import "./styles/main.css";

// 路由配置
const routes = [
  { path: "/", name: "home", component: () => import("./views/HomeView.vue") },
  { path: "/setup", name: "setup", component: () => import("./views/SetupView.vue") },
  { path: "/player", name: "player", component: () => import("./views/PlayerView.vue") },
  { path: "/card", name: "card", component: () => import("./views/CardView.vue") },
  { path: "/history", name: "history", component: () => import("./views/HistoryView.vue") },
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

const pinia = createPinia();
const app = createApp(App);

app.use(pinia);
app.use(router);
app.mount("#app");
