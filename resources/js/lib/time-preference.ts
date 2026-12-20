import { useSyncExternalStore } from "react"

export type TimeFormat = "12" | "24"

const storageKey = "social-time-format"

const changeEvent = "social-time-format-change"

let unavailablePreference: TimeFormat | null = null

function getTimeFormat(): TimeFormat {
  if (unavailablePreference !== null) return unavailablePreference

  try {
    return localStorage.getItem(storageKey) === "12" ? "12" : "24"
  } catch {
    return "24"
  }
}

function getServerTimeFormat(): TimeFormat {
  return "24"
}

function subscribe(callback: () => void) {
  function onStorage(event: StorageEvent) {
    if (event.key === storageKey || event.key === null) {
      unavailablePreference = null
      callback()
    }
  }

  window.addEventListener("storage", onStorage)
  window.addEventListener(changeEvent, callback)

  return () => {
    window.removeEventListener("storage", onStorage)
    window.removeEventListener(changeEvent, callback)
  }
}

export function useTimeFormat() {
  return useSyncExternalStore(subscribe, getTimeFormat, getServerTimeFormat)
}

export function setTimeFormat(format: TimeFormat) {
  try {
    localStorage.setItem(storageKey, format)
    unavailablePreference = null
  } catch {
    unavailablePreference = format
  }

  window.dispatchEvent(new Event(changeEvent))
}

export function formatTime(time: string, format: TimeFormat) {
  if (format === "24") return time

  const match = /^(\d{2}):(\d{2})$/.exec(time)

  if (!match) return time

  const hour = Number(match[1])

  const minute = Number(match[2])

  if (hour > 23 || minute > 59) return time

  return `${hour % 12 || 12}:${match[2]} ${hour < 12 ? "AM" : "PM"}`
}
