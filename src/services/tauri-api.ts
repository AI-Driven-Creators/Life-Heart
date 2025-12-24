import { invoke } from '@tauri-apps/api/core';

// TTS 相關
export async function checkTtsService(): Promise<boolean> {
  return await invoke<boolean>('check_tts_service');
}

export async function synthesizeSpeech(text: string): Promise<string> {
  return await invoke<string>('synthesize_speech', { text });
}

export async function speak(text: string): Promise<void> {
  await invoke('speak', { text });
}

// 音訊相關
export async function setVoiceVolume(volume: number): Promise<void> {
  await invoke('set_voice_volume', { volume });
}

export async function setMusicVolume(volume: number): Promise<void> {
  await invoke('set_music_volume', { volume });
}

export async function getVolumes(): Promise<[number, number]> {
  return await invoke<[number, number]>('get_volumes');
}

export async function pauseAudio(): Promise<void> {
  await invoke('pause_audio');
}

export async function resumeAudio(): Promise<void> {
  await invoke('resume_audio');
}

export async function stopAudio(): Promise<void> {
  await invoke('stop_audio');
}

export async function playMusic(path: string, shouldLoop: boolean): Promise<void> {
  await invoke('play_music', { path, shouldLoop });
}

// 課程相關
export interface Course {
  id: string;
  title: string;
  description: string;
  duration_minutes: number;
}

export interface CourseSettings {
  voice_type: string;
  pace: string;
  music_type: string;
  voice_volume: number;
  music_volume: number;
}

export interface CourseProgress {
  course_id: string;
  current_scene_index: number;
  total_scenes: number;
  elapsed_seconds: number;
  total_seconds: number;
  state: string | { silence: { remaining_seconds: number } };
}

export async function getCourses(): Promise<Course[]> {
  return await invoke<Course[]>('get_courses');
}

export async function startCourse(courseId: string, settings: CourseSettings): Promise<void> {
  await invoke('start_course', { courseId, settings });
}

export async function pauseCourse(): Promise<void> {
  await invoke('pause_course');
}

export async function resumeCourse(): Promise<void> {
  await invoke('resume_course');
}

export async function stopCourse(): Promise<void> {
  await invoke('stop_course');
}

export async function getCourseProgress(): Promise<CourseProgress | null> {
  return await invoke<CourseProgress | null>('get_course_progress');
}

export async function nextScene(): Promise<boolean> {
  return await invoke<boolean>('next_scene');
}

export async function replayPreviousScene(): Promise<void> {
  await invoke('replay_previous_scene');
}

// 卡片相關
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

export async function saveCard(request: CreateCardRequest): Promise<number> {
  return await invoke<number>('save_card', { request });
}

export async function getCards(): Promise<Card[]> {
  return await invoke<Card[]>('get_cards');
}

export async function getCard(id: number): Promise<Card | null> {
  return await invoke<Card | null>('get_card', { id });
}

export async function toggleActionCompleted(id: number): Promise<boolean> {
  return await invoke<boolean>('toggle_action_completed', { id });
}

export async function updateCard(id: number, insight: string, action: string): Promise<void> {
  await invoke('update_card', { id, insight, action });
}

export async function deleteCard(id: number): Promise<void> {
  await invoke('delete_card', { id });
}

export async function getCardsByDateRange(start: string, end: string): Promise<Card[]> {
  return await invoke<Card[]>('get_cards_by_date_range', { start, end });
}
