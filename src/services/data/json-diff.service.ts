import type { JsonDiffResult } from '../../types/bindings'
import { invoke } from '../../types/tauri_commands'

const JsonDiffService = {
  diff(left: string, right: string, ignoreArrayOrder = false): Promise<JsonDiffResult> {
    return invoke('diff_json', { left, right, ignoreArrayOrder })
  },
}

export default JsonDiffService
