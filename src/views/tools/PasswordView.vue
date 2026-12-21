<script setup lang="ts">
import type { Tool } from '../../models/Tool'
import type { PasswordResult } from '../../types/bindings'
import { computed, onMounted, ref, watch } from 'vue'
import BaseView from '../../components/BaseView.vue'
import PasswordService from '../../services/crypto/password.service'
import { extractErrorMessage } from '../../utils/error'

defineProps<{ tool: Tool }>()

const length = ref(20)
const lowercase = ref(true)
const uppercase = ref(true)
const digits = ref(true)
const symbols = ref(true)
const excludeAmbiguous = ref(true)
const result = ref<PasswordResult | null>(null)
const error = ref('')
const loading = ref(false)

let timer: ReturnType<typeof setTimeout> | undefined
let requestId = 0

const hasCharacterSet = computed(() =>
  lowercase.value || uppercase.value || digits.value || symbols.value,
)

const roundedEntropy = computed(() => Math.round(result.value?.entropyBits ?? 0))

const strength = computed(() => {
  const bits = result.value?.entropyBits ?? 0
  const percent = Math.min(100, Math.max(4, (bits / 128) * 100))

  if (bits >= 120) {
    return {
      label: 'Very strong',
      text: 'text-emerald-300',
      bar: 'bg-emerald-400',
      percent,
    }
  }

  if (bits >= 80) {
    return {
      label: 'Strong',
      text: 'text-teal-300',
      bar: 'bg-teal-400',
      percent,
    }
  }

  if (bits >= 50) {
    return {
      label: 'Fair',
      text: 'text-amber-300',
      bar: 'bg-amber-400',
      percent,
    }
  }

  return {
    label: 'Weak',
    text: 'text-rose-300',
    bar: 'bg-rose-400',
    percent,
  }
})

async function generate() {
  if (!hasCharacterSet.value) {
    result.value = null
    error.value = 'Select at least one character set.'
    return
  }

  const id = ++requestId
  loading.value = true
  error.value = ''

  try {
    const generated = await PasswordService.generate({
      length: length.value,
      lowercase: lowercase.value,
      uppercase: uppercase.value,
      digits: digits.value,
      symbols: symbols.value,
      excludeAmbiguous: excludeAmbiguous.value,
    })

    if (id !== requestId) {
      return
    }

    result.value = generated
  }
  catch (err) {
    if (id !== requestId) {
      return
    }

    result.value = null
    error.value = extractErrorMessage(err, 'Could not generate a password.')
  }
  finally {
    if (id === requestId) {
      loading.value = false
    }
  }
}

onMounted(() => {
  void generate()
})

watch([
  length,
  lowercase,
  uppercase,
  digits,
  symbols,
  excludeAmbiguous,
], () => {
  if (!result.value) {
    return
  }

  if (timer) {
    clearTimeout(timer)
  }

  timer = setTimeout(() => {
    timer = undefined
    void generate()
  }, 200)
})

function reset() {
  if (timer) {
    clearTimeout(timer)
    timer = undefined
  }

  requestId += 1
  loading.value = false
  result.value = null
  error.value = ''
}
</script>

<template>
  <BaseView
    input-text=""
    :output-text="result?.password ?? ''"
    :tool="tool"
    @clear="reset"
  >
    <div class="card p-default">
      <div class="mb-default flex flex-wrap items-center justify-between gap-small">
        <div>
          <p class="body2 text-text-color">
            Length
          </p>
          <p class="caption text-medium-grey">
            Between 4 and 128 characters
          </p>
        </div>
        <span class="chip font-mono text-sm">{{ length }}</span>
      </div>

      <input
        v-model.number="length"
        type="range"
        min="4"
        max="128"
        class="w-full accent-telegram-blue"
        aria-label="Password length"
      >

      <div class="mt-default flex flex-wrap gap-small">
        <label class="cursor-pointer">
          <input v-model="lowercase" type="checkbox" class="peer sr-only">
          <span class="chip cursor-pointer select-none px-3 py-1 text-xs transition-colors duration-200 peer-checked:border-telegram-blue/40 peer-checked:bg-telegram-blue/15 peer-checked:text-telegram-blue peer-focus-visible:ring-2 peer-focus-visible:ring-telegram-blue/50">
            Lowercase
          </span>
        </label>

        <label class="cursor-pointer">
          <input v-model="uppercase" type="checkbox" class="peer sr-only">
          <span class="chip cursor-pointer select-none px-3 py-1 text-xs transition-colors duration-200 peer-checked:border-telegram-blue/40 peer-checked:bg-telegram-blue/15 peer-checked:text-telegram-blue peer-focus-visible:ring-2 peer-focus-visible:ring-telegram-blue/50">
            Uppercase
          </span>
        </label>

        <label class="cursor-pointer">
          <input v-model="digits" type="checkbox" class="peer sr-only">
          <span class="chip cursor-pointer select-none px-3 py-1 text-xs transition-colors duration-200 peer-checked:border-telegram-blue/40 peer-checked:bg-telegram-blue/15 peer-checked:text-telegram-blue peer-focus-visible:ring-2 peer-focus-visible:ring-telegram-blue/50">
            Digits
          </span>
        </label>

        <label class="cursor-pointer">
          <input v-model="symbols" type="checkbox" class="peer sr-only">
          <span class="chip cursor-pointer select-none px-3 py-1 text-xs transition-colors duration-200 peer-checked:border-telegram-blue/40 peer-checked:bg-telegram-blue/15 peer-checked:text-telegram-blue peer-focus-visible:ring-2 peer-focus-visible:ring-telegram-blue/50">
            Symbols
          </span>
        </label>

        <label class="cursor-pointer">
          <input v-model="excludeAmbiguous" type="checkbox" class="peer sr-only">
          <span class="chip cursor-pointer select-none px-3 py-1 text-xs transition-colors duration-200 peer-checked:border-telegram-blue/40 peer-checked:bg-telegram-blue/15 peer-checked:text-telegram-blue peer-focus-visible:ring-2 peer-focus-visible:ring-telegram-blue/50">
            Exclude ambiguous
          </span>
        </label>
      </div>

      <button type="button" class="btn btn-primary mt-default" :disabled="loading" @click="generate">
        {{ loading ? 'Generating…' : 'Generate password' }}
      </button>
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

    <div v-if="result" class="card mt-default p-default">
      <div class="mb-default flex flex-wrap items-center justify-between gap-small">
        <p class="body2 text-text-color">
          Generated password
        </p>
        <span class="chip">
          {{ result.poolSize }} character pool
        </span>
      </div>

      <code class="block break-all rounded-lg border border-hairline bg-dark-deep p-default font-mono text-lg text-text-color">{{ result.password }}</code>

      <div class="mt-default">
        <div class="mb-small flex items-center justify-between gap-small">
          <span class="caption font-semibold" :class="strength.text">
            {{ strength.label }}
          </span>
          <span class="caption tabular-nums text-medium-grey">
            ~{{ roundedEntropy }} bits
          </span>
        </div>
        <div
          class="h-2 overflow-hidden rounded-full bg-white/10"
          role="progressbar"
          :aria-valuenow="roundedEntropy"
          aria-valuemin="0"
          aria-valuemax="128"
          :aria-label="`Password strength: ${strength.label}`"
        >
          <div
            class="h-full rounded-full transition-all duration-300"
            :class="strength.bar"
            :style="{ width: `${strength.percent}%` }"
          />
        </div>
      </div>

      <p class="caption mt-1 text-medium-grey">
        Generated with the OS random source. Nothing leaves your device.
      </p>
    </div>

    <div
      v-else-if="!loading && !error"
      class="mt-default rounded-md border border-dashed border-medium-grey/30 bg-dark-background/50 p-large text-center body2 text-medium-grey"
    >
      Generate a password to see it here.
    </div>
  </BaseView>
</template>
