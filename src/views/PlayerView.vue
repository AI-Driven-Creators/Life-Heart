<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue';
import { useRouter, useRoute } from 'vue-router';
import { invoke } from '@tauri-apps/api/core';
import BreathingCircle from '../components/BreathingCircle.vue';

const router = useRouter();
const route = useRoute();

// 播放狀態
const isPlaying = ref(false);
const isPaused = ref(false);
const currentTime = ref(0);
const totalTime = ref(0);
const voiceVolume = ref(1.0);
const musicVolume = ref(0.5);

// 場景資訊
const currentSceneIndex = ref(0);
const totalScenes = ref(0);
const currentSceneText = ref('');
const isLoadingAudio = ref(false);

// 音訊上下文 (TTS)
let audioContext: AudioContext | null = null;
let currentSource: AudioBufferSourceNode | null = null;
let gainNode: GainNode | null = null;

// 背景音樂
const musicFiles = ref<string[]>([]);
const currentMusicIndex = ref(0);
let musicAudio: HTMLAudioElement | null = null;

// 課程資訊
const courseId = computed(() => {
  const duration = parseInt(route.query.duration as string) || 10;
  return duration === 30 ? 'self_awareness_30min' : 'self_awareness_10min';
});

// 格式化時間
function formatTime(seconds: number): string {
  const mins = Math.floor(seconds / 60);
  const secs = Math.floor(seconds % 60);
  return `${mins}:${secs.toString().padStart(2, '0')}`;
}

// 剩餘時間
const remainingTime = computed(() => {
  return formatTime(Math.max(0, totalTime.value - currentTime.value));
});

// 初始化音訊上下文
function initAudioContext() {
  if (!audioContext) {
    audioContext = new AudioContext();
    gainNode = audioContext.createGain();
    gainNode.connect(audioContext.destination);
    gainNode.gain.value = voiceVolume.value;
  }
}

// 播放 base64 音訊
async function playBase64Audio(base64Audio: string): Promise<void> {
  return new Promise(async (resolve, reject) => {
    try {
      initAudioContext();
      if (!audioContext || !gainNode) {
        reject(new Error('AudioContext not initialized'));
        return;
      }

      // 停止當前播放
      stopCurrentAudio();

      // 解碼 base64 到 ArrayBuffer
      const binaryString = atob(base64Audio);
      const bytes = new Uint8Array(binaryString.length);
      for (let i = 0; i < binaryString.length; i++) {
        bytes[i] = binaryString.charCodeAt(i);
      }

      // 解碼音訊數據
      const audioBuffer = await audioContext.decodeAudioData(bytes.buffer);

      // 建立音源
      currentSource = audioContext.createBufferSource();
      currentSource.buffer = audioBuffer;
      currentSource.connect(gainNode);

      // 播放結束時 resolve
      currentSource.onended = () => {
        currentSource = null;
        resolve();
      };

      // 開始播放
      currentSource.start(0);
    } catch (error) {
      console.error('Audio playback error:', error);
      reject(error);
    }
  });
}

// 停止當前音訊
function stopCurrentAudio() {
  if (currentSource) {
    try {
      currentSource.stop();
    } catch (e) {
      // 忽略已停止的錯誤
    }
    currentSource = null;
  }
}

// ===== 背景音樂功能 =====

// 載入音樂檔案列表
async function loadMusicFiles() {
  try {
    const files = await invoke<string[]>('get_music_files');
    musicFiles.value = files;
    console.log('Music files loaded:', files);
  } catch (e) {
    console.error('Failed to load music files:', e);
  }
}

// 播放指定索引的音樂
async function playMusicTrack(index: number) {
  if (musicFiles.value.length === 0) return;

  // 確保索引在範圍內（循環）
  const trackIndex = index % musicFiles.value.length;
  currentMusicIndex.value = trackIndex;
  const filename = musicFiles.value[trackIndex];

  try {
    console.log(`Loading music track: ${filename}`);
    const base64Data = await invoke<string>('get_music_file_data', { filename });

    // 停止當前音樂
    stopMusic();

    // 建立新的 Audio 元素
    musicAudio = new Audio(`data:audio/mp3;base64,${base64Data}`);
    musicAudio.volume = musicVolume.value;

    // 當音樂結束時播放下一首
    musicAudio.onended = () => {
      if (isPlaying.value && !isPaused.value) {
        playMusicTrack(currentMusicIndex.value + 1);
      }
    };

    musicAudio.onerror = (e) => {
      console.error('Music playback error:', e);
      // 嘗試播放下一首
      if (isPlaying.value && !isPaused.value) {
        setTimeout(() => playMusicTrack(currentMusicIndex.value + 1), 1000);
      }
    };

    await musicAudio.play();
    console.log(`Playing music: ${filename}`);
  } catch (e) {
    console.error('Failed to play music:', e);
  }
}

// 開始播放背景音樂
async function startMusic() {
  await loadMusicFiles();
  if (musicFiles.value.length > 0) {
    await playMusicTrack(0);
  }
}

// 停止背景音樂
function stopMusic() {
  if (musicAudio) {
    musicAudio.pause();
    musicAudio.src = '';
    musicAudio = null;
  }
}

// 暫停背景音樂
function pauseMusic() {
  if (musicAudio) {
    musicAudio.pause();
  }
}

// 繼續背景音樂
function resumeMusic() {
  if (musicAudio) {
    musicAudio.play().catch(e => console.error('Failed to resume music:', e));
  }
}

// 更新音樂音量
function setMusicVolume(volume: number) {
  if (musicAudio) {
    musicAudio.volume = volume;
  }
}

// ===== 背景音樂功能結束 =====

// 等待指定時間
function wait(ms: number): Promise<void> {
  return new Promise(resolve => setTimeout(resolve, ms));
}

// 播放當前場景
async function playCurrentScene(): Promise<boolean> {
  if (!isPlaying.value || isPaused.value) {
    return false;
  }

  isLoadingAudio.value = true;

  try {
    // 獲取當前場景和音訊
    const sceneData = await invoke<{
      scene: {
        id: string;
        scene_type: string;
        content: string | null;
        duration_seconds: number;
      };
      scene_index: number;
      total_scenes: number;
      audio_base64: string | null;
    } | null>('get_current_scene_with_audio');

    isLoadingAudio.value = false;

    if (!sceneData) {
      // 課程結束
      return false;
    }

    currentSceneIndex.value = sceneData.scene_index;
    totalScenes.value = sceneData.total_scenes;
    currentSceneText.value = sceneData.scene.content || '';

    console.log(`Playing scene ${sceneData.scene_index + 1}/${sceneData.total_scenes}: ${sceneData.scene.scene_type}`);

    // 根據場景類型處理
    if (sceneData.audio_base64) {
      // 有音訊，播放它
      await playBase64Audio(sceneData.audio_base64);
      // 播完後等待指定秒數再進入下一場景
      const intervalSeconds = parseInt(route.query.interval as string) || 20;
      await wait(intervalSeconds * 1000);
    } else {
      // 沒有音訊（靜默場景），等待場景時長
      await wait(sceneData.scene.duration_seconds * 1000);
    }

    // 檢查是否仍在播放
    if (!isPlaying.value || isPaused.value) {
      return false;
    }

    // 前進到下一場景
    const hasMore = await invoke<boolean>('next_scene');
    return hasMore;

  } catch (error) {
    console.error('Scene playback error:', error);
    isLoadingAudio.value = false;
    return false;
  }
}

// 課程播放循環
async function coursePlaybackLoop() {
  while (isPlaying.value) {
    // 等待暫停解除
    while (isPaused.value && isPlaying.value) {
      await wait(100);
    }

    if (!isPlaying.value) break;

    const hasMoreScenes = await playCurrentScene();

    if (!hasMoreScenes) {
      // 課程結束
      await endCourse();
      break;
    }
  }
}

// 切換播放/暫停
async function togglePlayPause() {
  if (isPaused.value) {
    // 繼續播放
    await invoke('resume_course');
    isPaused.value = false;

    // 恢復音訊上下文
    if (audioContext?.state === 'suspended') {
      await audioContext.resume();
    }

    // 繼續背景音樂
    resumeMusic();
  } else if (isPlaying.value) {
    // 暫停
    await invoke('pause_course');
    isPaused.value = true;

    // 暫停音訊
    stopCurrentAudio();

    // 暫停背景音樂
    pauseMusic();
  } else {
    // 開始課程
    await startCourse();
  }
}

// 開始課程
async function startCourse() {
  try {
    const settings = {
      voice_type: route.query.voice || 'onyx',
      speed: parseFloat(route.query.speed as string) || 0.8,
      music_type: route.query.music || 'ambient',
      voice_volume: voiceVolume.value,
      music_volume: musicVolume.value,
    };

    await invoke('start_course', {
      courseId: courseId.value,
      settings,
    });

    isPlaying.value = true;
    isPaused.value = false;
    totalTime.value = parseInt(route.query.duration as string) * 60 || 600;

    // 開始計時
    startTimer();

    // 開始背景音樂
    startMusic();

    // 開始播放循環
    coursePlaybackLoop();

  } catch (e) {
    console.error('Failed to start course:', e);
  }
}

// 計時器
let timerInterval: number | null = null;

function startTimer() {
  timerInterval = window.setInterval(() => {
    if (isPlaying.value && !isPaused.value) {
      currentTime.value += 1;

      // 檢查是否結束（以時間為準）
      if (currentTime.value >= totalTime.value) {
        endCourse();
      }
    }
  }, 1000);
}

function stopTimer() {
  if (timerInterval) {
    clearInterval(timerInterval);
    timerInterval = null;
  }
}

// 結束課程
async function endCourse() {
  stopTimer();
  stopCurrentAudio();
  stopMusic();
  isPlaying.value = false;
  isPaused.value = false;
  await invoke('stop_course');

  // 導航到課後卡片頁面
  router.push({
    name: 'card',
    query: { courseId: courseId.value }
  });
}

// 設置音量
async function updateVoiceVolume() {
  await invoke('set_voice_volume', { volume: voiceVolume.value });
  if (gainNode) {
    gainNode.gain.value = voiceVolume.value;
  }
}

async function updateMusicVolume() {
  await invoke('set_music_volume', { volume: musicVolume.value });
  setMusicVolume(musicVolume.value);
}

// 雙擊切換播放
function handleDoubleClick() {
  togglePlayPause();
}

// 長按重播
let longPressTimer: number | null = null;

async function handleTouchStart() {
  longPressTimer = window.setTimeout(async () => {
    stopCurrentAudio();
    await invoke('replay_previous_scene');
    // 重新播放當前場景
    if (isPlaying.value && !isPaused.value) {
      playCurrentScene();
    }
  }, 500);
}

function handleTouchEnd() {
  if (longPressTimer) {
    clearTimeout(longPressTimer);
    longPressTimer = null;
  }
}

// 退出課程
async function exitCourse() {
  stopTimer();
  stopCurrentAudio();
  stopMusic();
  isPlaying.value = false;
  await invoke('stop_course');
  router.push({ name: 'home' });
}

onMounted(() => {
  // 自動開始課程
  startCourse();
});

onUnmounted(() => {
  stopTimer();
  stopCurrentAudio();
  stopMusic();
  if (audioContext) {
    audioContext.close();
    audioContext = null;
  }
});
</script>

<template>
  <div
    class="immersive-mode min-h-screen flex flex-col items-center justify-center p-6 select-none"
    @dblclick="handleDoubleClick"
    @touchstart="handleTouchStart"
    @touchend="handleTouchEnd"
  >
    <!-- 退出按鈕 -->
    <button
      @click="exitCourse"
      class="absolute top-6 left-6 text-white/30 hover:text-white/60 text-sm"
    >
      退出
    </button>

    <!-- 場景進度 -->
    <div class="absolute top-6 right-6 text-white/30 text-sm">
      {{ currentSceneIndex + 1 }} / {{ totalScenes || '...' }}
    </div>

    <!-- 載入指示器 -->
    <div v-if="isLoadingAudio" class="absolute top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2">
      <div class="text-white/50 text-sm">載入中...</div>
    </div>

    <!-- 呼吸圈 -->
    <div class="flex-1 flex items-center justify-center">
      <BreathingCircle :is-playing="isPlaying && !isPaused" />
    </div>

    <!-- 當前講述文字（可選顯示） -->
    <div v-if="currentSceneText" class="text-white/40 text-center text-sm max-w-md mb-4 px-4 line-clamp-2">
      {{ currentSceneText.substring(0, 50) }}{{ currentSceneText.length > 50 ? '...' : '' }}
    </div>

    <!-- 大播放按鈕 -->
    <div class="mb-12">
      <button
        @click="togglePlayPause"
        class="big-play-button"
      >
        <svg
          v-if="isPlaying && !isPaused"
          class="w-12 h-12 text-white/80"
          fill="currentColor"
          viewBox="0 0 24 24"
        >
          <rect x="6" y="4" width="4" height="16" />
          <rect x="14" y="4" width="4" height="16" />
        </svg>
        <svg
          v-else
          class="w-12 h-12 text-white/80 ml-1"
          fill="currentColor"
          viewBox="0 0 24 24"
        >
          <path d="M8 5v14l11-7z" />
        </svg>
      </button>
    </div>

    <!-- 時間顯示 -->
    <div class="text-white/60 text-lg mb-8">
      {{ remainingTime }}
    </div>

    <!-- 音量控制 -->
    <div class="w-full max-w-sm space-y-4 mb-8">
      <!-- 語音音量 -->
      <div class="flex items-center gap-4">
        <span class="text-white/50 text-xs w-16">語音</span>
        <input
          type="range"
          v-model.number="voiceVolume"
          @change="updateVoiceVolume"
          min="0"
          max="1"
          step="0.1"
          class="volume-slider flex-1"
        />
      </div>

      <!-- 音樂音量 -->
      <div class="flex items-center gap-4">
        <span class="text-white/50 text-xs w-16">音樂</span>
        <input
          type="range"
          v-model.number="musicVolume"
          @change="updateMusicVolume"
          min="0"
          max="1"
          step="0.1"
          class="volume-slider flex-1"
        />
      </div>
    </div>

    <!-- 提示 -->
    <div class="text-white/30 text-xs text-center">
      <p>雙擊暫停 · 長按重播</p>
    </div>
  </div>
</template>
