import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';

export interface CourseSettings {
  voice_type: 'onyx' | 'nova' | 'alloy' | 'shimmer' | 'echo' | 'fable';
  speed: number;  // 語速 0.5-1.0
  music_type: 'ambient' | 'piano' | 'nature';
  voice_volume: number;
  music_volume: number;
}

export interface CourseProgress {
  course_id: string;
  current_scene_index: number;
  total_scenes: number;
  elapsed_seconds: number;
  total_seconds: number;
  state: 'idle' | 'playing' | 'paused' | 'completed' | { silence: { remaining_seconds: number } };
}

export const useCourseStore = defineStore('course', () => {
  // 狀態
  const currentCourseId = ref<string | null>(null);
  const settings = ref<CourseSettings>({
    voice_type: 'onyx',
    speed: 0.8,
    music_type: 'ambient',
    voice_volume: 1.0,
    music_volume: 0.5,
  });
  const progress = ref<CourseProgress | null>(null);
  const isLoading = ref(false);

  // 計算屬性
  const isPlaying = computed(() => {
    return progress.value?.state === 'playing';
  });

  const isPaused = computed(() => {
    return progress.value?.state === 'paused';
  });

  const isCompleted = computed(() => {
    return progress.value?.state === 'completed';
  });

  // 方法
  async function startCourse(courseId: string) {
    isLoading.value = true;
    try {
      await invoke('start_course', {
        courseId,
        settings: settings.value,
      });
      currentCourseId.value = courseId;
      await fetchProgress();
    } finally {
      isLoading.value = false;
    }
  }

  async function pauseCourse() {
    await invoke('pause_course');
    await fetchProgress();
  }

  async function resumeCourse() {
    await invoke('resume_course');
    await fetchProgress();
  }

  async function stopCourse() {
    await invoke('stop_course');
    currentCourseId.value = null;
    progress.value = null;
  }

  async function fetchProgress() {
    progress.value = await invoke<CourseProgress | null>('get_course_progress');
  }

  function updateSettings(newSettings: Partial<CourseSettings>) {
    settings.value = { ...settings.value, ...newSettings };
  }

  async function setVoiceVolume(volume: number) {
    settings.value.voice_volume = volume;
    await invoke('set_voice_volume', { volume });
  }

  async function setMusicVolume(volume: number) {
    settings.value.music_volume = volume;
    await invoke('set_music_volume', { volume });
  }

  return {
    // 狀態
    currentCourseId,
    settings,
    progress,
    isLoading,
    // 計算屬性
    isPlaying,
    isPaused,
    isCompleted,
    // 方法
    startCourse,
    pauseCourse,
    resumeCourse,
    stopCourse,
    fetchProgress,
    updateSettings,
    setVoiceVolume,
    setMusicVolume,
  };
});
