import type { SplitTarget } from "./text-metrics.ts"

import { estimatedLimits, graphemeSegmenter } from "./text-metrics.ts"

export const followUpLimit = 24

export const followUpByteLimit = 10000

const encoder = new TextEncoder()

export function followUpBytes(text: string) {
  return encoder.encode(text).length
}

export function splitFollowUps(
  text: string,
  available: number,
  target?: SplitTarget,
) {
  if (text.length > followUpLimit * followUpByteLimit) {
    return { error: "Paste a smaller batch of follow-ups." }
  }

  const paragraphs = text
    .replaceAll(/\r\n?/g, "\n")
    .split(/\n(?:[^\S\n]*\n)+/)
    .map((reply) => reply.trim())
    .filter(Boolean)

  if (paragraphs.length === 0) return { error: "Paste at least one follow-up." }

  const segmenter = target ? graphemeSegmenter() : null

  if (target && !segmenter) {
    return { error: "Grapheme splitting is not supported in this browser." }
  }

  const replies: string[] = []

  for (const paragraph of paragraphs) {
    if (paragraph.includes("\0")) {
      return {
        error: `Follow-up ${replies.length + 1} contains an invalid character.`,
      }
    }

    if (!target || !segmenter) {
      replies.push(paragraph)
    } else {
      const graphemes = Array.from(
        segmenter.segment(paragraph),
        ({ segment }) => segment,
      )

      let start = 0

      while (start < graphemes.length) {
        let end = start
        let units = 0
        let bytes = 0
        let whitespaceEnd = start
        let hasContent = false

        while (end < graphemes.length) {
          const grapheme = graphemes[end]

          const nextUnits =
            units +
            (target === "x"
              ? grapheme.length
              : target === "threads"
                ? Array.from(grapheme).length
                : 1)

          const nextBytes = bytes + followUpBytes(grapheme)

          const byteLimit =
            target === "bluesky"
              ? estimatedLimits.bluesky.bytes
              : followUpByteLimit

          if (
            nextUnits > estimatedLimits[target].units ||
            nextBytes > byteLimit
          )
            break
          units = nextUnits
          bytes = nextBytes
          end++

          if (/\S/u.test(grapheme)) hasContent = true
          else if (hasContent) whitespaceEnd = end
        }

        if (end === start) {
          return { error: "A grapheme exceeds the selected target limit." }
        }

        if (end < graphemes.length && whitespaceEnd > start) end = whitespaceEnd
        const reply = graphemes.slice(start, end).join("")

        if (!reply.trim())
          return { error: "A split would create an empty follow-up." }
        replies.push(reply)
        start = end

        if (replies.length > Math.min(available, followUpLimit)) {
          return {
            error: "This batch exceeds the number of follow-ups you can add.",
          }
        }
      }
    }
  }

  if (replies.length > Math.min(available, followUpLimit)) {
    return { error: "This batch exceeds the number of follow-ups you can add." }
  }

  for (const [index, reply] of replies.entries()) {
    if (followUpBytes(reply) > followUpByteLimit) {
      return { error: `Follow-up ${index + 1} exceeds 10,000 UTF-8 bytes.` }
    }
  }

  return { replies }
}
