<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch } from 'vue'

interface ImpairmentResult {
  state: string
  fatigue_label: string
  fatigue_conf: number
  drunk_label: string
  drunk_conf: number
}

const props = defineProps<{
  result: ImpairmentResult | null
  loading?: boolean
}>()

const emit = defineEmits<{
  capture: [base64Image: string]
}>()

const videoRef = ref<HTMLVideoElement | null>(null)
const canvasRef = ref<HTMLCanvasElement | null>(null)
let stream: MediaStream | null = null
let captureInterval: ReturnType<typeof setInterval> | null = null

onMounted(async () => {
  try {
    stream = await navigator.mediaDevices.getUserMedia({
      video: { width: 640, height: 640, frameRate: { ideal: 30 } },
    })
    if (videoRef.value) {
      videoRef.value.srcObject = stream
    }
    syncCanvasSize()
    captureInterval = setInterval(captureAndEmit, 1000)
  } catch (e) {
    console.error('Camera access error:', e)
  }
})

onUnmounted(() => {
  if (captureInterval) clearInterval(captureInterval)
  if (stream) {
    stream.getTracks().forEach((track) => track.stop())
  }
})

function syncCanvasSize() {
  if (videoRef.value && canvasRef.value) {
    const rect = videoRef.value.getBoundingClientRect()
    canvasRef.value.width = rect.width
    canvasRef.value.height = rect.height
  }
}

function captureAndEmit() {
  if (!videoRef.value) return
  const canvas = document.createElement('canvas')
  canvas.width = 640
  canvas.height = 640
  const ctx = canvas.getContext('2d')
  if (!ctx) return

  ctx.drawImage(videoRef.value, 0, 0, 640, 640)
  const dataUrl = canvas.toDataURL('image/jpeg', 0.9)
  const base64 = dataUrl.split(',')[1] ?? ''
  emit('capture', base64)
}

watch(
  () => props.result,
  () => {
    syncCanvasSize()
    drawOverlay()
  },
  { deep: true }
)

watch(
  () => videoRef.value?.readyState,
  () => syncCanvasSize()
)

function drawOverlay() {
  const canvas = canvasRef.value
  if (!canvas || !props.result) {
    canvas?.getContext('2d')?.clearRect(0, 0, canvas?.width ?? 0, canvas?.height ?? 0)
    return
  }
  const ctx = canvas.getContext('2d')
  if (!ctx) return

  ctx.clearRect(0, 0, canvas.width, canvas.height)

  const padding = 8
  const lineHeight = 16
  let y = padding + 14

  ctx.font = '600 14px "Inter", system-ui'
  ctx.textBaseline = 'middle'

  const stateText = props.result.state
  const stateMetrics = ctx.measureText(stateText)
  ctx.fillStyle = 'rgba(0,0,0,0.4)'
  ctx.fillRect(padding, y - 12, stateMetrics.width + 12, 22)
  ctx.fillStyle = '#fff'
  ctx.fillText(stateText, padding + 6, y)

  y += lineHeight + 6
  ctx.font = '500 12px "Inter", system-ui'

  const fatText = `Fatigue: ${props.result.fatigue_label} (${(props.result.fatigue_conf * 100).toFixed(1)}%)`
  const fatMetrics = ctx.measureText(fatText)
  ctx.fillStyle = 'rgba(0,0,0,0.4)'
  ctx.fillRect(padding, y - 10, fatMetrics.width + 10, 20)
  ctx.fillStyle = '#fff'
  ctx.fillText(fatText, padding + 5, y)

  y += lineHeight + 2
  const drunkText = `Drunk: ${props.result.drunk_label} (${(props.result.drunk_conf * 100).toFixed(1)}%)`
  const drunkMetrics = ctx.measureText(drunkText)
  ctx.fillStyle = 'rgba(0,0,0,0.4)'
  ctx.fillRect(padding, y - 10, drunkMetrics.width + 10, 20)
  ctx.fillStyle = '#fff'
  ctx.fillText(drunkText, padding + 5, y)
}
</script>

<template>
  <div class="camera-container">
    <video ref="videoRef" autoplay playsinline muted class="video-feed" />
    <canvas ref="canvasRef" class="overlay" />
  </div>
</template>

<style scoped>
.camera-container {
  flex: 1;
  min-height: 0;
  position: relative;
  display: flex;
  justify-content: center;
  align-items: center;
  background: #000;
  overflow: hidden;
}

.video-feed {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  object-fit: contain;
  background: #000;
}

.overlay {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
  z-index: 2;
}
</style>