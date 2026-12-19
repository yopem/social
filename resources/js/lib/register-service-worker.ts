declare const __PWA_ENABLED__: boolean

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

    function offerUpdate() {
      const waiting = registration.waiting

      if (!waiting || !navigator.serviceWorker.controller) return

      if (!window.confirm("A new version is ready. Reload now?")) return

      navigator.serviceWorker.addEventListener(
        "controllerchange",
        () => window.location.reload(),
        { once: true },
      )
      waiting.postMessage({ type: "SKIP_WAITING" })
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
