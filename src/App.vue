<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import CameraPreview from './components/CameraPreview.vue'
// import ImpairmentDisplay from './components/ImpairmentDisplay.vue'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'

interface ImpairmentResult {
  state: string
  fatigue_label: string
  fatigue_conf: number
  drunk_label: string
  drunk_conf: number
}

const result = ref<ImpairmentResult | null>(null)
const analyzing = ref(false)
const error = ref<string | null>(null)

async function onCapture(base64Image: string) {
  if (analyzing.value) return
  analyzing.value = true
  error.value = null
  try {
    const res = await invoke<ImpairmentResult>('classify_impairment', {
      imageData: base64Image,
    })
    result.value = res
  } catch (e: any) {
    error.value = e?.toString?.() || 'Inference failed'
    result.value = null
  } finally {
    analyzing.value = false
  }
}

async function handleKeydown(event: KeyboardEvent) {
  const appWindow = getCurrentWindow()

  if (event.key === 'F11') {
    event.preventDefault()
    const isFullscreen = await appWindow.isFullscreen()
    await appWindow.setFullscreen(!isFullscreen)
    return
  }

  if (event.key === 'Escape') {
    if (await appWindow.isFullscreen()) {
      event.preventDefault()
      await appWindow.setFullscreen(false)
    }
  }

  if (event.altKey && event.key === 'Enter') {
    event.preventDefault()
    const isFullscreen = await appWindow.isFullscreen()
    await appWindow.setFullscreen(!isFullscreen)
  }
}

onMounted(() => window.addEventListener('keydown', handleKeydown))
onUnmounted(() => window.removeEventListener('keydown', handleKeydown))
</script>

<template>
  <div class="app-shell">
    <CameraPreview
      @capture="onCapture"
      :result="result"
      :loading="analyzing"
    />
    <!-- <ImpairmentDisplay
      :result="result"
      :error="error"
      @clear="result = null; error = null"
    /> -->
  </div>
</template>

<style>
html, body, #app {
  margin: 0;
  padding: 0;
  height: 100%;
  overflow: hidden;
  background: #f5f5f5;
}
</style>

<style scoped>
.app-shell {
  height: 100vh;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  background: rgba(255, 252, 250, 0.95);
}
</style>