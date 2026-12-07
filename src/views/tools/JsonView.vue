<script setup lang="ts">
import type { Tool } from '../../models/Tool'
import type { CodecLabels } from '../../types/codec'
import { ref, watch } from 'vue'
import BaseView from '../../components/BaseView.vue'
import CodecPanel from '../../components/codec/CodecPanel.vue'
import { useCodec } from '../../composables/useCodec'
import JsonService from '../../services/data/json.service'

defineProps<{ tool: Tool }>()

const indent = ref<2 | 4>(2)

const jsonLabels: CodecLabels = {
  encode: {
    tab: 'Format',
    input: 'JSON input',
    output: 'Formatted JSON',
  },
  decode: {
    tab: 'Minify',
    input: 'JSON input',
    output: 'Minified JSON',
  },
}

const { mode, input, output, error, loading, setMode, clear, refresh } = useCodec({
  encode: value => JsonService.format(value, indent.value),
  decode: value => JsonService.minify(value),
})

watch(indent, () => refresh())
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
      :labels="jsonLabels"
      input-mono
      output-mono
      @update:mode="setMode"
    >
      <template #options>
        <div v-if="mode === 'encode'" class="mb-default flex flex-wrap items-center gap-default">
          <label for="json-indent" class="body2 text-medium-grey">
            Indent
          </label>

          <div class="relative">
            <select id="json-indent" v-model.number="indent" class="select w-36">
              <option :value="2">
                2 spaces
              </option>
              <option :value="4">
                4 spaces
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

          <p class="caption text-medium-grey">
            Key order and numeric precision are preserved
          </p>
        </div>
      </template>
    </CodecPanel>
  </BaseView>
</template>
