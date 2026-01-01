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
let musicUrl: string | null = null;

// 音訊解鎖狀態（Android WebView 需要）
let audioUnlocked = false;

// 課程資訊
const courseId = computed(() => {
  const topic = route.query.topic as string || 'self_awareness';
  const duration = parseInt(route.query.duration as string) || 10;
  return `${topic}_${duration}min`;
});

// 格式化時間
function formatTime(seconds: number): string {
  const mins = Math.floor(seconds / 60);
  const secs = Math.floor(seconds % 60);
  return `${mins}:${secs.toString().padStart(2, '0')}`;
}

// base64 轉 Uint8Array（清理空白字元，避免雜訊）
function base64ToUint8Array(b64: string): Uint8Array {
  const cleaned = b64.replace(/\s/g, '');
  const bin = atob(cleaned);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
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
  }
}

// 確保音訊已解鎖（Android WebView 需要手勢觸發）
async function ensureAudioUnlocked() {
  initAudioContext();
  if (!audioContext || !gainNode) return;

  // Android WebView 常見：context 被政策暫停
  if (audioContext.state !== 'running') {
    await audioContext.resume();
  }

  // 播一個極短靜音 buffer，避免某些 WebView 仍鎖住
  if (!audioUnlocked) {
    const buf = audioContext.createBuffer(1, 1, audioContext.sampleRate);
    const src = audioContext.createBufferSource();
    src.buffer = buf;
    src.connect(gainNode);
    src.start(0);
    audioUnlocked = true;
  }

  console.log('[audio] unlocked, state=', audioContext.state);
}

// 播放 base64 音訊
async function playBase64Audio(base64Audio: string): Promise<void> {
  await ensureAudioUnlocked();
  if (!audioContext || !gainNode) throw new Error('audioContext not ready');

  try {
    // 停掉前一段
    if (currentSource) {
      try { currentSource.stop(); } catch { /* ignore */ }
      currentSource.disconnect();
      currentSource = null;
    }

    const bytes = base64ToUint8Array(base64Audio);

    // decodeAudioData 有些環境對同一個 ArrayBuffer 會出問題，slice 一份較穩
    const audioBuffer = await audioContext.decodeAudioData(bytes.buffer.slice(0));

    currentSource = audioContext.createBufferSource();
    currentSource.buffer = audioBuffer;
    currentSource.connect(gainNode);

    // 設定音量
    gainNode.gain.value = voiceVolume.value;

    return new Promise((resolve) => {
      if (currentSource) {
        currentSource.onended = () => {
          currentSource = null;
          resolve();
        };
        currentSource.start(0);
      } else {
        resolve();
      }
    });

  } catch (e) {
    console.error('[TTS] playBase64Audio failed', e, 'state=', audioContext.state);
    throw e;
  }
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

  // 確保音訊解鎖
  await ensureAudioUnlocked();

  // 確保索引在範圍內（循環）
  const trackIndex = index % musicFiles.value.length;
  currentMusicIndex.value = trackIndex;
  const filename = musicFiles.value[trackIndex];

  try {
    console.log(`Loading music track: ${filename}`);
    const base64Data = await invoke<string>('get_music_file_data', { filename });

    // 清理上一首
    if (musicAudio) {
      musicAudio.onended = null;
      musicAudio.onerror = null;
      musicAudio.pause();
      musicAudio.src = '';
      musicAudio.load();
      musicAudio = null;
    }
    if (musicUrl) {
      URL.revokeObjectURL(musicUrl);
      musicUrl = null;
    }

    // 使用 Blob URL + audio/mpeg（Android WebView 不吃 data:audio/mp3）
    const bytes = base64ToUint8Array(base64Data);
    const blob = new Blob([bytes], { type: 'audio/mpeg' });
    musicUrl = URL.createObjectURL(blob);

    musicAudio = new Audio(musicUrl);
    musicAudio.preload = 'auto';
    // @ts-ignore（某些 TS 設定會抱怨）
    musicAudio.playsInline = true;
    musicAudio.volume = musicVolume.value;

    // 當音樂結束時播放下一首
    musicAudio.onended = () => {
      if (isPlaying.value && !isPaused.value) {
        playMusicTrack(currentMusicIndex.value + 1);
      }
    };

    musicAudio.onerror = (e) => {
      console.error('[BGM] playback error:', e);
      // 嘗試播放下一首
      if (isPlaying.value && !isPaused.value) {
        setTimeout(() => playMusicTrack(currentMusicIndex.value + 1), 1000);
      }
    };

    const p = musicAudio.play();
    if (p) await p;
    console.log(`Playing music: ${filename}`);
  } catch (e) {
    console.error('[BGM] play failed:', e);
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
    // 先移除事件監聽器，避免 src = '' 觸發 onerror
    musicAudio.onended = null;
    musicAudio.onerror = null;
    musicAudio.pause();
    musicAudio.src = '';
    musicAudio.load();
    musicAudio = null;
  }
  // 清理 Blob URL 避免記憶體洩漏
  if (musicUrl) {
    URL.revokeObjectURL(musicUrl);
    musicUrl = null;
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
    // 暫停 - 先更新本地狀態，確保計時器立即停止
    isPaused.value = true;

    // 再調用後端
    await invoke('pause_course');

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
  // 綁定手勢解鎖（Android WebView 需要）
  const unlock = () =>
    ensureAudioUnlocked().catch((e) => console.error('[audio] unlock failed', e));

  window.addEventListener('pointerdown', unlock, { once: true });
  window.addEventListener('touchend', unlock, { once: true });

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
