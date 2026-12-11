import type { HashAlgorithm, HashEncoding } from './hash.service'
import { invoke } from '../../types/tauri_commands'

const HmacService = {
  hmacText(
    input: string,
    key: string,
    algorithm: HashAlgorithm,
    encoding: HashEncoding,
  ): Promise<string> {
    return invoke('hmac_text', { input, key, algorithm, encoding })
  },

  hmacFile(
    path: string,
    key: string,
    algorithm: HashAlgorithm,
    encoding: HashEncoding,
  ): Promise<string> {
    return invoke('hmac_file', { path, key, algorithm, encoding })
  },
}

export default HmacService
