<script setup lang="ts">
import type { Tool } from '../../models/Tool'
import type { ParsedColor } from '../../utils/color'
import type { PaletteSwatch } from '../../utils/colorPalette'
import { computed, ref } from 'vue'
import BaseView from '../../components/BaseView.vue'
import ColorCodeList from '../../components/color/ColorCodeList.vue'
import ColorSwatch from '../../components/color/ColorSwatch.vue'
import {
  formatBytes,
  MAX_IMAGE_BYTES,
  readImageAsDataUrl,
} from '../../services/encoders/base64-image.service'
import {
  createParsedColor,
  formatHsl,
  formatRgb,
  parseColor,
} from '../../utils/color'
import { extractPalette, sampleImagePixels } from '../../utils/colorPalette'
import { extractErrorMessage } from '../../utils/error'

// TODO: Add picker to select colors from outside the palette and image(e.g. eyedropper tool from the users screen/desktop)

defineProps<{ tool: Tool }>()

const IMAGE_ACCEPT = 'image/png,image/jpeg,image/webp,image/gif'
const ACCEPTED_TYPES = new Set([
  'image/png',
  'image/jpeg',
  'image/webp',
  'image/gif',
])
const MAX_CANVAS_DIMENSION = 1600
const PALETTE_SIZE = 8
const DEFAULT_COLOR = createParsedColor({ r: 30, g: 144, b: 255 })

const fileInput = ref<HTMLInputElement | null>(null)
const canvasEl = ref<HTMLCanvasElement | null>(null)
const dragActive = ref(false)
const fileName = ref('')
const fileSize = ref(0)
const loading = ref(false)
const error = ref('')
const hasImage = ref(false)
const palette = ref<PaletteSwatch[]>([])
const selected = ref<ParsedColor | null>(DEFAULT_COLOR)
const selectedPoint = ref<{ x: number, y: number } | null>(null)
const canvasWidth = ref(0)
const canvasHeight = ref(0)

let requestId = 0

const fileSizeLabel = computed(() => fileSize.value > 0
  ? formatBytes(fileSize.value)
  : '')
const pickerValue = computed(() => selected.value?.hex.slice(0, 7) ?? '#1E90FF')
const report = computed(() => {
  if (!selected.value) {
    return ''
  }

  return [
    `HEX: ${selected.value.hex}`,
    `RGB: ${formatRgb(selected.value.rgb, selected.value.alpha)}`,
    `HSL: ${formatHsl(selected.value.hsl, selected.value.alpha)}`,
  ].join('\n')
})

function isSupportedImage(file: File): boolean {
  return ACCEPTED_TYPES.has(file.type)
    || /\.(?:png|jpe?g|webp|gif)$/i.test(file.name)
}

function resetFileInput() {
  if (fileInput.value) {
    fileInput.value.value = ''
  }
}

function handleFile(file: File) {
  const id = ++requestId

  loading.value = false
  error.value = ''

  if (!isSupportedImage(file)) {
    error.value = 'Choose a PNG, JPEG, WebP or GIF image.'
    return
  }

  if (file.size > MAX_IMAGE_BYTES) {
    error.value = 'Image must be 8 MB or smaller.'
    return
  }

  loading.value = true
  fileName.value = file.name
  fileSize.value = file.size
  palette.value = []
  selectedPoint.value = null
  selected.value = DEFAULT_COLOR
  hasImage.value = false

  void readImageAsDataUrl(file)
    .then(dataUrl => loadImage(dataUrl, id))
    .catch((err) => {
      if (id !== requestId) {
        return
      }

      loading.value = false
      error.value = extractErrorMessage(err, 'Could not read this image.')
    })
}

function loadImage(dataUrl: string, id: number) {
  const image = new Image()

  image.onload = () => {
    if (id !== requestId) {
      return
    }

    if (!drawImage(image)) {
      loading.value = false
      error.value = 'Could not draw this image.'
      return
    }

    const pixels = sampleImagePixels(image)
    palette.value = extractPalette(pixels, PALETTE_SIZE)
    selected.value = palette.value[0]
      ? createParsedColor({
          r: palette.value[0].r,
          g: palette.value[0].g,
          b: palette.value[0].b,
        })
      : DEFAULT_COLOR
    selectedPoint.value = null
    hasImage.value = true
    loading.value = false
  }

  image.onerror = () => {
    if (id !== requestId) {
      return
    }

    loading.value = false
    error.value = 'Could not open this image.'
  }

  image.src = dataUrl
}

function drawImage(image: HTMLImageElement): boolean {
  const canvas = canvasEl.value
  const naturalWidth = image.naturalWidth || image.width
  const naturalHeight = image.naturalHeight || image.height
  const longestSide = Math.max(naturalWidth, naturalHeight)

  if (!canvas || longestSide === 0) {
    return false
  }

  const scale = Math.min(1, MAX_CANVAS_DIMENSION / longestSide)
  const width = Math.max(1, Math.round(naturalWidth * scale))
  const height = Math.max(1, Math.round(naturalHeight * scale))
  const context = canvas.getContext('2d', { willReadFrequently: true })

  if (!context) {
    return false
  }

  canvas.width = width
  canvas.height = height
  canvasWidth.value = width
  canvasHeight.value = height
  context.clearRect(0, 0, width, height)
  context.drawImage(image, 0, 0, width, height)

  return true
}

function onCanvasClick(event: MouseEvent) {
  const canvas = canvasEl.value

  if (!canvas || !hasImage.value) {
    return
  }

  const rect = canvas.getBoundingClientRect()
  const x = Math.floor((event.clientX - rect.left) * (canvas.width / rect.width))
  const y = Math.floor((event.clientY - rect.top) * (canvas.height / rect.height))

  if (x < 0 || y < 0 || x >= canvas.width || y >= canvas.height) {
    return
  }

  const context = canvas.getContext('2d', { willReadFrequently: true })

  if (!context) {
    return
  }

  const data = context.getImageData(x, y, 1, 1).data

  selected.value = createParsedColor(
    { r: data[0], g: data[1], b: data[2] },
    data[3] / 255,
  )
  selectedPoint.value = { x, y }
}

function selectSwatch(swatch: PaletteSwatch) {
  selected.value = createParsedColor({
    r: swatch.r,
    g: swatch.g,
    b: swatch.b,
  })
  selectedPoint.value = null
}

function onPickerInput(event: Event) {
  const color = parseColor((event.target as HTMLInputElement).value)

  if (!color) {
    return
  }

  selected.value = color
  selectedPoint.value = null
}

function onFileChange(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]

  if (!file) {
    return
  }

  input.value = ''
  handleFile(file)
}

function onDrop(event: DragEvent) {
  dragActive.value = false
  const file = event.dataTransfer?.files?.[0]

  if (file) {
    handleFile(file)
  }
}

function reset() {
  requestId += 1
  loading.value = false
  error.value = ''
  fileName.value = ''
  fileSize.value = 0
  palette.value = []
  selected.value = DEFAULT_COLOR
  selectedPoint.value = null
  hasImage.value = false
  resetFileInput()

  const canvas = canvasEl.value
  const context = canvas?.getContext('2d')

  if (canvas && context) {
    context.clearRect(0, 0, canvas.width, canvas.height)
  }
}
</script>

<template>
  <BaseView :input-text="fileName" :output-text="report" :tool="tool" @clear="reset">
    <div class="card p-default">
      <div class="mb-default flex flex-wrap items-center justify-between gap-small">
        <div>
          <p class="body2 text-text-color">
            Selected color
          </p>
          <p class="caption text-medium-grey">
            {{ selectedPoint ? 'Sampled from the image' : 'From the picker or palette' }}
          </p>
        </div>

        <label class="flex items-center gap-small caption text-medium-grey">
          Pick manually
          <input
            type="color" :value="pickerValue"
            class="h-8 w-10 cursor-pointer rounded border border-hairline bg-dark-deep p-0.5"
            aria-label="Pick a color manually" @input="onPickerInput"
          >
        </label>
      </div>

      <div class="flex items-center gap-default">
        <ColorSwatch :color="selected" class="h-16 w-16 shrink-0" />
        <div class="min-w-0">
          <p class="font-mono text-lg font-semibold text-text-color">
            {{ selected?.hex ?? '—' }}
          </p>
          <p v-if="selectedPoint" class="caption text-medium-grey">
            Pixel {{ selectedPoint.x }}, {{ selectedPoint.y }}
          </p>
        </div>
      </div>

      <ColorCodeList v-if="selected" :color="selected" class="mt-default" />
    </div>

    <div class="mt-default">
      <label
        for="image-color-picker-file"
        class="flex cursor-pointer flex-col items-center justify-center gap-small rounded-lg border border-dashed p-large text-center outline-none transition-colors duration-200 has-[:focus-visible]:border-telegram-blue/60"
        :class="dragActive
          ? 'border-telegram-blue/60 bg-telegram-blue/5'
          : 'border-medium-grey/30 bg-dark-background/50 hover:border-telegram-blue/40 hover:bg-white/[0.03]'"
        @dragenter.prevent="dragActive = true" @dragover.prevent="dragActive = true" @dragleave="dragActive = false"
        @drop.prevent="onDrop"
      >
        <span class="icon-tile h-11 w-11" aria-hidden="true">
          <svg
            xmlns="http://www.w3.org/2000/svg" class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor"
            stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
          >
            <rect x="3" y="3" width="18" height="18" rx="2" />
            <circle cx="8.5" cy="8.5" r="1.5" />
            <path d="m21 15-5-5L5 21" />
          </svg>
        </span>

        <span class="body2 text-text-color">
          Choose an image or drop it here
        </span>
        <span class="caption text-medium-grey">
          PNG, JPEG, WebP or GIF · up to 8 MB
        </span>

        <input
          id="image-color-picker-file" ref="fileInput" type="file" class="sr-only" :accept="IMAGE_ACCEPT"
          @change="onFileChange"
        >
      </label>

      <div v-if="fileName" class="mt-small flex flex-wrap items-center gap-small">
        <span class="chip max-w-full truncate">{{ fileName }}</span>
        <span v-if="fileSizeLabel" class="chip">{{ fileSizeLabel }}</span>
      </div>
    </div>

    <div v-if="loading" class="mt-default flex items-center gap-small body2 text-medium-grey">
      <span class="spinner" />
      Reading image…
    </div>

    <div v-if="error" class="alert-danger mt-default" role="alert">
      <svg
        xmlns="http://www.w3.org/2000/svg" class="mt-0.5 h-4 w-4 shrink-0" viewBox="0 0 24 24" fill="none"
        stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"
      >
        <path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z" />
        <path d="M12 9v4" />
        <path d="M12 17h.01" />
      </svg>
      <span>{{ error }}</span>
    </div>

    <div
      v-if="!hasImage && !loading"
      class="mt-default rounded-md border border-dashed border-medium-grey/30 bg-dark-background/50 p-large text-center body2 text-medium-grey"
    >
      Load an image to sample its colors, or use the color picker above.
    </div>

    <div v-show="hasImage" class="mt-default">
      <div class="relative inline-block max-w-full">
        <canvas
          ref="canvasEl" class="block h-auto max-w-full cursor-crosshair rounded-lg border border-hairline"
          @click="onCanvasClick"
        />

        <span
          v-if="selectedPoint"
          class="pointer-events-none absolute h-4 w-4 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-white shadow-[0_0_0_1px_rgba(0,0,0,0.65)]"
          :style="{
            left: `${(selectedPoint.x / canvasWidth) * 100}%`,
            top: `${(selectedPoint.y / canvasHeight) * 100}%`,
            backgroundColor: selected?.hex ?? 'transparent',
          }"
        />
      </div>
    </div>

    <div v-if="palette.length" class="mt-default">
      <div class="mb-small flex flex-wrap items-center justify-between gap-small">
        <p class="body2 text-text-color">
          Dominant colors
        </p>
        <p class="caption text-medium-grey">
          Click a swatch or anywhere on the image
        </p>
      </div>

      <div class="grid grid-cols-4 gap-small sm:grid-cols-8">
        <button
          v-for="(swatch, index) in palette" :key="`${index}-${swatch.hex}`" type="button"
          class="group flex flex-col items-center gap-1" :title="swatch.hex" :aria-label="`Pick ${swatch.hex}`"
          @click="selectSwatch(swatch)"
        >
          <span
            class="block h-10 w-full rounded-md border border-hairline transition-transform duration-200 group-hover:scale-105"
            :style="{ backgroundColor: swatch.hex }"
          />
          <span class="caption font-mono text-medium-grey group-hover:text-text-color">
            {{ swatch.hex }}
          </span>
        </button>
      </div>
    </div>
  </BaseView>
</template>
