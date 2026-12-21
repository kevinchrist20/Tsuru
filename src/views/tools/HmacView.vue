<script setup lang="ts">
import type { Tool } from '../../models/Tool'
import type { HashAlgorithm, HashEncoding } from '../../services/crypto/hash.service'
import type { CodecMode } from '../../types/codec'
import { computed, ref, watch } from 'vue'
import BaseView from '../../components/BaseView.vue'
import ModeTabs from '../../components/codec/ModeTabs.vue'
import FileService from '../../services/crypto/file.service'
import { HASH_ALGORITHMS, HASH_ENCODINGS } from '../../services/crypto/hash.service'
import HmacService from '../../services/crypto/hmac.service'
import { extractErrorMessage } from '../../utils/error'

defineProps<{ tool: Tool }>()

const mode = ref<CodecMode>('encode')
const algorithm = ref<HashAlgorithm>('sha256')
const encoding = ref<HashEncoding>('hex')
const secretKey = ref('')
const showKey = ref(false)
const textInput = ref('')
const filePath = ref('')
const fileName = ref('')
const output = ref('')
const error = ref('')
const loading = ref(false)

let timer: ReturnType<typeof setTimeout> | undefined
let requestId = 0

const activeInput = computed(() => mode.value === 'encode'
  ? textInput.value
  : fileName.value)

async function run() {
  const id = ++requestId
  loading.value = true
  error.value = ''

  try {
    if (!secretKey.value) {
      output.value = ''
      return
    }

    if (mode.value === 'encode') {
      if (!textInput.value) {
        output.value = ''
        return
      }

      output.value = await HmacService.hmacText(
        textInput.value,
        secretKey.value,
        algorithm.value,
        encoding.value,
      )
    }
    else {
      if (!filePath.value) {
        output.value = ''
        return
      }

      output.value = await HmacService.hmacFile(
        filePath.value,
        secretKey.value,
        algorithm.value,
        encoding.value,
      )
    }
  }
  catch (err) {
    if (id !== requestId) {
      return
    }

    output.value = ''
    error.value = extractErrorMessage(err, 'Could not compute the HMAC.')
  }
  finally {
    if (id === requestId) {
      loading.value = false
    }
  }
}

function schedule() {
  if (timer) {
    clearTimeout(timer)
    timer = undefined
  }

  requestId += 1
  loading.value = false

  if (!secretKey.value) {
    output.value = ''
    error.value = ''
    return
  }

  if (mode.value === 'encode' && !textInput.value.trim()) {
    output.value = ''
    error.value = ''
    return
  }

  if (mode.value === 'decode' && !filePath.value) {
    output.value = ''
    error.value = ''
    return
  }

  timer = setTimeout(() => {
    timer = undefined
    void run()
  }, 150)
}

watch([
  textInput,
  filePath,
  secretKey,
  algorithm,
  encoding,
  mode,
], schedule)

async function chooseFile() {
  error.value = ''

  try {
    const path = await FileService.pickFile()

    if (!path) {
      return
    }

    filePath.value = path
    fileName.value = path.split(/[\\/]/).pop() || path
    mode.value = 'decode'
  }
  catch (err) {
    error.value = extractErrorMessage(err, 'Could not open the file picker.')
  }
}

function reset() {
  if (timer) {
    clearTimeout(timer)
    timer = undefined
  }

  requestId += 1
  loading.value = false
  secretKey.value = ''
  showKey.value = false
  textInput.value = ''
  filePath.value = ''
  fileName.value = ''
  output.value = ''
  error.value = ''
}
</script>

<template>
  <BaseView
    :input-text="activeInput"
    :output-text="output"
    :tool="tool"
    @clear="reset"
  >
    <ModeTabs
      v-model="mode"
      encode-label="Text"
      decode-label="File"
    />

    <div class="mb-default">
      <div class="mb-small flex items-center justify-between">
        <label for="hmac-key" class="block body2 text-text-color">
          Secret key
        </label>
        <button
          type="button"
          class="caption font-medium text-telegram-blue transition-colors hover:text-white"
          @click="showKey = !showKey"
        >
          {{ showKey ? 'Hide' : 'Show' }}
        </button>
      </div>
      <input
        id="hmac-key"
        v-model="secretKey"
        :type="showKey ? 'text' : 'password'"
        class="field w-full font-mono"
        placeholder="Enter the HMAC key"
        spellcheck="false"
        autocomplete="off"
      >
      <p class="caption mt-1 text-medium-grey">
        The key stays on your machine and is never stored.
      </p>
    </div>

    <div class="mb-default grid gap-default sm:grid-cols-2">
      <div>
        <label for="hmac-algorithm" class="mb-small block body2 text-text-color">
          Algorithm
        </label>

        <div class="relative">
          <select id="hmac-algorithm" v-model="algorithm" class="select w-full">
            <option v-for="option in HASH_ALGORITHMS" :key="option.value" :value="option.value">
              {{ option.label }}
            </option>
          </select>

          <svg
            xmlns="http://www.w3.org/2000/svg"
            class="pointer-events-none absolute right-3 top-1/2 h-4 w-4 -translate-y-1/2 text-medium-grey"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <path d="m6 9 6 6 6-6" />
          </svg>
        </div>
      </div>

      <div>
        <label for="hmac-encoding" class="mb-small block body2 text-text-color">
          Output encoding
        </label>

        <div class="relative">
          <select id="hmac-encoding" v-model="encoding" class="select w-full">
            <option v-for="option in HASH_ENCODINGS" :key="option.value" :value="option.value">
              {{ option.label }}
            </option>
          </select>

          <svg
            xmlns="http://www.w3.org/2000/svg"
            class="pointer-events-none absolute right-3 top-1/2 h-4 w-4 -translate-y-1/2 text-medium-grey"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <path d="m6 9 6 6 6-6" />
          </svg>
        </div>
      </div>
    </div>

    <div v-if="mode === 'encode'">
      <label for="hmac-input" class="mb-small block body2 text-text-color">
        Text input
      </label>
      <textarea
        id="hmac-input"
        v-model="textInput"
        class="field w-full resize-y font-mono"
        rows="8"
        placeholder="Paste text to authenticate"
        spellcheck="false"
        autocomplete="off"
      />
    </div>

    <div v-else>
      <div class="rounded-lg border border-dashed border-medium-grey/30 bg-dark-background/50 p-large text-center">
        <p class="body2 text-text-color">
          Choose a local file to authenticate
        </p>
        <p class="caption mt-1 text-medium-grey">
          Files are read locally and never uploaded.
        </p>
        <button type="button" class="btn btn-primary mt-default" @click="chooseFile">
          Choose file
        </button>
      </div>

      <div v-if="fileName" class="mt-small flex flex-wrap items-center gap-small">
        <span class="chip max-w-full truncate">{{ fileName }}</span>
      </div>
    </div>

    <div
      v-if="error"
      class="alert-danger mt-default"
      role="alert"
    >
      <svg xmlns="http://www.w3.org/2000/svg" class="mt-0.5 h-4 w-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z" />
        <path d="M12 9v4" />
        <path d="M12 17h.01" />
      </svg>
      <span>{{ error }}</span>
    </div>

    <div class="mt-default">
      <div class="mb-small flex items-center justify-between">
        <label for="hmac-output" class="block body2 text-text-color">
          HMAC
        </label>
        <span v-if="loading" class="caption flex items-center gap-1 text-medium-grey">
          <span class="spinner" />
          Computing…
        </span>
      </div>
      <textarea
        id="hmac-output"
        :value="output"
        class="field w-full resize-y font-mono"
        rows="4"
        spellcheck="false"
        readonly
      />
    </div>
  </BaseView>
</template>
