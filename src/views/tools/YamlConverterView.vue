<script setup lang="ts">
import type { Tool } from '../../models/Tool'
import type { CodecLabels } from '../../types/codec'
import BaseView from '../../components/BaseView.vue'
import CodecPanel from '../../components/codec/CodecPanel.vue'
import { useCodec } from '../../composables/useCodec'
import YamlService from '../../services/data/yaml.service'

defineProps<{ tool: Tool }>()

const labels: CodecLabels = {
  encode: {
    tab: 'YAML → JSON',
    input: 'YAML input',
    output: 'JSON output',
  },
  decode: {
    tab: 'JSON → YAML',
    input: 'JSON input',
    output: 'YAML output',
  },
}

const { mode, input, output, error, loading, setMode, clear } = useCodec({
  encode: value => YamlService.toJson(value),
  decode: value => YamlService.fromJson(value),
})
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
    />

    <p class="caption mt-default text-medium-grey">
      YAML comments, anchors and aliases are resolved on the JSON side; converting JSON
      back produces a fresh YAML document without comments.
    </p>
  </BaseView>
</template>
