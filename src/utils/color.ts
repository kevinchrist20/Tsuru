export interface Rgb {
  r: number
  g: number
  b: number
}

export interface Hsl {
  h: number
  s: number
  l: number
}

export interface ParsedColor {
  rgb: Rgb
  hsl: Hsl
  hex: string
  alpha: number
}

const HEX_PATTERN = /^#?([0-9a-f]{3}|[0-9a-f]{4}|[0-9a-f]{6}|[0-9a-f]{8})$/i
const RGB_PATTERN = /^rgba?\((.+)\)$/i
const HSL_PATTERN = /^hsla?\((.+)\)$/i

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value))
}

function clampByte(value: number): number {
  return clamp(Math.round(value), 0, 255)
}

function parseRgbChannel(raw: string): number | null {
  const value = raw.trim()

  if (value.endsWith('%')) {
    const percent = Number(value.slice(0, -1))
    return Number.isFinite(percent)
      ? clampByte(percent * 2.55)
      : null
  }

  const number = Number(value)
  return Number.isFinite(number)
    ? clampByte(number)
    : null
}

function parseHslUnit(raw: string): number | null {
  const value = raw.trim().replace(/%$/, '')
  const number = Number(value)
  return Number.isFinite(number)
    ? number
    : null
}

function parseAlpha(raw: string): number | null {
  const value = raw.trim()

  if (value.endsWith('%')) {
    const percent = Number(value.slice(0, -1))
    return Number.isFinite(percent)
      ? clamp(percent / 100, 0, 1)
      : null
  }

  const number = Number(value)
  return Number.isFinite(number)
    ? clamp(number, 0, 1)
    : null
}

function parseHex(value: string): ParsedColor | null {
  const match = HEX_PATTERN.exec(value)

  if (!match) {
    return null
  }

  let hex = match[1]

  if (hex.length === 3 || hex.length === 4) {
    hex = hex.split('').map(character => character + character).join('')
  }

  const rgb: Rgb = {
    r: Number.parseInt(hex.slice(0, 2), 16),
    g: Number.parseInt(hex.slice(2, 4), 16),
    b: Number.parseInt(hex.slice(4, 6), 16),
  }
  const alpha = hex.length === 8
    ? Number.parseInt(hex.slice(6, 8), 16) / 255
    : 1

  return createParsedColor(rgb, alpha)
}

function parseRgb(value: string): ParsedColor | null {
  const match = RGB_PATTERN.exec(value)

  if (!match) {
    return null
  }

  const parts = match[1].split(',').map(part => part.trim())

  if (parts.length !== 3 && parts.length !== 4) {
    return null
  }

  const channels = parts.slice(0, 3).map(parseRgbChannel)

  if (channels.includes(null)) {
    return null
  }

  const alpha = parts.length === 4
    ? parseAlpha(parts[3])
    : 1

  if (alpha === null) {
    return null
  }

  return createParsedColor({
    r: channels[0] as number,
    g: channels[1] as number,
    b: channels[2] as number,
  }, alpha)
}

function parseHsl(value: string): ParsedColor | null {
  const match = HSL_PATTERN.exec(value)

  if (!match) {
    return null
  }

  const parts = match[1].split(',').map(part => part.trim())

  if (parts.length !== 3 && parts.length !== 4) {
    return null
  }

  const hue = parseHslUnit(parts[0].replace(/deg$/i, ''))
  const saturation = parseHslUnit(parts[1])
  const lightness = parseHslUnit(parts[2])
  const alpha = parts.length === 4
    ? parseAlpha(parts[3])
    : 1

  if (
    hue === null
    || saturation === null
    || lightness === null
    || alpha === null
  ) {
    return null
  }

  return createParsedColor(hslToRgb({
    h: hue,
    s: clamp(saturation, 0, 100),
    l: clamp(lightness, 0, 100),
  }), alpha)
}

/** Parse HEX, RGB or HSL input into a normalized color. */
export function parseColor(input: string): ParsedColor | null {
  const value = input.trim().toLowerCase()

  if (!value) {
    return null
  }

  return parseHex(value) ?? parseRgb(value) ?? parseHsl(value)
}

/** Build a normalized color from RGB channels and an optional alpha value. */
export function createParsedColor(rgb: Rgb, alpha = 1): ParsedColor {
  const normalized: Rgb = {
    r: clampByte(rgb.r),
    g: clampByte(rgb.g),
    b: clampByte(rgb.b),
  }
  const normalizedAlpha = clamp(alpha, 0, 1)

  return {
    rgb: normalized,
    hsl: rgbToHsl(normalized),
    hex: rgbToHex(normalized, normalizedAlpha),
    alpha: normalizedAlpha,
  }
}

export function rgbToHex(rgb: Rgb, alpha = 1): string {
  const base = `#${
    [rgb.r, rgb.g, rgb.b]
      .map(channel => clampByte(channel).toString(16).padStart(2, '0'))
      .join('')
      .toUpperCase()
  }`

  if (alpha < 1) {
    return `${base}${Math.round(clamp(alpha, 0, 1) * 255).toString(16).padStart(2, '0').toUpperCase()}`
  }

  return base
}

export function rgbToHsl(rgb: Rgb): Hsl {
  const r = clampByte(rgb.r) / 255
  const g = clampByte(rgb.g) / 255
  const b = clampByte(rgb.b) / 255
  const max = Math.max(r, g, b)
  const min = Math.min(r, g, b)
  const lightness = (max + min) / 2
  let hue = 0
  let saturation = 0

  if (max !== min) {
    const delta = max - min
    saturation = lightness > 0.5
      ? delta / (2 - max - min)
      : delta / (max + min)

    if (max === r) {
      hue = (g - b) / delta + (g < b
        ? 6
        : 0)
    }
    else if (max === g) {
      hue = (b - r) / delta + 2
    }
    else {
      hue = (r - g) / delta + 4
    }

    hue *= 60
  }

  return {
    h: Math.round(hue) % 360,
    s: Math.round(saturation * 100),
    l: Math.round(lightness * 100),
  }
}

export function hslToRgb(hsl: Hsl): Rgb {
  const hue = (((hsl.h % 360) + 360) % 360) / 360
  const saturation = clamp(hsl.s, 0, 100) / 100
  const lightness = clamp(hsl.l, 0, 100) / 100

  if (saturation === 0) {
    const channel = Math.round(lightness * 255)
    return { r: channel, g: channel, b: channel }
  }

  const q = lightness < 0.5
    ? lightness * (1 + saturation)
    : lightness + saturation - lightness * saturation
  const p = 2 * lightness - q

  const toChannel = (t: number): number => {
    let value = t

    if (value < 0) {
      value += 1
    }

    if (value > 1) {
      value -= 1
    }

    if (value < 1 / 6) {
      return p + (q - p) * 6 * value
    }

    if (value < 1 / 2) {
      return q
    }

    if (value < 2 / 3) {
      return p + (q - p) * (2 / 3 - value) * 6
    }

    return p
  }

  return {
    r: Math.round(toChannel(hue + 1 / 3) * 255),
    g: Math.round(toChannel(hue) * 255),
    b: Math.round(toChannel(hue - 1 / 3) * 255),
  }
}

function formatAlpha(alpha: number): string {
  return Number(clamp(alpha, 0, 1).toFixed(3)).toString()
}

export function formatRgb(rgb: Rgb, alpha = 1): string {
  const { r, g, b } = rgb

  if (alpha < 1) {
    return `rgba(${r}, ${g}, ${b}, ${formatAlpha(alpha)})`
  }

  return `rgb(${r}, ${g}, ${b})`
}

export function formatHsl(hsl: Hsl, alpha = 1): string {
  const { h, s, l } = hsl

  if (alpha < 1) {
    return `hsla(${h}, ${s}%, ${l}%, ${formatAlpha(alpha)})`
  }

  return `hsl(${h}, ${s}%, ${l}%)`
}

export function cssColorValue(color: ParsedColor): string {
  return `rgba(${color.rgb.r}, ${color.rgb.g}, ${color.rgb.b}, ${color.alpha})`
}
