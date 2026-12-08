import type { Rgb } from './color'
import { rgbToHex } from './color'

export interface PaletteSwatch extends Rgb {
  hex: string
  population: number
}

interface Bucket {
  pixels: Rgb[]
}

const CHANNELS: (keyof Rgb)[] = ['r', 'g', 'b']

function channelRange(bucket: Bucket, channel: keyof Rgb): number {
  let min = 255
  let max = 0

  for (const pixel of bucket.pixels) {
    min = Math.min(min, pixel[channel])
    max = Math.max(max, pixel[channel])
  }

  return max - min
}

function widestChannel(bucket: Bucket): keyof Rgb {
  let widest: keyof Rgb = 'r'
  let widestRange = -1

  for (const channel of CHANNELS) {
    const range = channelRange(bucket, channel)

    if (range > widestRange) {
      widest = channel
      widestRange = range
    }
  }

  return widest
}

function widestRange(bucket: Bucket): number {
  return Math.max(...CHANNELS.map(channel => channelRange(bucket, channel)))
}

function averageColor(bucket: Bucket): Rgb {
  let r = 0
  let g = 0
  let b = 0

  for (const pixel of bucket.pixels) {
    r += pixel.r
    g += pixel.g
    b += pixel.b
  }

  const count = bucket.pixels.length

  return {
    r: Math.round(r / count),
    g: Math.round(g / count),
    b: Math.round(b / count),
  }
}

/**
 * Extract a dominant palette from a list of opaque pixels using median cut.
 * The result is ordered by population, then by hex for stable ties.
 */
export function extractPalette(pixels: Rgb[], maxColors: number): PaletteSwatch[] {
  if (pixels.length === 0 || maxColors <= 0) {
    return []
  }

  const buckets: Bucket[] = [
    {
      pixels: [...pixels],
    },
  ]

  while (buckets.length < maxColors) {
    let splitIndex = -1
    let splitRange = 0

    for (let index = 0; index < buckets.length; index += 1) {
      const bucket = buckets[index]

      if (bucket.pixels.length < 2) {
        continue
      }

      const range = widestRange(bucket)

      if (range > splitRange) {
        splitRange = range
        splitIndex = index
      }
    }

    if (splitIndex === -1 || splitRange === 0) {
      break
    }

    const bucket = buckets[splitIndex]
    const channel = widestChannel(bucket)

    bucket.pixels.sort((left, right) => {
      const difference = left[channel] - right[channel]

      if (difference !== 0) {
        return difference
      }

      return left.r - right.r || left.g - right.g || left.b - right.b
    })

    const midpoint = Math.floor(bucket.pixels.length / 2)
    const left = bucket.pixels.slice(0, midpoint)
    const right = bucket.pixels.slice(midpoint)

    buckets.splice(
      splitIndex,
      1,
      { pixels: left },
      { pixels: right },
    )
  }

  return buckets
    .map((bucket) => {
      const rgb = averageColor(bucket)

      return {
        ...rgb,
        hex: rgbToHex(rgb),
        population: bucket.pixels.length,
      }
    })
    .sort((left, right) =>
      right.population - left.population || left.hex.localeCompare(right.hex),
    )
}

/** Read a downscaled, opaque pixel sample from an already loaded image. */
export function sampleImagePixels(
  image: HTMLImageElement,
  maxDimension = 200,
): Rgb[] {
  const naturalWidth = image.naturalWidth || image.width
  const naturalHeight = image.naturalHeight || image.height
  const longestSide = Math.max(naturalWidth, naturalHeight)

  if (longestSide === 0) {
    return []
  }

  const scale = Math.min(1, maxDimension / longestSide)
  const width = Math.max(1, Math.round(naturalWidth * scale))
  const height = Math.max(1, Math.round(naturalHeight * scale))
  const canvas = document.createElement('canvas')
  canvas.width = width
  canvas.height = height

  const context = canvas.getContext('2d', { willReadFrequently: true })

  if (!context) {
    return []
  }

  context.drawImage(image, 0, 0, width, height)
  const data = context.getImageData(0, 0, width, height).data
  const pixels: Rgb[] = []

  for (let index = 0; index < data.length; index += 4) {
    if (data[index + 3] < 128) {
      continue
    }

    pixels.push({
      r: data[index],
      g: data[index + 1],
      b: data[index + 2],
    })
  }

  return pixels
}
