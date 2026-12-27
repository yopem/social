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

    function offerUpdate(worker: ServiceWorker | null) {
      if (
        !worker ||
        worker === offeredUpdate ||
        !navigator.serviceWorker.controller
      )
        return

      offeredUpdate = worker
      setServiceWorkerUpdate(worker)
    }

    function watchInstallation() {
      offerUpdate(registration.waiting)

      const worker = registration.installing

      if (!worker) return

      const onStateChange = () => {
        // The worker can report its new state before the registration does.
        if (worker.state === "installed") offerUpdate(worker)
      }

      worker.addEventListener("statechange", onStateChange)
      onStateChange()
    }

    watchInstallation()
    registration.addEventListener("updatefound", watchInstallation)
  } catch {
    console.warn("Offline support is not available.")
  }
}
