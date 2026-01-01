<script setup lang="ts">
import { ref } from 'vue';
import { useRouter } from 'vue-router';
import { invoke } from '@tauri-apps/api/core';

const router = useRouter();
const selectedTopic = ref<string | null>(null);
const ttsAvailable = ref<boolean | null>(null);

// 快速選項
const topics = [
  { id: 'stress', label: '壓力' },
  { id: 'relationship', label: '關係' },
  { id: 'goal', label: '目標' },
  { id: 'self_awareness', label: '自我覺察' },
];

// 檢查 TTS 服務狀態
async function checkTtsService() {
  try {
    ttsAvailable.value = await invoke<boolean>('check_tts_service');
  } catch (e) {
    ttsAvailable.value = false;
  }
}

// 開始課程
function startCourse() {
  router.push({
    name: 'setup',
    query: { topic: selectedTopic.value || undefined }
  });
}

// 查看歷史
function viewHistory() {
  router.push({ name: 'history' });
}

// 初始化
checkTtsService();
</script>

<template>
  <div class="immersive-mode flex flex-col items-center justify-center min-h-screen p-6">
    <!-- 標題 -->
    <div class="text-center mb-12">
      <h1 class="text-3xl font-light text-white/90 mb-4">Life Heart</h1>
      <p class="text-white/60 text-lg">沉浸式心靈課程</p>
    </div>

    <!-- 主要問題 -->
    <div class="text-center mb-8">
      <h2 class="text-2xl text-white/80 font-light mb-6">
        今天想釐清什麼？
      </h2>

      <!-- 快速選項 -->
      <div class="flex gap-4 justify-center mb-8">
        <button
          v-for="topic in topics"
          :key="topic.id"
          @click="selectedTopic = topic.id"
          :class="[
            'px-6 py-3 rounded-full transition-all duration-300',
            selectedTopic === topic.id
              ? 'bg-immersive-accent text-white'
              : 'bg-white/10 text-white/70 hover:bg-white/20'
          ]"
        >
          {{ topic.label }}
        </button>
      </div>
    </div>

    <!-- CTA 按鈕 -->
    <div class="flex flex-col gap-4 items-center">
      <button
        @click="startCourse"
        class="btn-primary text-xl px-12 py-4 rounded-2xl"
      >
        開始
      </button>

      <button
        @click="viewHistory"
        class="btn-secondary mt-4"
      >
        查看歷史記錄
      </button>
    </div>

    <!-- TTS 狀態提示 -->
    <div class="absolute bottom-6 left-6 right-6">
      <div
        v-if="ttsAvailable === false"
        class="bg-yellow-500/20 border border-yellow-500/50 rounded-lg p-4 text-yellow-200 text-sm"
      >
        <p class="font-medium mb-1">TTS 服務未設定</p>
        <p class="text-yellow-200/70">
          請在 config.toml 中設定 OpenAI API Key
        </p>
      </div>
      <div
        v-else-if="ttsAvailable === true"
        class="text-green-400/60 text-sm text-center"
      >
        OpenAI TTS 已就緒
      </div>
    </div>
  </div>
</template>
