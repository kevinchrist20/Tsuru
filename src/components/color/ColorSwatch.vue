<script setup lang="ts">
import type { ParsedColor } from '../../utils/color'
import { cssColorValue } from '../../utils/color'

defineProps<{ color: ParsedColor | null }>()
</script>

<template>
  <div class="color-swatch overflow-hidden rounded-lg border border-hairline">
    <div
      class="h-full w-full transition-colors duration-200"
      :style="{ backgroundColor: color ? cssColorValue(color) : 'transparent' }"
    />
  </div>
</template>

<style scoped>
.color-swatch {
  background-image:
    linear-gradient(45deg, #262b32 25%, transparent 25%),
    linear-gradient(-45deg, #262b32 25%, transparent 25%),
    linear-gradient(45deg, transparent 75%, #262b32 75%),
    linear-gradient(-45deg, transparent 75%, #262b32 75%);
  background-size: 16px 16px;
  background-position: 0 0, 0 8px, 8px -8px, -8px 0;
}
</style>
