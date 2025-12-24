import { defineStore } from 'pinia';
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';

export interface Card {
  id: number;
  insight: string;
  action: string;
  action_completed: boolean;
  immersion_score: number;
  emotion_score: number;
  course_id: string;
  created_at: string;
}

export interface CreateCardRequest {
  insight: string;
  action: string;
  immersion_score: number;
  emotion_score: number;
  course_id: string;
}

export const useCardsStore = defineStore('cards', () => {
  // 狀態
  const cards = ref<Card[]>([]);
  const isLoading = ref(false);
  const error = ref<string | null>(null);

  // 方法
  async function fetchCards() {
    isLoading.value = true;
    error.value = null;
    try {
      cards.value = await invoke<Card[]>('get_cards');
    } catch (e) {
      error.value = String(e);
      console.error('Failed to fetch cards:', e);
    } finally {
      isLoading.value = false;
    }
  }

  async function saveCard(request: CreateCardRequest): Promise<number | null> {
    try {
      const id = await invoke<number>('save_card', { request });
      // 重新載入卡片列表
      await fetchCards();
      return id;
    } catch (e) {
      error.value = String(e);
      console.error('Failed to save card:', e);
      return null;
    }
  }

  async function toggleActionCompleted(cardId: number): Promise<boolean> {
    try {
      const newState = await invoke<boolean>('toggle_action_completed', { id: cardId });
      // 更新本地狀態
      const card = cards.value.find(c => c.id === cardId);
      if (card) {
        card.action_completed = newState;
      }
      return newState;
    } catch (e) {
      error.value = String(e);
      console.error('Failed to toggle action:', e);
      return false;
    }
  }

  async function deleteCard(cardId: number): Promise<boolean> {
    try {
      await invoke('delete_card', { id: cardId });
      cards.value = cards.value.filter(c => c.id !== cardId);
      return true;
    } catch (e) {
      error.value = String(e);
      console.error('Failed to delete card:', e);
      return false;
    }
  }

  async function updateCard(cardId: number, insight: string, action: string): Promise<boolean> {
    try {
      await invoke('update_card', { id: cardId, insight, action });
      // 更新本地狀態
      const card = cards.value.find(c => c.id === cardId);
      if (card) {
        card.insight = insight;
        card.action = action;
      }
      return true;
    } catch (e) {
      error.value = String(e);
      console.error('Failed to update card:', e);
      return false;
    }
  }

  function getCardById(cardId: number): Card | undefined {
    return cards.value.find(c => c.id === cardId);
  }

  return {
    // 狀態
    cards,
    isLoading,
    error,
    // 方法
    fetchCards,
    saveCard,
    toggleActionCompleted,
    deleteCard,
    updateCard,
    getCardById,
  };
});
