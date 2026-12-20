import { Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Heading } from "@/components/ui/heading"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { tokens } from "@/styles/tokens.stylex"

interface Props {
  workspaceId: string
  body: string
}

function countLabel(count: number, limit: number, unit: string) {
  const overflow = Math.max(0, count - limit)

  return `${count} / ${limit} ${unit}; ${overflow} over limit`
}

const segmenter =
  "Segmenter" in Intl
    ? new Intl.Segmenter(undefined, { granularity: "grapheme" })
    : null

export function PostCheck({ workspaceId, body }: Props) {
  const posts = `/workspaces/${encodeURIComponent(workspaceId)}/posts`
  const characters = Array.from(body).length
  const bytes = new TextEncoder().encode(body).length

  const graphemes = segmenter
    ? Array.from(segmenter.segment(body)).length
    : null

  const providers = [
    { name: "LinkedIn", limit: 3000, note: "One post; no splitting." },
    { name: "Facebook", limit: 63206, note: "One feed post, Reel, or Story." },
    {
      name: "Instagram",
      limit: 2200,
      note: "Media required; one feed post, Reel, or Story.",
    },
    { name: "Threads", limit: 500, note: "Threads can use separate sections." },
    {
      name: "Discord",
      limit: 2000,
      note: "Long text can be split into messages.",
    },
  ]

  return (
    <>
      <Head title="Text compatibility | Social">
        <meta name="robots" content="noindex" />
      </Head>
      <StandalonePage
        titleId="page-heading"
        actions={
          <Link href={posts} {...stylex.props(styles.link)}>
            Back to posts
          </Link>
        }
      >
        <Stack>
          <Heading
            render={
              <h1 id="page-heading" tabIndex={-1}>
                Text compatibility
              </h1>
            }
            xstyle={standaloneStyles.title}
          />
          <Text tone="muted">
            Preliminary text check only. This does not confirm that a post is
            publishable or that any account is connected. Limits apply to each
            published section; this check does not split text or check media,
            account eligibility, permissions, or provider-specific counting
            rules.
          </Text>
          <Text>Saved draft: {bytes} UTF-8 bytes.</Text>
          <Box render={<ul />}>
            <Box render={<li />}>
              <strong>X:</strong> {countLabel(body.length, 280, "UTF-16 units")}
              . Eligible tiers may allow{" "}
              {countLabel(body.length, 25000, "UTF-16 units")}. Threads can use
              separate sections. Account tier is not checked.
            </Box>
            <Box render={<li />}>
              <strong>Bluesky:</strong>{" "}
              {graphemes === null
                ? "Grapheme count unavailable in this browser"
                : countLabel(graphemes, 300, "graphemes")}
              ; {countLabel(bytes, 3000, "UTF-8 bytes")}. Browser grapheme count
              is an estimate, not an authoritative provider check. Threads can
              use separate sections.
            </Box>
            {providers.map(({ name, limit, note }) => (
              <Box key={name} render={<li />}>
                <strong>{name}:</strong>{" "}
                {countLabel(characters, limit, "Unicode code points")}. {note}
              </Box>
            ))}
          </Box>
          <Text tone="muted">
            Character counts use Unicode code points for the other providers.
            Provider counting and format rules may differ. Stories may have
            different caption rules.
          </Text>
        </Stack>
      </StandalonePage>
    </>
  )
}

export { PostCheck as default }

const styles = stylex.create({
  link: {
    color: tokens["--foreground"],
    textDecorationLine: "underline",
  },
})
