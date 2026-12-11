import type { PasswordResult } from '../../types/bindings'
import { invoke } from '../../types/tauri_commands'

export interface PasswordOptions {
  length: number
  lowercase: boolean
  uppercase: boolean
  digits: boolean
  symbols: boolean
  excludeAmbiguous: boolean
}

const PasswordService = {
  generate(options: PasswordOptions): Promise<PasswordResult> {
    return invoke('generate_password', options)
  },
}

export default PasswordService
