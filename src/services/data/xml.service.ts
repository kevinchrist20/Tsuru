import { invoke } from '../../types/tauri_commands'

const XmlService = {
  fromJson(input: string, root: string): Promise<string> {
    return invoke('json_to_xml', { input, root })
  },

  toJson(input: string): Promise<string> {
    return invoke('xml_to_json', { input })
  },
}

export default XmlService
