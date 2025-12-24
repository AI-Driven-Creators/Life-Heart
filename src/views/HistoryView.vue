<script setup lang="ts">
import { ref, onMounted, computed } from 'vue';
import { useRouter } from 'vue-router';
import { invoke } from '@tauri-apps/api/core';

interface Card {
  id: number;
  insight: string;
  action: string;
  action_completed: boolean;
  immersion_score: number;
  emotion_score: number;
  course_id: string;
  created_at: string;
}

const router = useRouter();
const cards = ref<Card[]>([]);
const loading = ref(true);
const expandedCard = ref<number | null>(null);

// 按日期分組
const groupedCards = computed(() => {
  const groups: Record<string, Card[]> = {};

  for (const card of cards.value) {
    const date = new Date(card.created_at).toLocaleDateString('zh-TW', {
      year: 'numeric',
      month: 'long',
      day: 'numeric',
    });

    if (!groups[date]) {
      groups[date] = [];
    }
    groups[date].push(card);
  }

  return groups;
});

// 載入卡片
async function loadCards() {
  try {
    loading.value = true;
    cards.value = await invoke<Card[]>('get_cards');
  } catch (e) {
    console.error('Failed to load cards:', e);
  } finally {
    loading.value = false;
  }
}

// 切換行動完成狀態
async function toggleAction(cardId: number) {
  try {
    await invoke('toggle_action_completed', { id: cardId });

    // 更新本地狀態
    const card = cards.value.find(c => c.id === cardId);
    if (card) {
      card.action_completed = !card.action_completed;
    }
  } catch (e) {
    console.error('Failed to toggle action:', e);
  }
}

// 展開/收起卡片
function toggleExpand(cardId: number) {
  expandedCard.value = expandedCard.value === cardId ? null : cardId;
}

// 刪除卡片
async function deleteCard(cardId: number) {
  if (!confirm('確定要刪除這張卡片嗎？')) return;

  try {
    await invoke('delete_card', { id: cardId });
    cards.value = cards.value.filter(c => c.id !== cardId);
  } catch (e) {
    console.error('Failed to delete card:', e);
  }
}

// 返回
function goBack() {
  router.push({ name: 'home' });
}

// 格式化課程名稱
function formatCourseName(courseId: string): string {
  if (courseId.includes('10min')) return '10 分鐘';
  if (courseId.includes('30min')) return '30 分鐘';
  return courseId;
}

onMounted(() => {
  loadCards();
});
</script>

<template>
  <div class="immersive-mode min-h-screen p-6">
    <!-- 標題 -->
    <div class="mb-8">
      <button @click="goBack" class="text-white/60 hover:text-white/90 mb-4">
        ← 返回
      </button>
      <h1 class="text-2xl text-white/90 font-light">歷史記錄</h1>
      <p class="text-white/50 mt-2">{{ cards.length }} 張洞察卡片</p>
    </div>

    <!-- 載入中 -->
    <div v-if="loading" class="flex items-center justify-center py-20">
      <div class="text-white/50">載入中...</div>
    </div>

    <!-- 空狀態 -->
    <div v-else-if="cards.length === 0" class="text-center py-20">
      <p class="text-white/50 mb-4">還沒有任何記錄</p>
      <button
        @click="goBack"
        class="btn-primary"
      >
        開始第一堂課
      </button>
    </div>

    <!-- 卡片列表 -->
    <div v-else class="space-y-8">
      <div
        v-for="(dateCards, date) in groupedCards"
        :key="date"
      >
        <!-- 日期標題 -->
        <h2 class="text-white/40 text-sm mb-4">{{ date }}</h2>

        <!-- 該日期的卡片 -->
        <div class="space-y-4">
          <div
            v-for="card in dateCards"
            :key="card.id"
            class="insight-card cursor-pointer"
            @click="toggleExpand(card.id)"
          >
            <!-- 洞察 -->
            <p class="text-white/90 mb-3">{{ card.insight }}</p>

            <!-- 行動（可勾選） -->
            <div
              class="flex items-center gap-3 mb-3"
              @click.stop
            >
              <button
                @click="toggleAction(card.id)"
                :class="[
                  'w-5 h-5 rounded border-2 flex items-center justify-center transition-all',
                  card.action_completed
                    ? 'bg-immersive-accent border-immersive-accent'
                    : 'border-white/30 hover:border-white/50'
                ]"
              >
                <svg
                  v-if="card.action_completed"
                  class="w-3 h-3 text-white"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                >
                  <path
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    stroke-width="3"
                    d="M5 13l4 4L19 7"
                  />
                </svg>
              </button>
              <span
                :class="[
                  'text-sm',
                  card.action_completed ? 'text-white/40 line-through' : 'text-white/70'
                ]"
              >
                {{ card.action }}
              </span>
            </div>

            <!-- 展開詳情 -->
            <div v-if="expandedCard === card.id" class="pt-4 border-t border-white/10">
              <div class="flex justify-between text-sm text-white/50 mb-4">
                <span>{{ formatCourseName(card.course_id) }}</span>
                <div class="flex gap-4">
                  <span>沉浸 {{ card.immersion_score }}/5</span>
                  <span>情緒 {{ card.emotion_score }}/5</span>
                </div>
              </div>

              <!-- 操作按鈕 -->
              <div class="flex gap-2">
                <button
                  @click.stop="deleteCard(card.id)"
                  class="text-red-400/60 hover:text-red-400 text-sm"
                >
                  刪除
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
