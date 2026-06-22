<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'

const videoRef = ref<HTMLVideoElement | null>(null)
let stream: MediaStream | null = null

async function startCamera() {
  try {
    stream = await navigator.mediaDevices.getUserMedia({ video: true, audio: false })
    if (videoRef.value) {
      videoRef.value.srcObject = stream
    }
  } catch (err) {
    console.error('Camera access denied:', err)
  }
}

onMounted(() => startCamera())
onUnmounted(() => stream?.getTracks().forEach(t => t.stop()))
</script>

<template>
  <div class="app">
    <nav class="bottom-bar">
      <button class="nav-btn active">
        <span class="btn-icon">&#9654;</span>
        <span class="btn-label">Camera</span>
      </button>
      <button class="nav-btn">
        <span class="btn-icon">&#128337;</span>
        <span class="btn-label">History</span>
      </button>
      <button class="nav-btn">
        <span class="btn-icon">&#9862;</span>
        <span class="btn-label">Gallery</span>
      </button>
    </nav>

    <div class="camera-section">
      <video ref="videoRef" autoplay playsinline muted class="feed" />
      <div class="hud-overlay">
        <div class="hud-bar">
          <span class="hud-label">LIVE</span>
          <span class="hud-ai">AI VALUES SHOWN HERE</span>
          <span class="hud-label">CAM</span>
        </div>
      </div>
    </div>
  </div>
</template>

<style>
html, body {
  margin: 0;
  padding: 0;
  width: 100%;
  height: 100%;
  overflow: hidden;
  background: #0a0a0a;
}
</style>

<style scoped>
.app {
  display: flex;
  flex-direction: column;
  width: 100vw;
  height: 100vh;
  background: #0a0a0a;
  font-family: system-ui, sans-serif;
  overflow: hidden;
}

/* ── Camera ── */
.camera-section {
  flex: 1;
  min-height: 0;
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  background: #000;
}

.feed {
  /* Pi Camera 3 native sensor: 4608×2592 = 16:9 */
  aspect-ratio: 16 / 9;
  height: 100%;
  max-width: 100%;
  object-fit: cover;
  display: block;
}

/* ── HUD overlay ── */
.hud-overlay {
  position: absolute;
  bottom: 0;
  left: 0;
  right: 0;
  pointer-events: none;
}

.hud-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.6vh 2vw;
}

.hud-label {
  font-size: clamp(0.6rem, 1.2vw, 0.85rem);
  color: #00e5ff;
  font-weight: 700;
  letter-spacing: 0.15em;
  opacity: 0.75;
}

.hud-ai {
  color: red;
  font-size: clamp(0.9rem, 2vw, 1.3rem);
  font-weight: 800;
  letter-spacing: 0.06em;
  text-shadow: 0 0 10px rgba(255, 0, 0, 0.6);
}

/* ── Bottom nav ── */
.bottom-bar {
  display: flex;
  flex-direction: row;
  flex-shrink: 0;
  height: 18vh;
  min-height: 64px;
  background: #111;
  border-bottom: 2px solid #00e5ff22;
}

.nav-btn {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 0.4vh;
  background: transparent;
  border: none;
  border-right: 1px solid #1e1e1e;
  color: #666;
  cursor: pointer;
  transition: background 0.15s, color 0.15s;
  -webkit-tap-highlight-color: transparent;
}

.nav-btn:last-child {
  border-right: none;
}

.nav-btn.active {
  background: #001a1f;
  color: #00e5ff;
  border-top: 3px solid #00e5ff;
}

.nav-btn:active {
  background: #001a1f;
}

.btn-icon {
  font-size: clamp(1.2rem, 3.5vw, 2rem);
  line-height: 1;
}

.btn-label {
  font-size: clamp(0.75rem, 2vw, 1rem);
  font-weight: 600;
  letter-spacing: 0.05em;
  text-transform: uppercase;
}
</style>
