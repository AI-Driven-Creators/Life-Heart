<script setup lang="ts">
import { ref } from 'vue';
import { useRouter, useRoute } from 'vue-router';
import { invoke } from '@tauri-apps/api/core';

const router = useRouter();
const route = useRoute();

// 課後資料
const insight = ref('');
const action = ref('');
const immersionScore = ref(3);
const emotionScore = ref(3);

// AI 建議的洞察模板
const insightTemplates = [
  '我發現我其實在___，我需要___。',
  '我一直在___，因為我很在乎___。',
  '我不知道，但我感覺___。',
];

const selectedTemplate = ref(0);

// 使用模板
function useTemplate(index: number) {
  selectedTemplate.value = index;
  insight.value = insightTemplates[index];
}

// 評分
function setImmersionScore(score: number) {
  immersionScore.value = score;
}

function setEmotionScore(score: number) {
  emotionScore.value = score;
}

// 保存卡片
async function saveCard() {
  try {
    const courseId = route.query.courseId as string || 'unknown';

    await invoke('save_card', {
      request: {
        insight: insight.value,
        action: action.value,
        immersion_score: immersionScore.value,
        emotion_score: emotionScore.value,
        course_id: courseId,
      }
    });

    // 導航到首頁或歷史
    router.push({ name: 'home' });
  } catch (e) {
    console.error('Failed to save card:', e);
  }
}

// 跳過保存
function skip() {
  router.push({ name: 'home' });
}

// 重聽收束段
async function replayEnding() {
  // TODO: 實現重播最後 60 秒
  console.log('Replay ending 60s');
}
</script>

<template>
  <div class="immersive-mode min-h-screen p-6 flex flex-col">
    <!-- 標題 -->
    <div class="mb-8 text-center">
      <h1 class="text-2xl text-white/90 font-light mb-2">課程結束</h1>
      <p class="text-white/50">記錄你的洞察</p>
    </div>

    <!-- 卡片內容 -->
    <div class="flex-1 space-y-6">
      <!-- 一句洞察 -->
      <div class="insight-card">
        <label class="text-white/70 text-sm block mb-3">一句洞察</label>

        <!-- 模板選擇 -->
        <div class="flex flex-wrap gap-2 mb-3">
          <button
            v-for="(_, index) in insightTemplates"
            :key="index"
            @click="useTemplate(index)"
            :class="[
              'text-xs px-3 py-1 rounded-full transition-all',
              selectedTemplate === index
                ? 'bg-immersive-accent/50 text-white'
                : 'bg-white/10 text-white/50 hover:bg-white/20'
            ]"
          >
            模板 {{ index + 1 }}
          </button>
        </div>

        <textarea
          v-model="insight"
          placeholder="把剛剛看到的整理成一句話..."
          class="immersive-input h-24 resize-none"
        />
      </div>

      <!-- 最小行動 -->
      <div class="insight-card">
        <label class="text-white/70 text-sm block mb-3">最小行動（2 分鐘內能做）</label>
        <input
          v-model="action"
          placeholder="喝水、伸展、寫下那句話..."
          class="immersive-input"
        />
      </div>

      <!-- 評分 -->
      <div class="insight-card">
        <div class="grid grid-cols-2 gap-6">
          <!-- 沉浸度 -->
          <div>
            <label class="text-white/70 text-sm block mb-3">沉浸度</label>
            <div class="rating-scale">
              <button
                v-for="score in 5"
                :key="score"
                @click="setImmersionScore(score)"
                :class="[
                  'rating-dot',
                  score <= immersionScore ? 'active' : ''
                ]"
              />
            </div>
          </div>

          <!-- 情緒 -->
          <div>
            <label class="text-white/70 text-sm block mb-3">情緒</label>
            <div class="rating-scale">
              <button
                v-for="score in 5"
                :key="score"
                @click="setEmotionScore(score)"
                :class="[
                  'rating-dot',
                  score <= emotionScore ? 'active' : ''
                ]"
              />
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 按鈕區 -->
    <div class="mt-8 space-y-3">
      <button
        @click="saveCard"
        class="btn-primary w-full py-4 rounded-2xl"
        :disabled="!insight.trim()"
      >
        存下來
      </button>

      <div class="flex gap-3">
        <button
          @click="replayEnding"
          class="btn-secondary flex-1"
        >
          重聽收束 60 秒
        </button>
        <button
          @click="skip"
          class="btn-secondary flex-1"
        >
          跳過
        </button>
      </div>
    </div>
  </div>
</template>
