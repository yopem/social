export const estimatedLimits = {
  x: { units: 280 },
  bluesky: { units: 300, bytes: 3000 },
  threads: { units: 500 },
} as const

export type SplitTarget = keyof typeof estimatedLimits

const segmenter = Intl.Segmenter
  ? new Intl.Segmenter(undefined, { granularity: "grapheme" })
  : null

export function graphemeSegmenter() {
  return Intl.Segmenter ? segmenter : null
}
