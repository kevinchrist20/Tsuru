import { describe, expect, it } from 'vitest'
import {
  createParsedColor,
  cssColorValue,
  formatHsl,
  formatRgb,
  hslToRgb,
  parseColor,
  rgbToHex,
  rgbToHsl,
} from './color'

describe('parseColor', () => {
  it('parses six-digit hex colors', () => {
    const color = parseColor('#1E90FF')

    expect(color).not.toBeNull()
    expect(color?.rgb).toEqual({ r: 30, g: 144, b: 255 })
    expect(color?.hsl).toEqual({ h: 210, s: 100, l: 56 })
    expect(color?.hex).toBe('#1E90FF')
    expect(color?.alpha).toBe(1)
  })

  it('expands short hex colors', () => {
    const color = parseColor('#f00')

    expect(color?.rgb).toEqual({ r: 255, g: 0, b: 0 })
    expect(color?.hex).toBe('#FF0000')
    expect(color?.hsl).toEqual({ h: 0, s: 100, l: 50 })
  })

  it('parses eight-digit hex alpha', () => {
    const color = parseColor('#0000FF80')

    expect(color?.rgb).toEqual({ r: 0, g: 0, b: 255 })
    expect(color?.hex).toBe('#0000FF80')
    expect(color?.alpha).toBeCloseTo(0.502, 3)
  })

  it('parses rgb() and rgba()', () => {
    const rgb = parseColor('rgb(0, 128, 255)')
    expect(rgb?.rgb).toEqual({ r: 0, g: 128, b: 255 })
    expect(rgb?.hex).toBe('#0080FF')

    const rgba = parseColor('rgba(0, 0, 255, 0.5)')
    expect(rgba?.hex).toBe('#0000FF80')
    expect(formatRgb(rgba!.rgb, rgba!.alpha)).toBe('rgba(0, 0, 255, 0.5)')
  })

  it('parses rgb percentages', () => {
    const color = parseColor('rgb(100%, 0%, 0%)')

    expect(color?.rgb).toEqual({ r: 255, g: 0, b: 0 })
  })

  it('parses hsl() and normalizes back to hsl', () => {
    const color = parseColor('hsl(210, 100%, 56%)')

    expect(color?.rgb).toEqual({ r: 31, g: 143, b: 255 })
    expect(color?.hsl).toEqual({ h: 210, s: 100, l: 56 })
    expect(formatHsl(color!.hsl)).toBe('hsl(210, 100%, 56%)')
  })

  it('parses hsla() with alpha', () => {
    const color = parseColor('hsla(0, 100%, 50%, 25%)')

    expect(color?.rgb).toEqual({ r: 255, g: 0, b: 0 })
    expect(color?.alpha).toBe(0.25)
    expect(formatHsl(color!.hsl, color!.alpha)).toBe('hsla(0, 100%, 50%, 0.25)')
  })

  it('ignores surrounding whitespace and case', () => {
    const color = parseColor('  #1e90ff  ')

    expect(color?.hex).toBe('#1E90FF')
  })

  it('rejects unsupported or malformed input', () => {
    expect(parseColor('')).toBeNull()
    expect(parseColor('blue')).toBeNull()
    expect(parseColor('#12345')).toBeNull()
    expect(parseColor('rgb(1, 2)')).toBeNull()
    expect(parseColor('hsl(a, b, c)')).toBeNull()
  })
})

describe('color conversions', () => {
  it('converts rgb to hsl', () => {
    expect(rgbToHsl({ r: 255, g: 255, b: 255 })).toEqual({ h: 0, s: 0, l: 100 })
    expect(rgbToHsl({ r: 0, g: 0, b: 0 })).toEqual({ h: 0, s: 0, l: 0 })
  })

  it('converts hsl to rgb', () => {
    expect(hslToRgb({ h: 0, s: 0, l: 50 })).toEqual({ r: 128, g: 128, b: 128 })
  })

  it('formats hex in uppercase and includes alpha when needed', () => {
    expect(rgbToHex({ r: 0, g: 128, b: 255 })).toBe('#0080FF')
    expect(rgbToHex({ r: 0, g: 128, b: 255 }, 0.5)).toBe('#0080FF80')
  })

  it('clamps channels when building a color', () => {
    const color = createParsedColor({ r: -10, g: 300, b: 12.6 }, 2)

    expect(color.rgb).toEqual({ r: 0, g: 255, b: 13 })
    expect(color.alpha).toBe(1)
  })

  it('exposes a css rgba value', () => {
    expect(cssColorValue(parseColor('rgba(1, 2, 3, 0.4)')!)).toBe(
      'rgba(1, 2, 3, 0.4)',
    )
  })
})
