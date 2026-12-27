import { createInertiaApp, router } from "@inertiajs/react"
import "/resources/css/app.css"
import "@fontsource-variable/geist"
import "@fontsource-variable/geist-mono"

import { development } from "@/lib/env"

import { ServiceWorkerUpdateDialog } from "./components/service-worker-update-dialog"
import { registerAnalytics } from "./lib/analytics"
import { registerServiceWorker } from "./lib/register-service-worker"
import { ThemeProvider } from "./themes/theme-provider"

registerAnalytics()

void createInertiaApp({
  serverHead: true,
  withApp: (app) => (
    <ThemeProvider storageKey="social-theme">
      {app}
      <ServiceWorkerUpdateDialog />
    </ThemeProvider>
  ),
  progress: {
    color: "#2563eb",
  },
})

registerServiceWorker()

if (typeof window !== "undefined") {
  let pathname = window.location.pathname
  router.on("navigate", () => {
    if (window.location.pathname === pathname) return
    pathname = window.location.pathname
    const heading = document.getElementById("page-heading")
    heading?.focus()

    const announcement = document.getElementById("page-announcement")

    if (announcement && heading?.textContent) {
      announcement.textContent = `Page: ${heading.textContent.trim()}`
    }
  })
}

if (development && typeof document !== "undefined") {
  document.addEventListener("laravel:restarted", (event) => {
    event.preventDefault()
    router.reload()
  })
}
