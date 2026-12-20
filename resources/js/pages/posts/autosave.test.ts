import assert from "node:assert/strict"
import { test } from "node:test"

import type { SaveRequest } from "./autosave.ts"

import { DraftAutosave } from "./autosave.ts"

function sent(requests: SaveRequest[], index: number) {
  const request = requests[index]
  assert.ok(request)

  return request
}

await test("serializes create and pending edits with server revisions", () => {
  const requests: SaveRequest[] = []

  const draft = new DraftAutosave(null, (request) => requests.push(request))

  draft.change("first")
  draft.save()
  draft.change("second")
  draft.save()
  assert.equal(requests.length, 1)
  sent(requests, 0).success("server-id")
  assert.equal(requests.length, 2)
  assert.deepEqual(sent(requests, 1).data, { body: "second", revision: 1 })
  sent(requests, 1).success(null)
  draft.change("third")
  draft.save()
  assert.deepEqual(sent(requests, 2).data, { body: "third", revision: 2 })
  draft.dispose()
})

await test("does not retry an uncertain create", () => {
  const requests: SaveRequest[] = []

  const draft = new DraftAutosave(null, (request) => requests.push(request))

  draft.change("text")
  draft.save()
  sent(requests, 0).uncertain()
  draft.change("new text")
  draft.save()
  assert.equal(requests.length, 1)
  draft.dispose()
})

await test("does not save whitespace or trimmed unchanged text", () => {
  const requests: SaveRequest[] = []

  const draft = new DraftAutosave(
    { id: "post", body: "text", revision: 1 },
    (request) => requests.push(request),
  )

  draft.change(" text ")
  draft.save()
  draft.change("  ")
  draft.save()
  assert.equal(requests.length, 0)
  draft.dispose()
})

await test("blocks a conflict until the latest revision is accepted", () => {
  const requests: SaveRequest[] = []

  const draft = new DraftAutosave(
    { id: "post", body: "old", revision: 1 },
    (request) => requests.push(request),
  )

  draft.change("mine")
  draft.save()
  sent(requests, 0).error({ revision: "conflict" })
  draft.save()
  assert.equal(requests.length, 1)
  draft.acceptRevision(3)
  draft.save()
  assert.deepEqual(sent(requests, 1).data, { body: "mine", revision: 3 })
  draft.dispose()
})

await test("uncertain update blocks later writes", () => {
  const requests: SaveRequest[] = []

  const draft = new DraftAutosave(
    { id: "post", body: "old", revision: 1 },
    (request) => requests.push(request),
  )

  draft.change("mine")
  draft.save()
  sent(requests, 0).uncertain()
  draft.change("more")
  draft.save()
  assert.equal(requests.length, 1)
  draft.dispose()
})

await test("disposal cancels scheduled saves", async () => {
  const requests: SaveRequest[] = []

  const draft = new DraftAutosave(null, (request) => requests.push(request), 10)

  draft.change("text")
  draft.dispose()
  await new Promise((resolve) => setTimeout(resolve, 30))
  assert.equal(requests.length, 0)
})

await test("debounces edits and sends the latest body", async () => {
  const requests: SaveRequest[] = []

  const draft = new DraftAutosave(null, (request) => requests.push(request), 10)

  draft.change("first")
  draft.change("latest")
  await new Promise((resolve) => setTimeout(resolve, 30))
  assert.equal(requests.length, 1)
  assert.deepEqual(sent(requests, 0).data, { body: "latest" })
  draft.dispose()
})
