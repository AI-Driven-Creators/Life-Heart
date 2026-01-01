<script setup lang="ts">
import { ref, computed } from 'vue';
import { useRouter, useRoute } from 'vue-router';

const router = useRouter();
const route = useRoute();

// 設定選項
const voiceType = ref<'onyx' | 'nova' | 'alloy' | 'shimmer' | 'echo' | 'fable'>('onyx');
const speed = ref<number>(0.8);
const interval = ref<number>(20);  // 語音播完後等待秒數
const musicType = ref<'ambient' | 'piano' | 'nature'>('ambient');
const duration = ref<10 | 30>(10);

const voiceOptions = [
  { value: 'onyx', label: '沉穩男聲' },
  { value: 'nova', label: '溫暖女聲' },
  { value: 'alloy', label: '中性' },
  { value: 'shimmer', label: '清亮女聲' },
  { value: 'echo', label: '沉穩' },
  { value: 'fable', label: '英式口音' },
];

const speedOptions = [
  { value: 0.5, label: '很慢' },
  { value: 0.6, label: '慢' },
  { value: 0.7, label: '稍慢' },
  { value: 0.8, label: '適中' },
  { value: 0.9, label: '稍快' },
  { value: 1.0, label: '正常' },
];

const intervalOptions = [
  { value: 5, label: '5 秒' },
  { value: 10, label: '10 秒' },
  { value: 20, label: '20 秒' },
  { value: 30, label: '30 秒' },
  { value: 60, label: '60 秒' },
];

// 背景音樂選項（暫時隱藏）
// const musicOptions = [
//   { value: 'ambient', label: '氛圍' },
//   { value: 'piano', label: '鋼琴' },
//   { value: 'nature', label: '自然' },
// ];

const durationOptions: { value: 10 | 30; label: string }[] = [
  { value: 10, label: '10 分鐘' },
  { value: 30, label: '30 分鐘' },
];

// 從首頁傳來的主題
const topic = computed(() => route.query.topic as string || null);

// 開始課程
function startCourse() {
  router.push({
    name: 'player',
    query: {
      topic: topic.value,
      voice: voiceType.value,
      speed: speed.value.toString(),
      interval: interval.value.toString(),
      music: musicType.value,
      duration: duration.value.toString(),
    }
  });
}

// 返回
function goBack() {
  router.back();
}
</script>

<template>
  <div class="immersive-mode min-h-screen p-6 flex flex-col">
    <!-- 標題 -->
    <div class="mb-8">
      <button @click="goBack" class="text-white/60 hover:text-white/90 mb-4">
        ← 返回
      </button>
      <h1 class="text-2xl text-white/90 font-light">課前設定</h1>
      <p class="text-white/50 mt-2">調整到最舒適的狀態</p>
    </div>

    <!-- 設定區域 -->
    <div class="flex-1 space-y-8">
      <!-- 課程時長 -->
      <div>
        <label class="text-white/70 text-sm block mb-3">課程時長</label>
        <div class="flex gap-3">
          <button
            v-for="option in durationOptions"
            :key="option.value"
            @click="duration = option.value"
            :class="[
              'flex-1 py-4 rounded-xl transition-all duration-300',
              duration === option.value
                ? 'bg-immersive-accent text-white'
                : 'bg-white/10 text-white/70 hover:bg-white/20'
            ]"
          >
            {{ option.label }}
          </button>
        </div>
      </div>

      <!-- 聲音 -->
      <div>
        <label class="text-white/70 text-sm block mb-3">聲音</label>
        <div class="flex gap-3">
          <button
            v-for="option in voiceOptions"
            :key="option.value"
            @click="voiceType = option.value as any"
            :class="[
              'flex-1 py-3 rounded-xl text-sm transition-all duration-300',
              voiceType === option.value
                ? 'bg-immersive-accent text-white'
                : 'bg-white/10 text-white/70 hover:bg-white/20'
            ]"
          >
            {{ option.label }}
          </button>
        </div>
      </div>

      <!-- 語速 -->
      <div>
        <label class="text-white/70 text-sm block mb-3">語速</label>
        <div class="flex gap-3 flex-wrap">
          <button
            v-for="option in speedOptions"
            :key="option.value"
            @click="speed = option.value"
            :class="[
              'flex-1 min-w-[60px] py-3 rounded-xl text-sm transition-all duration-300',
              speed === option.value
                ? 'bg-immersive-accent text-white'
                : 'bg-white/10 text-white/70 hover:bg-white/20'
            ]"
          >
            {{ option.label }}
          </button>
        </div>
      </div>

      <!-- 間隔時間 -->
      <div>
        <label class="text-white/70 text-sm block mb-3">語音間隔</label>
        <div class="flex gap-3">
          <button
            v-for="option in intervalOptions"
            :key="option.value"
            @click="interval = option.value"
            :class="[
              'flex-1 py-3 rounded-xl text-sm transition-all duration-300',
              interval === option.value
                ? 'bg-immersive-accent text-white'
                : 'bg-white/10 text-white/70 hover:bg-white/20'
            ]"
          >
            {{ option.label }}
          </button>
        </div>
      </div>

      <!-- 音樂（暫時隱藏）-->
      <!-- <div>
        <label class="text-white/70 text-sm block mb-3">背景音樂</label>
        <div class="flex gap-3">
          <button
            v-for="option in musicOptions"
            :key="option.value"
            @click="musicType = option.value as any"
            :class="[
              'flex-1 py-3 rounded-xl text-sm transition-all duration-300',
              musicType === option.value
                ? 'bg-immersive-accent text-white'
                : 'bg-white/10 text-white/70 hover:bg-white/20'
            ]"
          >
            {{ option.label }}
          </button>
        </div>
      </div> -->
    </div>

    <!-- 開始按鈕 -->
    <div class="mt-8">
      <button
        @click="startCourse"
        class="btn-primary w-full text-xl py-5 rounded-2xl"
      >
        開始
      </button>
    </div>
  </div>
</template>
