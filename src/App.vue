<script setup lang="ts">
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const response = ref('')
const loading = ref(false)
const previewUrl = ref<string | null>(null)
let fileBuffer: Uint8Array | null = null

function handleFileChange(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return

  const reader = new FileReader()
  reader.onload = () => {
    const arrayBuffer = reader.result as ArrayBuffer
    fileBuffer = new Uint8Array(arrayBuffer)

    const blob = new Blob([arrayBuffer], { type: file.type })
    previewUrl.value = URL.createObjectURL(blob)
  }
  reader.readAsArrayBuffer(file)
}

async function classifyImage() {
  if (!fileBuffer) return
  loading.value = true
  try {
    const result = await invoke<string>('run_inference', {
      imageData: Array.from(fileBuffer),
    })
    response.value = result
  } catch (error) {
    response.value = `Error: ${error}`
  } finally {
    loading.value = false
  }
}
</script>

<template>
  <div class="container">
    <div class="content">
      <h1>ONNX Image Classifier</h1>
      <p class="subtitle">Select an image and click “Classify” to run MobileNetV2.</p>
      <input
        id="file-upload"
        type="file"
        accept="image/*"
        @change="handleFileChange"
        hidden
      />
      <label for="file-upload" class="upload-label">
        <span>Choose an Image</span>
        <span class="file-hint">PNG, JPG, WEBP</span>
      </label>
      <div v-if="previewUrl" class="preview">
        <img :src="previewUrl" alt="Preview" />
      </div>
      <button
        class="classify-btn"
        @click="classifyImage"
        :disabled="loading || !fileBuffer"
      >
        <span v-if="loading" class="loading-spinner"></span>
        {{ loading ? 'Running...' : 'Classify' }}
      </button>
      <div v-if="response" class="response-box">
        <strong>Result:</strong>
        <p>{{ response }}</p>
      </div>
    </div>
  </div>
</template>

<style scoped>
.container {
  position: relative;
  max-width: 520px;
  margin: 2rem auto;
  background: rgba(255, 252, 250, 0.8);
  backdrop-filter: blur(12px);
  border-radius: 28px;
}

.blob:nth-child(1) {
  width: 220px; height: 220px;
  background: radial-gradient(circle, rgba(253, 176, 134, 0.5) 0%, transparent 70%);
  top: -60px; left: -40px;
  animation-delay: 0s;
}
.blob:nth-child(2) {
  width: 280px; height: 280px;
  background: radial-gradient(circle, rgba(255, 218, 185, 0.6) 0%, transparent 70%);
  bottom: -90px; right: -70px;
  animation-delay: -5s;
}
.blob:nth-child(3) {
  width: 160px; height: 160px;
  background: radial-gradient(circle, rgba(250, 128, 114, 0.45) 0%, transparent 70%);
  top: 60%; left: 70%;
  animation-delay: -12s;
}
.blob:nth-child(4) {
  width: 240px; height: 240px;
  background: radial-gradient(circle, rgba(255, 182, 155, 0.5) 0%, transparent 70%);
  bottom: 15%; left: 5%;
  animation-delay: -18s;
}

.content {
  position: relative;
  z-index: 1;
  padding: 2.2rem;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: 1.4rem;
}

h1 {
  margin: 0;
  font-size: 2rem;
  font-weight: 700;
  color: #4a3b32;
  letter-spacing: -0.02em;
}

.subtitle {
  margin: 0;
  color: #7a685d;
  font-size: 1rem;
  line-height: 1.5;
}

.upload-label {
  width: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.3rem;
  padding: 1.8rem 1rem;
  border: 2px dashed #d4bfae;
  border-radius: 16px;
  background: rgba(255, 255, 255, 0.6);
  cursor: pointer;
  transition: all 0.3s ease;
  color: #5e4b3c;
  font-weight: 500;
}

.file-hint {
  font-size: 0.8rem;
  color: #a28d7f;
  font-weight: 400;
}

.preview {
  width: 100%;
  margin-top: 0.3rem;
}

.preview img {
  display: block;
  max-width: 100%;
  max-height: 260px;
  margin: 0 auto;
  border-radius: 16px;
  box-shadow: 0 6px 20px rgba(0, 0, 0, 0.12);
  animation: fadeIn 0.5s ease-out;
}

.classify-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  width: 100%;
  padding: 0.9rem 2rem;
  font-size: 1.1rem;
  font-weight: 600;
  color: #fff;
  background: #e0644b;
  border: none;
  border-radius: 14px;
  cursor: pointer;
}

.classify-btn:disabled {
  opacity: 0.65;
  cursor: not-allowed;
  box-shadow: none;
  transform: none;
}

.loading-spinner {
  display: inline-block;
  width: 1rem;
  height: 1rem;
  border: 2px solid rgba(255, 255, 255, 0.4);
  border-top-color: #fff;
  border-radius: 50%;
  animation: spin 0.7s linear infinite;
}

@keyframes spin {
  to { transform: rotate(360deg); }
}

.response-box {
  width: 100%;
  text-align: left;
  margin-top: 0.5rem;
  padding: 1.2rem;
  background: rgba(255, 255, 255, 0.85);
  backdrop-filter: blur(8px);
  border-radius: 14px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.05);
  animation: fadeIn 0.4s ease-out;
  color: #3d322b;
}

.response-box strong {
  display: block;
  margin-bottom: 0.4rem;
  font-size: 0.95rem;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: #7a5d4f;
}

.response-box p {
  margin: 0;
  font-size: 1.05rem;
  line-height: 1.5;
  word-break: break-word;
}

@keyframes fadeIn {
  from {
    opacity: 0;
    transform: translateY(10px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}
</style>