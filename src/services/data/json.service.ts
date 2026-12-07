import { invoke } from '../../types/tauri_commands'

const JsonService = {
  format(input: string, indent = 2): Promise<string> {
    return invoke('format_json', { input, indent })
  },

  minify(input: string): Promise<string> {
    return invoke('minify_json', { input })
  },
}

export default JsonService
