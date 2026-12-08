<script setup lang="ts">
import type { Tool } from '../../models/Tool'
import type { CodecLabels } from '../../types/codec'
import { ref, watch } from 'vue'
import BaseView from '../../components/BaseView.vue'
import CodecPanel from '../../components/codec/CodecPanel.vue'
import { useCodec } from '../../composables/useCodec'
import XmlService from '../../services/data/xml.service'

defineProps<{ tool: Tool }>()

const rootName = ref('root')

const labels: CodecLabels = {
  encode: {
    tab: 'JSON → XML',
    input: 'JSON input',
    output: 'XML output',
  },
  decode: {
    tab: 'XML → JSON',
    input: 'XML input',
    output: 'JSON output',
  },
}

const { mode, input, output, error, loading, setMode, clear, refresh } = useCodec({
  encode: value => XmlService.fromJson(value, rootName.value),
  decode: value => XmlService.toJson(value),
})

watch(rootName, () => refresh())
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
        <div v-if="mode === 'encode'" class="mb-default flex flex-wrap items-center gap-default">
          <label for="xml-root" class="body2 text-medium-grey">
            Root element
          </label>
          <input
            id="xml-root"
            v-model="rootName"
            class="field w-40 font-mono"
            placeholder="root"
            spellcheck="false"
            autocomplete="off"
          >
          <p class="caption text-medium-grey">
            Attributes use <code>@name</code>, text uses <code>#text</code>, arrays repeat the element name
          </p>
        </div>
      </template>
    </CodecPanel>

    <p class="caption mt-default text-medium-grey">
      XML has no native arrays or types: repeated elements become JSON arrays, text values
      stay strings, and the root element name is dropped in XML → JSON (a configurable root
      is added for JSON → XML).
    </p>
  </BaseView>
</template>
