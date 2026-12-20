import assert from "node:assert/strict"
import { test } from "node:test"

import { formatTime } from "./time-preference.ts"

await test("formats recurring times without changing their values", () => {
  assert.equal(formatTime("00:00", "24"), "00:00")
  assert.equal(formatTime("23:59", "24"), "23:59")
  assert.equal(formatTime("00:00", "12"), "12:00 AM")
  assert.equal(formatTime("12:00", "12"), "12:00 PM")
  assert.equal(formatTime("13:05", "12"), "1:05 PM")
  assert.equal(formatTime("23:59", "12"), "11:59 PM")
  assert.equal(formatTime("invalid", "12"), "invalid")
})
