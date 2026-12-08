<script setup lang="ts">
import type { Tool } from '../../models/Tool'
import type { CsvDelimiter } from '../../services/data/csv.service'
import type { CodecLabels } from '../../types/codec'
import { ref, watch } from 'vue'
import BaseView from '../../components/BaseView.vue'
import CodecPanel from '../../components/codec/CodecPanel.vue'
import { useCodec } from '../../composables/useCodec'
import CsvService from '../../services/data/csv.service'

defineProps<{ tool: Tool }>()

const delimiter = ref<CsvDelimiter>('comma')

const labels: CodecLabels = {
  encode: {
    tab: 'CSV → JSON',
    input: 'CSV input',
    output: 'JSON output',
  },
  decode: {
    tab: 'JSON → CSV',
    input: 'JSON input',
    output: 'CSV output',
  },
}

const { mode, input, output, error, loading, setMode, clear, refresh } = useCodec({
  encode: value => CsvService.toJson(value, delimiter.value),
  decode: value => CsvService.fromJson(value, delimiter.value),
})

watch(delimiter, () => refresh())
</script>

<template>
  <BaseView
    v-model:input-text="input"
    v-model:output-text="output"
    :tool="tool"
    @clear="clear"
  >
    <CodecPanel
      v-model:input="input"
      :mode="mode"
      :output="output"
      :error="error"
      :loading="loading"
      :labels="labels"
      input-mono
      output-mono
      @update:mode="setMode"
    >
      <template #options>
        <div class="mb-default flex flex-wrap items-center gap-default">
          <label for="csv-delimiter" class="body2 text-medium-grey">
            Delimiter
          </label>

          <div class="relative">
            <select id="csv-delimiter" v-model="delimiter" class="select w-40">
              <option value="comma">
                Comma (,)
              </option>
              <option value="semicolon">
                Semicolon (;)
              </option>
              <option value="tab">
                Tab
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
      </template>
    </CodecPanel>

    <p class="caption mt-default text-medium-grey">
      CSV uses the first row as headers. JSON → CSV expects an array of objects (or primitive
      values); nested values are written as compact JSON strings.
    </p>
  </BaseView>
</template>
