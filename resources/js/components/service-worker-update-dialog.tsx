import { useSyncExternalStore } from "react"

import { UpdateAvailableDialog } from "@/components/update-available-dialog"
import {
  applyServiceWorkerUpdate,
  dismissServiceWorkerUpdate,
  getServiceWorkerUpdate,
  subscribeToServiceWorkerUpdate,
} from "@/lib/register-service-worker"

function getServerSnapshot() {
  return null
}

export function ServiceWorkerUpdateDialog() {
  const update = useSyncExternalStore(
    subscribeToServiceWorkerUpdate,
    getServiceWorkerUpdate,
    getServerSnapshot,
  )

  return (
    <UpdateAvailableDialog
      open={update !== null}
      onDismiss={dismissServiceWorkerUpdate}
      onReload={applyServiceWorkerUpdate}
    />
  )
}
