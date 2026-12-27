import { useRef, useSyncExternalStore } from "react"

import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogPopup,
  DialogTitle,
} from "@/components/ui/dialog"
import {
  applyServiceWorkerUpdate,
  dismissServiceWorkerUpdate,
  getServiceWorkerUpdate,
  subscribeToServiceWorkerUpdate,
} from "@/lib/register-service-worker"

function getServerSnapshot() {
  return null
}

function closeDialog(open: boolean) {
  if (!open) dismissServiceWorkerUpdate()
}

export function ServiceWorkerUpdateDialog() {
  const update = useSyncExternalStore(
    subscribeToServiceWorkerUpdate,
    getServiceWorkerUpdate,
    getServerSnapshot,
  )

  const laterButton = useRef<HTMLButtonElement>(null)

  return (
    <Dialog open={update !== null} onOpenChange={closeDialog}>
      <DialogPopup initialFocus={laterButton} showCloseButton={false}>
        <DialogHeader>
          <DialogTitle>Update available</DialogTitle>
          <DialogDescription>
            A new version is ready. Save your work before reloading.
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button
            ref={laterButton}
            variant="outline"
            onClick={dismissServiceWorkerUpdate}
          >
            Not now
          </Button>
          <Button onClick={applyServiceWorkerUpdate}>Reload now</Button>
        </DialogFooter>
      </DialogPopup>
    </Dialog>
  )
}
