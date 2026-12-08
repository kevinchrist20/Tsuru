import { invoke } from '../../types/tauri_commands'

const YamlService = {
  toJson(input: string): Promise<string> {
    return invoke('yaml_to_json', { input })
  },

  fromJson(input: string): Promise<string> {
    return invoke('json_to_yaml', { input })
  },
}

export default YamlService
