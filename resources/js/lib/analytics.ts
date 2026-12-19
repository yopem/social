import { router } from "@inertiajs/react"

declare const __ANALYTICS_CONFIG__: {
  enabled: string
  privacyUrl: string
  gaId: string
  umamiId: string
  umamiScript: string
}

type Screen = "welcome"

type Choice = "accepted" | "rejected" | "undecided"

const choiceKey = "social-analytics-consent"

const listeners = new Set<() => void>()

const requests = new Set<AbortController>()

let previousPath: string | undefined

let currentScreen: Screen | undefined

let storageFailed = false

function privacyUrl() {
  try {
    const url = new URL(__ANALYTICS_CONFIG__.privacyUrl)

    return url.protocol === "https:" && !url.username && !url.password
      ? url.href
      : undefined
  } catch {
    return undefined
  }
}

export const analyticsPrivacyUrl = privacyUrl()

export const analyticsEnabled =
  __ANALYTICS_CONFIG__.enabled === "true" &&
  Boolean(analyticsPrivacyUrl) &&
  (/^G-[A-Z0-9]+$/.test(__ANALYTICS_CONFIG__.gaId) ||
    (__ANALYTICS_CONFIG__.umamiScript === "https://cloud.umami.is/script.js" &&
      /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(
        __ANALYTICS_CONFIG__.umamiId,
      )))

export function analyticsChoice(): Choice {
  if (storageFailed) return "undecided"

  try {
    const choice = localStorage.getItem(choiceKey)

    return choice === "accepted" || choice === "rejected" ? choice : "undecided"
  } catch {
    return "undecided"
  }
}

export function subscribeAnalytics(listener: () => void) {
  listeners.add(listener)
  window.addEventListener("storage", listener)

  return () => {
    listeners.delete(listener)
    window.removeEventListener("storage", listener)
  }
}

export function setAnalyticsChoice(choice: "accepted" | "rejected") {
  try {
    localStorage.setItem(choiceKey, choice)
    storageFailed = false
  } catch {
    storageFailed = true
  }

  if (choice === "rejected" || storageFailed) {
    for (const request of requests) request.abort()
  }

  for (const listener of listeners) listener()

  if (choice === "accepted" && currentScreen) {
    sendEvent("page_view", currentScreen)
  }
}

function sendEvent(event: "page_view", screen?: Screen) {
  if (!analyticsEnabled || analyticsChoice() !== "accepted") return

  const cookie = document.cookie
    .split("; ")
    .find((part) => part.startsWith("XSRF-TOKEN="))

  if (!cookie) return
  let token: string

  try {
    token = decodeURIComponent(cookie.slice("XSRF-TOKEN=".length))
  } catch {
    return
  }

  const request = new AbortController()

  requests.add(request)
  void fetch("/analytics/events", {
    method: "POST",
    credentials: "same-origin",
    referrerPolicy: "no-referrer",
    signal: request.signal,
    headers: {
      Accept: "application/json",
      "Content-Type": "application/json",
      "X-XSRF-TOKEN": token,
    },
    body: JSON.stringify(screen ? { event, screen } : { event }),
  })
    .catch(() => undefined)
    .finally(() => requests.delete(request))
}

function trackPage(url: string, component: string) {
  if (component !== "welcome") {
    previousPath = undefined
    currentScreen = undefined

    return
  }

  const path = new URL(url, window.location.origin).pathname

  if (path === previousPath) return
  previousPath = path
  currentScreen = path === "/" ? "welcome" : undefined

  if (currentScreen) sendEvent("page_view", currentScreen)
}

export function registerAnalytics() {
  if (!analyticsEnabled || typeof window === "undefined") return
  window.addEventListener("storage", (event) => {
    if (event.key === choiceKey && event.newValue !== "accepted") {
      for (const request of requests) request.abort()
    }
  })
  router.on("navigate", (event) => {
    const { url, component } = event.detail.page

    trackPage(url, component)
  })
}
