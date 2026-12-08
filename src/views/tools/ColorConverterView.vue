<script setup lang="ts">
import type { Tool } from '../../models/Tool'
import { computed, ref } from 'vue'
import BaseView from '../../components/BaseView.vue'
import ColorCodeList from '../../components/color/ColorCodeList.vue'
import ColorSwatch from '../../components/color/ColorSwatch.vue'
import {
  formatHsl,
  formatRgb,
  parseColor,
} from '../../utils/color'

defineProps<{ tool: Tool }>()

const PRESETS = ['#1E90FF', 'rgb(255, 99, 71)', 'hsl(210, 100%, 56%)']

const inputText = ref('#1E90FF')
const color = computed(() => parseColor(inputText.value))
const pickerValue = computed(() => color.value?.hex.slice(0, 7) ?? '#000000')
const showError = computed(() => inputText.value.trim().length > 0 && !color.value)

const summary = computed(() => {
  if (!color.value) {
    return ''
  }

  return [
    `HEX: ${color.value.hex}`,
    `RGB: ${formatRgb(color.value.rgb, color.value.alpha)}`,
    `HSL: ${formatHsl(color.value.hsl, color.value.alpha)}`,
  ].join('\n')
})

function onPickerInput(event: Event) {
  inputText.value = (event.target as HTMLInputElement).value
}

function reset() {
  inputText.value = ''
}
</script>

<template>
  <BaseView
    :input-text="inputText"
    :output-text="summary"
    :tool="tool"
    @clear="reset"
  >
    <div class="card p-default">
      <div class="flex flex-col gap-default sm:flex-row sm:items-center">
        <ColorSwatch :color="color" class="h-20 w-full sm:w-28" />

        <div class="min-w-0 flex-1">
          <label for="color-input" class="mb-small block body2 text-text-color">
            Color
          </label>

          <div class="flex items-center gap-small">
            <input
              id="color-input"
              v-model="inputText"
              class="field min-w-0 flex-1 font-mono"
              placeholder="#1E90FF · rgb(30, 144, 255) · hsl(210, 100%, 56%)"
              spellcheck="false"
              autocomplete="off"
            >

            <input
              type="color"
              :value="pickerValue"
              class="h-10 w-12 shrink-0 cursor-pointer rounded-md border border-hairline bg-dark-deep p-1"
              aria-label="Pick a color"
              @input="onPickerInput"
            >
          </div>

          <p class="caption mt-1 text-medium-grey">
            HEX, RGB and HSL are supported. Alpha works with 4/8-digit HEX, rgba() and hsla().
          </p>
        </div>
      </div>
    </div>

    <div
      v-if="showError"
      class="alert-danger mt-default"
      role="alert"
    >
      <svg xmlns="http://www.w3.org/2000/svg" class="mt-0.5 h-4 w-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z" />
        <path d="M12 9v4" />
        <path d="M12 17h.01" />
      </svg>
      <span>Use a HEX, rgb() or hsl() value, for example #1E90FF or rgb(30, 144, 255).</span>
    </div>

    <ColorCodeList v-if="color" :color="color" class="mt-default" />

    <div
      v-else-if="!inputText.trim()"
      class="mt-default rounded-md border border-dashed border-medium-grey/30 bg-dark-background/50 p-large text-center body2 text-medium-grey"
    >
      Enter a color above or use the picker to see every format.
    </div>

    <div class="mt-default flex flex-wrap items-center gap-small">
      <span class="caption text-medium-grey">Try</span>
      <button
        v-for="preset in PRESETS"
        :key="preset"
        type="button"
        class="chip font-mono transition-colors hover:border-telegram-blue/40 hover:bg-telegram-blue/10 hover:text-telegram-blue"
        @click="inputText = preset"
      >
        {{ preset }}
      </button>
    </div>
  </BaseView>
</template>
