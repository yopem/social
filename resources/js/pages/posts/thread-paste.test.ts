import assert from "node:assert/strict"
import test from "node:test"

import { splitFollowUps } from "./thread-paste.ts"

await test("splits pasted paragraphs and keeps single line breaks in order", () => {
  assert.deepEqual(
    splitFollowUps("\r\n First\r\nnext line \r\n\t\r\n\r\nSecond\rThird\n", 2),
    {
      replies: ["First\nnext line", "Second\nThird"],
    },
  )
})

await test("rejects empty text and a batch exceeding remaining space", () => {
  assert.deepEqual(splitFollowUps(" \n\t", 2), {
    error: "Paste at least one follow-up.",
  })
  assert.deepEqual(splitFollowUps("First\n\nSecond", 1), {
    error: "This batch exceeds the number of follow-ups you can add.",
  })
  assert.deepEqual(splitFollowUps("First", 0), {
    error: "This batch exceeds the number of follow-ups you can add.",
  })
})

await test("checks UTF-8 byte length and rejects NUL without returning a partial batch", () => {
  const limit = "😀".repeat(2500)

  assert.deepEqual(splitFollowUps(limit, 1), { replies: [limit] })
  assert.deepEqual(splitFollowUps(`First\n\n${limit}a`, 2), {
    error: "Follow-up 2 exceeds 10,000 UTF-8 bytes.",
  })
  assert.deepEqual(splitFollowUps("First\n\nSecond\0", 2), {
    error: "Follow-up 2 contains an invalid character.",
  })
})

await test("rejects a paste larger than a full thread before splitting", () => {
  assert.deepEqual(splitFollowUps("a".repeat(240001), 24, "bluesky"), {
    error: "Paste a smaller batch of follow-ups.",
  })
})

await test("default paste keeps long paragraphs intact", () => {
  const text = "a".repeat(501)
  assert.deepEqual(splitFollowUps(text, 1), { replies: [text] })
})

await test("splits at each estimated target boundary", () => {
  for (const [target, limit] of [
    ["x", 280],
    ["bluesky", 300],
    ["threads", 500],
  ] as const) {
    const text = "a".repeat(limit)
    assert.deepEqual(splitFollowUps(text, 2, target), { replies: [text] })
    assert.deepEqual(splitFollowUps(`${text}b`, 2, target), {
      replies: [text, "b"],
    })
  }
})

await test("preserves paragraph order and whitespace when splitting", () => {
  const first = `${"a".repeat(275)} word next`
  const second = "second\nline"
  const result = splitFollowUps(`${first}\n\n${second}`, 3, "x")
  assert.deepEqual(result, {
    replies: [`${"a".repeat(275)} `, "word next", second],
  })
})

await test("splits only on grapheme boundaries and uses target metrics", () => {
  const emoji = "👩‍👩‍👧‍👦"
  assert.deepEqual(splitFollowUps(`${"a".repeat(279)}${emoji}`, 2, "x"), {
    replies: ["a".repeat(279), emoji],
  })
  const combining = "e\u0301"
  assert.deepEqual(splitFollowUps(combining.repeat(301), 2, "bluesky"), {
    replies: [combining.repeat(300), combining],
  })
  assert.deepEqual(splitFollowUps(`${"😀".repeat(250)}a`, 2, "threads"), {
    replies: [`${"😀".repeat(250)}a`],
  })
})

await test("enforces Bluesky byte cap and rejects unfit graphemes", () => {
  const grapheme = `a${"\u0301".repeat(500)}`
  assert.deepEqual(splitFollowUps(grapheme.repeat(4), 2, "bluesky"), {
    replies: [grapheme.repeat(2), grapheme.repeat(2)],
  })
  assert.deepEqual(splitFollowUps(`a${"\u0301".repeat(5000)}`, 2, "bluesky"), {
    error: "A grapheme exceeds the selected target limit.",
  })
})

await test("rejects a whole selected-target batch when any entry is invalid or exceeds space", () => {
  assert.deepEqual(splitFollowUps(`${"a".repeat(281)}`, 1, "x"), {
    error: "This batch exceeds the number of follow-ups you can add.",
  })
  assert.deepEqual(splitFollowUps("First\n\nSecond\0", 24, "threads"), {
    error: "Follow-up 2 contains an invalid character.",
  })
  assert.deepEqual(splitFollowUps("a\n\n".repeat(24) + "b", 24, "x"), {
    error: "This batch exceeds the number of follow-ups you can add.",
  })
})

await test("rejects a split that would create a blank follow-up", () => {
  assert.deepEqual(splitFollowUps(`a${" ".repeat(600)}b`, 24, "x"), {
    error: "A split would create an empty follow-up.",
  })
})

await test("selected targets report unsupported when grapheme segmentation is unavailable", () => {
  const descriptor = Object.getOwnPropertyDescriptor(Intl, "Segmenter")

  try {
    Object.defineProperty(Intl, "Segmenter", {
      value: undefined,
      configurable: true,
    })
    assert.deepEqual(splitFollowUps("hello", 1, "x"), {
      error: "Grapheme splitting is not supported in this browser.",
    })
    assert.deepEqual(splitFollowUps("hello", 1), { replies: ["hello"] })
  } finally {
    if (descriptor) Object.defineProperty(Intl, "Segmenter", descriptor)
  }
})
