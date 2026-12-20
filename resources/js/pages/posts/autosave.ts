interface Draft {
  id: string
  body: string
  revision: number
}

type Errors = Record<string, string>

type Status =
  | "idle"
  | "waiting"
  | "saving"
  | "saved"
  | "error"
  | "conflict"
  | "uncertain"

interface Snapshot {
  id: string | null
  body: string
  savedBody: string
  revision: number
  status: Status
  errors: Errors
}

export interface SaveRequest {
  id: string | null
  data: { body: string; revision?: number }
  success: (id: string | null) => boolean
  error: (errors: Errors) => void
  uncertain: () => void
}

export class DraftAutosave {
  private snapshot: Snapshot
  private timer: ReturnType<typeof setTimeout> | undefined
  private inFlight = false
  private disposed = false
  private listeners = new Set<() => void>()
  private send: (request: SaveRequest) => void
  private delay: number

  constructor(
    draft: Draft | null,
    send: (request: SaveRequest) => void,
    delay = 800,
  ) {
    this.send = send
    this.delay = delay
    this.snapshot = {
      id: draft?.id ?? null,
      body: draft?.body ?? "",
      savedBody: draft?.body.trim() ?? "",
      revision: draft?.revision ?? 0,
      status: "idle",
      errors: {},
    }
  }

  getSnapshot = () => this.snapshot

  subscribe = (listener: () => void) => {
    this.disposed = false
    this.listeners.add(listener)

    return () => {
      this.listeners.delete(listener)

      if (this.listeners.size === 0) this.dispose()
    }
  }

  private update(patch: Partial<Snapshot>) {
    this.snapshot = { ...this.snapshot, ...patch }

    for (const listener of this.listeners) listener()
  }

  change(body: string) {
    clearTimeout(this.timer)

    const blocked =
      this.snapshot.status === "conflict" ||
      this.snapshot.status === "uncertain"

    if (blocked) this.update({ body })
    else
      this.update({
        body,
        status: this.inFlight ? "saving" : "waiting",
        errors: {},
      })

    if (!blocked) this.timer = setTimeout(() => this.save(), this.delay)
  }

  save() {
    clearTimeout(this.timer)
    const { body, savedBody, id, revision, status } = this.snapshot
    const text = body.trim()

    if (
      this.disposed ||
      this.inFlight ||
      status === "conflict" ||
      status === "uncertain" ||
      status === "error"
    )
      return

    if (!text || text === savedBody) {
      this.update({ status: text === savedBody ? "saved" : "idle" })

      return
    }

    this.inFlight = true
    this.update({ status: "saving", errors: {} })
    const data = id ? { body: text, revision } : { body: text }
    this.send({
      id,
      data,
      success: (createdId) => {
        if (this.disposed || !this.inFlight) return false

        if (!id && !createdId) {
          this.inFlight = false
          this.update({ status: "uncertain" })

          return false
        }

        this.inFlight = false
        this.update({
          id: id ?? createdId,
          revision: id ? revision + 1 : 1,
          savedBody: text,
          status: "saved",
        })

        if (this.snapshot.body.trim() === text) return true
        this.save()

        return false
      },
      error: (errors) => {
        if (this.disposed || !this.inFlight) return
        this.inFlight = false
        this.update({ errors, status: errors.revision ? "conflict" : "error" })
      },
      uncertain: () => {
        if (this.disposed || !this.inFlight) return
        this.inFlight = false
        this.update({ status: "uncertain" })
      },
    })
  }

  acceptRevision(revision: number, body?: string) {
    if (this.snapshot.status !== "conflict") return
    this.update({
      revision,
      savedBody: body?.trim() ?? this.snapshot.savedBody,
      status: "idle",
      errors: {},
    })
  }

  dispose() {
    clearTimeout(this.timer)
    this.disposed = true
  }
}
