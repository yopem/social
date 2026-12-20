import { useId, useState } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { useEventCallback } from "@/hooks/use-event-callback"

import { estimatedLimits, graphemeSegmenter } from "./text-metrics"

function countLabel(count: number, limit: number, unit: string) {
  const overflow = Math.max(0, count - limit)

  return `${count} / ${limit} ${unit}; ${overflow} over limit`
}

const segmenter = graphemeSegmenter()

const providers = [
  { name: "LinkedIn", limit: 3000, note: "One post." },
  { name: "Facebook", limit: 63206, note: "One feed post, Reel, or Story." },
  {
    name: "Instagram",
    limit: 2200,
    note: "Media required; one feed post, Reel, or Story.",
  },
  {
    name: "Threads",
    limit: estimatedLimits.threads.units,
    note: "Each entry is counted separately.",
  },
  { name: "Discord", limit: 2000, note: "One message." },
]

export function TextLimits({ body }: { body: string }) {
  const characters = Array.from(body).length
  const bytes = new TextEncoder().encode(body).length

  const graphemes = segmenter
    ? Array.from(segmenter.segment(body)).length
    : null

  return (
    <Stack>
      <Text>Text size: {bytes} UTF-8 bytes.</Text>
      <Box render={<ul />}>
        <Box render={<li />}>
          <strong>X:</strong>{" "}
          {countLabel(body.length, estimatedLimits.x.units, "UTF-16 units")}.
          Eligible tiers may allow{" "}
          {countLabel(body.length, 25000, "UTF-16 units")}. Account tier is not
          checked.
        </Box>
        <Box render={<li />}>
          <strong>Bluesky:</strong>{" "}
          {graphemes === null
            ? "Grapheme count unavailable in this browser"
            : countLabel(graphemes, estimatedLimits.bluesky.units, "graphemes")}
          ; {countLabel(bytes, estimatedLimits.bluesky.bytes, "UTF-8 bytes")}.
          Browser grapheme count is an estimate, not an authoritative provider
          check. Each entry is counted separately.
        </Box>
        {providers.map(({ name, limit, note }) => (
          <Box key={name} render={<li />}>
            <strong>{name}:</strong>{" "}
            {countLabel(characters, limit, "Unicode code points")}. {note}
          </Box>
        ))}
      </Box>
    </Stack>
  )
}

export function LiveTextLimits({ body }: { body: string }) {
  const [expanded, setExpanded] = useState(false)
  const panelId = useId()
  const toggle = useEventCallback(() => setExpanded((open) => !open))

  return (
    <Stack>
      <Box>
        <Button
          type="button"
          variant="outline"
          aria-expanded={expanded}
          aria-controls={panelId}
          onClick={toggle}
        >
          Live text limits
        </Button>
      </Box>
      <Box render={<div id={panelId} hidden={!expanded} />}>
        {expanded && (
          <Stack>
            <Text tone="muted">
              Estimates for the text you are editing. This does not check media,
              account access, or whether you can publish.
            </Text>
            <TextLimits body={body.trim()} />
          </Stack>
        )}
      </Box>
    </Stack>
  )
}
