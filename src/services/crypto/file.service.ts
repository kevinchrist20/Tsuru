import { invoke } from '../../types/tauri_commands'

const FileService = {
  pickFile(): Promise<string> {
    return invoke('pick_file')
  },
}

export default FileService
