<script setup lang="ts">
defineProps<{
  result: {
    state: string
    fatigue_label: string
    fatigue_conf: number
    drunk_label: string
    drunk_conf: number
  } | null
  loading?: boolean
  error?: string | null
}>()

const emit = defineEmits<{
  clear: []
}>()
</script>

<template>
  <div class="result-panel">
    <div v-if="loading" class="loading-indicator">Running impairment analysis…</div>

    <div v-else-if="error" class="error-message">
      <p>{{ error }}</p>
      <button class="dismiss-btn" @click="emit('clear')">Dismiss</button>
    </div>

    <div v-else-if="result" class="impairment-info">
      <h3 class="state-title">{{ result.state }}</h3>
      <div class="metrics">
        <div class="metric">
          <span class="label">Fatigue</span>
          <span class="value">{{ result.fatigue_label }} ({{ (result.fatigue_conf * 100).toFixed(1) }}%)</span>
        </div>
        <div class="metric">
          <span class="label">Drunk</span>
          <span class="value">{{ result.drunk_label }} ({{ (result.drunk_conf * 100).toFixed(1) }}%)</span>
        </div>
      </div>
      <button class="dismiss-btn" @click="emit('clear')">Clear</button>
    </div>

    <div v-else class="placeholder">No analysis yet. Capture a frame to begin.</div>
  </div>
</template>

<style scoped>
.result-panel {
  background: rgba(255, 255, 255, 0.7);
  border-radius: 20px;
  padding: 1.5rem;
  text-align: center;
  box-shadow: inset 0 1px 4px rgba(0, 0, 0, 0.06);
}

.state-title {
  font-size: 1.8rem;
  font-weight: 700;
  margin: 0 0 1rem;
  color: #2c2c2c;
}

.metrics {
  display: flex;
  flex-direction: column;
  gap: 0.6rem;
  margin-bottom: 1.2rem;
}

.metric {
  display: flex;
  justify-content: space-between;
  font-size: 1rem;
}

.label {
  font-weight: 600;
  color: #555;
}

.value {
  font-weight: 500;
  color: #1e1e1e;
}

.dismiss-btn {
  background: transparent;
  border: 1px solid #bbb;
  color: #333;
  font-size: 0.9rem;
  padding: 0.4rem 1.2rem;
  border-radius: 50px;
  cursor: pointer;
  transition: background 0.2s;
}

.dismiss-btn:hover {
  background: #eee;
}

.loading-indicator {
  color: #666;
  font-size: 1.1rem;
  font-style: italic;
}

.error-message {
  color: #c0392b;
}

.placeholder {
  color: #888;
  font-size: 0.95rem;
}
</style>