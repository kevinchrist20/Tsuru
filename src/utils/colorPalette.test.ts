import type { Rgb } from './color'
import { describe, expect, it } from 'vitest'
import { extractPalette } from './colorPalette'

function rgb(r: number, g: number, b: number): Rgb {
  return { r, g, b }
}

describe('extractPalette', () => {
  it('returns no colors for an empty sample', () => {
    expect(extractPalette([], 8)).toEqual([])
    expect(extractPalette([
      rgb(255, 0, 0),
    ], 0)).toEqual([])
  })

  it('returns a single swatch for a flat image', () => {
    const palette = extractPalette([
      rgb(255, 0, 0),
      rgb(255, 0, 0),
      rgb(255, 0, 0),
    ], 8)

    expect(palette).toEqual([
      {
        r: 255,
        g: 0,
        b: 0,
        hex: '#FF0000',
        population: 3,
      },
    ])
  })

  it('orders dominant colors by population', () => {
    const palette = extractPalette([
      rgb(255, 0, 0),
      rgb(255, 0, 0),
      rgb(0, 0, 255),
    ], 2)

    expect(palette).toHaveLength(2)
    expect(palette[0]).toMatchObject({ hex: '#FF0000', population: 2 })
    expect(palette[1]).toMatchObject({ hex: '#0000FF', population: 1 })
  })

  it('splits into distinct colors up to the requested count', () => {
    const palette = extractPalette([
      rgb(255, 0, 0),
      rgb(0, 255, 0),
      rgb(0, 0, 255),
    ], 8)

    expect(palette).toHaveLength(3)
    expect(palette.map(swatch => swatch.hex).sort()).toEqual([
      '#0000FF',
      '#00FF00',
      '#FF0000',
    ])
  })

  it('averages colors when fewer buckets than colors are requested', () => {
    const palette = extractPalette([
      rgb(10, 0, 0),
      rgb(20, 0, 0),
    ], 1)

    expect(palette).toEqual([
      {
        r: 15,
        g: 0,
        b: 0,
        hex: '#0F0000',
        population: 2,
      },
    ])
  })

  it('never returns more swatches than requested', () => {
    const pixels = Array.from({ length: 20 }, (_, index) => rgb(index * 12, 0, 0))
    const palette = extractPalette(pixels, 4)

    expect(palette.length).toBeLessThanOrEqual(4)
    expect(palette.reduce((total, swatch) => total + swatch.population, 0)).toBe(20)
  })
})
