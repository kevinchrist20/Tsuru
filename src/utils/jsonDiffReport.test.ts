import type { JsonDiffResult } from '../types/bindings/JsonDiffResult'
import { describe, expect, it } from 'vitest'
import { buildDiffReport } from './jsonDiffReport'

function makeResult(overrides: Partial<JsonDiffResult> = {}): JsonDiffResult {
  return {
    entries: [],
    added: 0,
    removed: 0,
    changed: 0,
    ...overrides,
  }
}

describe('buildDiffReport', () => {
  it('reports when there are no differences', () => {
    expect(buildDiffReport(makeResult())).toBe(
      'No differences found (0 added, 0 removed, 0 changed).',
    )
  })

  it('renders changed entries with before and after values', () => {
    const report = buildDiffReport(makeResult({
      changed: 1,
      entries: [
        {
          path: '$.user.name',
          kind: 'changed',
          before: '"A"',
          after: '"B"',
        },
      ],
    }))

    expect(report).toContain('JSON Diff: 0 added, 0 removed, 1 changed')
    expect(report).toContain('~ $.user.name')
    expect(report).toContain('  before: "A"')
    expect(report).toContain('  after: "B"')
  })

  it('renders added and removed entries', () => {
    const report = buildDiffReport(makeResult({
      added: 1,
      removed: 1,
      entries: [
        {
          path: '$.old',
          kind: 'removed',
          before: '1',
          after: null,
        },
        {
          path: '$.new',
          kind: 'added',
          before: null,
          after: '2',
        },
      ],
    }))

    expect(report).toContain('- $.old')
    expect(report).toContain('  before: 1')
    expect(report).toContain('+ $.new')
    expect(report).toContain('  after: 2')
  })
})
