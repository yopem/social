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
