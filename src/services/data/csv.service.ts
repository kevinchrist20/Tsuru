import { invoke } from '../../types/tauri_commands'

export type CsvDelimiter = 'comma' | 'semicolon' | 'tab'

const CsvService = {
  toJson(input: string, delimiter: CsvDelimiter): Promise<string> {
    return invoke('csv_to_json', { input, delimiter })
  },

  fromJson(input: string, delimiter: CsvDelimiter): Promise<string> {
    return invoke('json_to_csv', { input, delimiter })
  },
}

export default CsvService
