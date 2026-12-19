import { useSyncExternalStore } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { HStack } from "@/components/ui/hstack"
import { Text } from "@/components/ui/text"
import {
  analyticsChoice,
  analyticsEnabled,
  analyticsPrivacyUrl,
  setAnalyticsChoice,
  subscribeAnalytics,
} from "@/lib/analytics"

function serverChoice() {
  return "undecided" as const
}

function acceptAnalytics() {
  setAnalyticsChoice("accepted")
}

function rejectAnalytics() {
  setAnalyticsChoice("rejected")
}

export function AnalyticsConsent() {
  const choice = useSyncExternalStore(
    subscribeAnalytics,
    analyticsChoice,
    serverChoice,
  )

  if (!analyticsEnabled) return null

  return (
    <Box render={<aside />} aria-label="Analytics preferences">
      {choice === "undecided" ? (
        <>
          <Text>
            Allow optional analytics? We send welcome page views, not URLs or
            referrers. Read our <a href={analyticsPrivacyUrl}>privacy notice</a>
            .
          </Text>
          <HStack>
            <Button onClick={acceptAnalytics}>Allow analytics</Button>
            <Button variant="outline" onClick={rejectAnalytics}>
              Reject analytics
            </Button>
          </HStack>
        </>
      ) : choice === "accepted" ? (
        <Button variant="outline" onClick={rejectAnalytics}>
          Withdraw analytics consent
        </Button>
      ) : (
        <Button variant="outline" onClick={acceptAnalytics}>
          Allow analytics
        </Button>
      )}
    </Box>
  )
}
