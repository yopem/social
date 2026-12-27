declare const __PWA_ENABLED__: boolean

const listeners = new Set<() => void>()

let pendingUpdate: ServiceWorker | null = null

export function subscribeToServiceWorkerUpdate(listener: () => void) {
  listeners.add(listener)

  return () => {
    listeners.delete(listener)
  }
}

export function getServiceWorkerUpdate() {
  return pendingUpdate
}

export function dismissServiceWorkerUpdate() {
  setServiceWorkerUpdate(null)
}

export function applyServiceWorkerUpdate() {
  if (!pendingUpdate) return

  navigator.serviceWorker.addEventListener("controllerchange", reloadPage, {
    once: true,
  })
  pendingUpdate.postMessage({ type: "SKIP_WAITING" })
  dismissServiceWorkerUpdate()
}

function reloadPage() {
  window.location.reload()
}

function setServiceWorkerUpdate(worker: ServiceWorker | null) {
  pendingUpdate = worker

  for (const listener of listeners) listener()
}

export function registerServiceWorker() {
  if (!__PWA_ENABLED__ || typeof window === "undefined") return

  if (!("serviceWorker" in navigator)) return

  if (document.readyState === "complete") {
    void startServiceWorker()
  } else {
    window.addEventListener("load", () => void startServiceWorker(), {
      once: true,
    })
  }
}

async function startServiceWorker() {
  try {
    const registration = await navigator.serviceWorker.register("/sw.js", {
      scope: "/",
    })

    let offeredUpdate: ServiceWorker | null = null

    function offerUpdate() {
      const waiting = registration.waiting

      if (
        !waiting ||
        waiting === offeredUpdate ||
        !navigator.serviceWorker.controller
      )
        return

      offeredUpdate = waiting
      setServiceWorkerUpdate(waiting)
    }

    function watchInstallation() {
      registration.installing?.addEventListener("statechange", offerUpdate)
    }

    offerUpdate()
    watchInstallation()
    registration.addEventListener("updatefound", watchInstallation)
  } catch {
    console.warn("Offline support is not available.")
  }
}
