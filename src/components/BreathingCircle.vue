<script setup lang="ts">
import { ref, watch, onUnmounted } from 'vue';

interface Props {
  isPlaying: boolean;
  breathInDuration?: number;  // 吸氣時長（秒）
  breathOutDuration?: number; // 吐氣時長（秒）
}

const props = withDefaults(defineProps<Props>(), {
  breathInDuration: 4,
  breathOutDuration: 6,
});

// 呼吸狀態
const isInhaling = ref(true);
const breathCycle = ref(0);

let breathInterval: number | null = null;

// 開始呼吸循環
function startBreathing() {
  if (breathInterval) return;

  const totalCycle = (props.breathInDuration + props.breathOutDuration) * 1000;

  // 切換吸氣/吐氣狀態
  const toggleBreath = () => {
    if (isInhaling.value) {
      // 吸氣結束，開始吐氣
      setTimeout(() => {
        isInhaling.value = false;
      }, props.breathInDuration * 1000);
    } else {
      // 吐氣結束，開始吸氣
      setTimeout(() => {
        isInhaling.value = true;
        breathCycle.value++;
      }, props.breathOutDuration * 1000);
    }
  };

  // 立即開始
  isInhaling.value = true;
  toggleBreath();

  breathInterval = window.setInterval(() => {
    isInhaling.value = true;
    toggleBreath();
  }, totalCycle);
}

// 停止呼吸循環
function stopBreathing() {
  if (breathInterval) {
    clearInterval(breathInterval);
    breathInterval = null;
  }
}

// 監聽播放狀態
watch(() => props.isPlaying, (playing) => {
  if (playing) {
    startBreathing();
  } else {
    stopBreathing();
  }
}, { immediate: true });

onUnmounted(() => {
  stopBreathing();
});
</script>

<template>
  <div class="breathing-container">
    <!-- 外圈光暈 -->
    <div
      :class="[
        'breathing-outer',
        isPlaying && isInhaling ? 'inhale' : '',
        isPlaying && !isInhaling ? 'exhale' : '',
        !isPlaying ? 'idle' : ''
      ]"
    />

    <!-- 內圈 -->
    <div
      :class="[
        'breathing-inner',
        isPlaying && isInhaling ? 'inhale' : '',
        isPlaying && !isInhaling ? 'exhale' : '',
        !isPlaying ? 'idle' : ''
      ]"
    />

    <!-- 中心點 -->
    <div class="breathing-center" />

    <!-- 呼吸提示文字 -->
    <div
      v-if="isPlaying"
      class="breathing-text"
    >
      {{ isInhaling ? '吸' : '吐' }}
    </div>
  </div>
</template>

<style scoped>
.breathing-container {
  position: relative;
  width: 280px;
  height: 280px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.breathing-outer {
  position: absolute;
  width: 100%;
  height: 100%;
  border-radius: 50%;
  background: radial-gradient(
    circle,
    rgba(74, 144, 164, 0.15) 0%,
    rgba(74, 144, 164, 0.05) 50%,
    transparent 70%
  );
  transition: transform 0.5s ease-out, opacity 0.5s ease-out;
}

.breathing-inner {
  position: absolute;
  width: 60%;
  height: 60%;
  border-radius: 50%;
  background: radial-gradient(
    circle,
    rgba(74, 144, 164, 0.3) 0%,
    rgba(74, 144, 164, 0.1) 70%,
    transparent 100%
  );
  transition: transform 0.5s ease-out, opacity 0.5s ease-out;
}

.breathing-center {
  position: absolute;
  width: 20px;
  height: 20px;
  border-radius: 50%;
  background: rgba(74, 144, 164, 0.6);
  box-shadow: 0 0 20px rgba(74, 144, 164, 0.4);
}

.breathing-text {
  position: absolute;
  bottom: -40px;
  font-size: 14px;
  color: rgba(255, 255, 255, 0.4);
  letter-spacing: 8px;
  text-transform: uppercase;
}

/* 吸氣動畫 */
.breathing-outer.inhale {
  animation: outerInhale 4s ease-in-out forwards;
}

.breathing-inner.inhale {
  animation: innerInhale 4s ease-in-out forwards;
}

/* 吐氣動畫 */
.breathing-outer.exhale {
  animation: outerExhale 6s ease-in-out forwards;
}

.breathing-inner.exhale {
  animation: innerExhale 6s ease-in-out forwards;
}

/* 空閒狀態 */
.breathing-outer.idle,
.breathing-inner.idle {
  animation: idlePulse 4s ease-in-out infinite;
}

@keyframes outerInhale {
  0% {
    transform: scale(0.8);
    opacity: 0.3;
  }
  100% {
    transform: scale(1.1);
    opacity: 0.6;
  }
}

@keyframes outerExhale {
  0% {
    transform: scale(1.1);
    opacity: 0.6;
  }
  100% {
    transform: scale(0.8);
    opacity: 0.3;
  }
}

@keyframes innerInhale {
  0% {
    transform: scale(0.85);
    opacity: 0.4;
  }
  100% {
    transform: scale(1.05);
    opacity: 0.7;
  }
}

@keyframes innerExhale {
  0% {
    transform: scale(1.05);
    opacity: 0.7;
  }
  100% {
    transform: scale(0.85);
    opacity: 0.4;
  }
}

@keyframes idlePulse {
  0%, 100% {
    transform: scale(0.9);
    opacity: 0.3;
  }
  50% {
    transform: scale(0.95);
    opacity: 0.5;
  }
}
</style>
