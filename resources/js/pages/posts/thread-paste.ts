export const followUpLimit = 24

export const followUpByteLimit = 10000

const encoder = new TextEncoder()

export function followUpBytes(text: string) {
  return encoder.encode(text).length
}

export function splitFollowUps(text: string, available: number) {
  const replies = text
    .replaceAll(/\r\n?/g, "\n")
    .split(/\n(?:[^\S\n]*\n)+/)
    .map((reply) => reply.trim())
    .filter(Boolean)

  if (replies.length === 0) return { error: "Paste at least one follow-up." }

  if (replies.length > available) {
    return { error: "This batch exceeds the number of follow-ups you can add." }
  }

  for (const [index, reply] of replies.entries()) {
    if (reply.includes("\0")) {
      return { error: `Follow-up ${index + 1} contains an invalid character.` }
    }

    if (followUpBytes(reply) > followUpByteLimit) {
      return { error: `Follow-up ${index + 1} exceeds 10,000 UTF-8 bytes.` }
    }
  }

  return { replies }
}
