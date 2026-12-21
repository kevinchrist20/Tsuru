import { invoke } from '../../types/tauri_commands'

export type HashAlgorithm = 'md5' | 'sha1' | 'sha256' | 'sha512'
export type HashEncoding = 'hex' | 'base64'

export const HASH_ALGORITHMS = [
  { value: 'md5', label: 'MD5' },
  { value: 'sha1', label: 'SHA-1' },
  { value: 'sha256', label: 'SHA-256' },
  { value: 'sha512', label: 'SHA-512' },
] as const

export const HASH_ENCODINGS = [
  { value: 'hex', label: 'Hex' },
  { value: 'base64', label: 'Base64' },
] as const

const HashService = {
  hashText(
    input: string,
    algorithm: HashAlgorithm,
    encoding: HashEncoding,
  ): Promise<string> {
    return invoke('hash_text', { input, algorithm, encoding })
  },

  hashFile(
    path: string,
    algorithm: HashAlgorithm,
    encoding: HashEncoding,
  ): Promise<string> {
    return invoke('hash_file', { path, algorithm, encoding })
  },
}

export default HashService
