<script setup lang="ts">
import type { ParsedColor } from '../../utils/color'
import { computed, onBeforeUnmount, ref } from 'vue'
import { copyToClipboard } from '../../utils/clipboard'
import { formatHsl, formatRgb } from '../../utils/color'

const props = defineProps<{ color: ParsedColor }>()

const copiedKey = ref('')
let timer: ReturnType<typeof setTimeout> | undefined

const items = computed(() => [
  { key: 'hex', label: 'HEX', value: props.color.hex },
  {
    key: 'rgb',
    label: 'RGB',
    value: formatRgb(props.color.rgb, props.color.alpha),
  },
  {
    key: 'hsl',
    label: 'HSL',
    value: formatHsl(props.color.hsl, props.color.alpha),
  },
])

async function copy(key: string, value: string) {
  const copied = await copyToClipboard(value)

  if (!copied) {
    return
  }

  copiedKey.value = key

  if (timer) {
    clearTimeout(timer)
  }

  timer = setTimeout(() => {
    copiedKey.value = ''
  }, 1500)
}

onBeforeUnmount(() => {
  if (timer) {
    clearTimeout(timer)
  }
})
</script>

<template>
  <div class="grid gap-small sm:grid-cols-3">
    <div
      v-for="item in items"
      :key="item.key"
      class="rounded-lg border border-hairline bg-dark-background p-small"
    >
      <div class="flex items-center justify-between gap-small">
        <span class="caption text-medium-grey">{{ item.label }}</span>
        <button
          type="button"
          class="caption font-medium text-telegram-blue transition-colors hover:text-white"
          @click="copy(item.key, item.value)"
        >
          {{ copiedKey === item.key ? 'Copied' : 'Copy' }}
        </button>
      </div>

      <code class="mt-1 block break-all font-mono text-sm text-text-color">
        {{ item.value }}
      </code>
    </div>
  </div>
</template>
