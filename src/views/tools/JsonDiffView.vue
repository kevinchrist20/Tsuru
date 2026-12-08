<script setup lang="ts">
import type { Tool } from '../../models/Tool'
import type { JsonDiffKind } from '../../types/bindings/JsonDiffKind'
import type { JsonDiffResult } from '../../types/bindings/JsonDiffResult'
import { computed, ref, watch } from 'vue'
import BaseView from '../../components/BaseView.vue'
import JsonDiffService from '../../services/data/json-diff.service'
import { extractErrorMessage } from '../../utils/error'
import { buildDiffReport, diffKindLabel } from '../../utils/jsonDiffReport'

defineProps<{ tool: Tool }>()

const left = ref('')
const right = ref('')
const ignoreArrayOrder = ref(false)
const result = ref<JsonDiffResult | null>(null)
const error = ref('')
const loading = ref(false)

let timer: ReturnType<typeof setTimeout> | undefined
let requestId = 0

const report = computed(() => result.value
  ? buildDiffReport(result.value)
  : '')
const hasAnyInput = computed(() => left.value.trim().length > 0 || right.value.trim().length > 0)
const hasBothInputs = computed(() => left.value.trim().length > 0 && right.value.trim().length > 0)

const KIND_CLASSES: Record<JsonDiffKind, string> = {
  added: 'border-emerald-400/30 bg-emerald-400/10 text-emerald-300',
  removed: 'border-rose-400/30 bg-rose-400/10 text-rose-300',
  changed: 'border-amber-400/30 bg-amber-400/10 text-amber-300',
}

async function run() {
  const id = ++requestId
  loading.value = true
  error.value = ''

  try {
    const diff = await JsonDiffService.diff(
      left.value,
      right.value,
      ignoreArrayOrder.value,
    )

    if (id !== requestId) {
      return
    }

    result.value = diff
  }
  catch (err) {
    if (id !== requestId) {
      return
    }

    result.value = null
    error.value = extractErrorMessage(err, 'Could not compare the documents.')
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

  if (!hasBothInputs.value) {
    result.value = null
    error.value = ''
    return
  }

  timer = setTimeout(() => {
    timer = undefined
    void run()
  }, 250)
}

watch([left, right, ignoreArrayOrder], schedule)

function swapSides() {
  const currentLeft = left.value
  left.value = right.value
  right.value = currentLeft
}

function reset() {
  if (timer) {
    clearTimeout(timer)
    timer = undefined
  }

  requestId += 1
  left.value = ''
  right.value = ''
  result.value = null
  error.value = ''
  loading.value = false
}
</script>

<template>
  <BaseView
    :input-text="left"
    :output-text="report"
    :tool="tool"
    @clear="reset"
  >
    <div class="mb-default flex flex-wrap items-center justify-between gap-small">
      <div class="flex flex-wrap items-center gap-small">
        <label class="cursor-pointer">
          <input v-model="ignoreArrayOrder" type="checkbox" class="peer sr-only">
          <span class="chip cursor-pointer select-none px-3 py-1 text-xs transition-colors duration-200 peer-checked:border-telegram-blue/40 peer-checked:bg-telegram-blue/15 peer-checked:text-telegram-blue peer-focus-visible:ring-2 peer-focus-visible:ring-telegram-blue/50">
            Ignore array order
          </span>
        </label>

        <p class="caption text-medium-grey">
          Compare arrays as unordered collections
        </p>
      </div>

      <button type="button" class="btn btn-ghost" :disabled="!hasAnyInput" @click="swapSides">
        <svg xmlns="http://www.w3.org/2000/svg" class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="M7 16H3m0 0 3-3m-3 3 3 3" />
          <path d="M17 8h4m0 0-3-3m3 3-3 3" />
        </svg>
        Swap sides
      </button>
    </div>

    <div class="grid gap-default md:grid-cols-2">
      <div>
        <div class="mb-small flex items-center justify-between">
          <label for="json-diff-left" class="block body2 text-text-color">
            Original JSON
          </label>
          <span class="caption tabular-nums text-medium-grey">
            {{ left.length.toLocaleString() }} chars
          </span>
        </div>
        <textarea
          id="json-diff-left"
          v-model="left"
          class="field w-full resize-y font-mono"
          rows="10"
          placeholder="Paste the original JSON"
          spellcheck="false"
          autocomplete="off"
        />
      </div>

      <div>
        <div class="mb-small flex items-center justify-between">
          <label for="json-diff-right" class="block body2 text-text-color">
            Updated JSON
          </label>
          <span class="caption tabular-nums text-medium-grey">
            {{ right.length.toLocaleString() }} chars
          </span>
        </div>
        <textarea
          id="json-diff-right"
          v-model="right"
          class="field w-full resize-y font-mono"
          rows="10"
          placeholder="Paste the updated JSON"
          spellcheck="false"
          autocomplete="off"
        />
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

    <div v-else-if="loading" class="mt-default flex items-center gap-small body2 text-medium-grey">
      <span class="spinner" />
      Comparing documents…
    </div>

    <div v-else-if="result" class="mt-default">
      <div class="mb-default flex flex-wrap items-center gap-small">
        <span class="rounded-full border px-2.5 py-0.5 text-xs font-semibold" :class="KIND_CLASSES.added">
          {{ result.added }} added
        </span>
        <span class="rounded-full border px-2.5 py-0.5 text-xs font-semibold" :class="KIND_CLASSES.removed">
          {{ result.removed }} removed
        </span>
        <span class="rounded-full border px-2.5 py-0.5 text-xs font-semibold" :class="KIND_CLASSES.changed">
          {{ result.changed }} changed
        </span>
      </div>

      <div
        v-if="result.entries.length === 0"
        class="rounded-md border border-dashed border-medium-grey/30 bg-dark-background/50 p-large text-center body2 text-medium-grey"
      >
        No differences — the documents are structurally identical.
      </div>

      <div v-else class="flex flex-col gap-small">
        <div
          v-for="(entry, index) in result.entries"
          :key="`${index}-${entry.path}`"
          class="card p-default"
        >
          <div class="mb-small flex flex-wrap items-center gap-small">
            <span class="rounded-full border px-2 py-0.5 text-xs font-semibold" :class="KIND_CLASSES[entry.kind]">
              {{ diffKindLabel(entry.kind) }}
            </span>
            <code class="min-w-0 flex-1 truncate font-mono text-xs text-light-grey" :title="entry.path">
              {{ entry.path }}
            </code>
          </div>

          <div
            class="grid gap-small"
            :class="entry.before !== null && entry.after !== null ? 'md:grid-cols-2' : ''"
          >
            <div v-if="entry.before !== null">
              <p class="caption mb-1 text-medium-grey">
                Before
              </p>
              <pre class="max-h-52 overflow-auto whitespace-pre-wrap break-words rounded-md border border-hairline bg-dark-deep p-small font-mono text-xs text-light-grey">{{ entry.before }}</pre>
            </div>

            <div v-if="entry.after !== null">
              <p class="caption mb-1 text-medium-grey">
                After
              </p>
              <pre class="max-h-52 overflow-auto whitespace-pre-wrap break-words rounded-md border border-hairline bg-dark-deep p-small font-mono text-xs text-light-grey">{{ entry.after }}</pre>
            </div>
          </div>
        </div>
      </div>
    </div>

    <div
      v-else-if="!hasBothInputs"
      class="mt-default rounded-md border border-dashed border-medium-grey/30 bg-dark-background/50 p-large text-center body2 text-medium-grey"
    >
      Paste the original and updated JSON above to see a structural diff.
    </div>
  </BaseView>
</template>
