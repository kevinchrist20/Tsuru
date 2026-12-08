import type { JsonDiffKind } from '../types/bindings/JsonDiffKind'
import type { JsonDiffResult } from '../types/bindings/JsonDiffResult'

const KIND_LABELS: Record<JsonDiffKind, string> = {
  added: 'Added',
  removed: 'Removed',
  changed: 'Changed',
}

const KIND_PREFIXES: Record<JsonDiffKind, string> = {
  added: '+',
  removed: '-',
  changed: '~',
}

export function diffKindLabel(kind: JsonDiffKind): string {
  return KIND_LABELS[kind]
}

export function buildDiffReport(result: JsonDiffResult): string {
  const summary = `${result.added} added, ${result.removed} removed, ${result.changed} changed`

  if (result.entries.length === 0) {
    return `No differences found (${summary}).`
  }

  const lines = result.entries.map((entry) => {
    const parts = [`${KIND_PREFIXES[entry.kind]} ${entry.path}`]

    if (entry.before !== null) {
      parts.push(`  before: ${entry.before}`)
    }

    if (entry.after !== null) {
      parts.push(`  after: ${entry.after}`)
    }

    return parts.join('\n')
  })

  return [`JSON Diff: ${summary}`, ...lines].join('\n\n')
}
