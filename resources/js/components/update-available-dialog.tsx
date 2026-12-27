import { useRef } from "react"

import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogPopup,
  DialogTitle,
} from "@/components/ui/dialog"
import { Text } from "@/components/ui/text"

interface Props {
  open: boolean
  onDismiss: () => void
  onReload: () => void
  description?: string
  error?: string | null
}

export function UpdateAvailableDialog({
  open,
  onDismiss,
  onReload,
  description = "A new version is ready. Save your work before reloading.",
  error,
}: Props) {
  const later = useRef<HTMLButtonElement>(null)

  return (
    <Dialog open={open} onOpenChange={onDismiss}>
      <DialogPopup initialFocus={later} showCloseButton={false}>
        <DialogHeader>
          <DialogTitle>Update available</DialogTitle>
          <DialogDescription>{description}</DialogDescription>
          {error && (
            <Text role="alert" tone="destructive">
              {error}
            </Text>
          )}
        </DialogHeader>
        <DialogFooter>
          <Button ref={later} variant="outline" onClick={onDismiss}>
            Not now
          </Button>
          <Button onClick={onReload}>Reload now</Button>
        </DialogFooter>
      </DialogPopup>
    </Dialog>
  )
}
