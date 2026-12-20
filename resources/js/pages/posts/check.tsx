import { Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Heading } from "@/components/ui/heading"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { tokens } from "@/styles/tokens.stylex"

import { TextLimits } from "./text-limits"

interface Props {
  workspaceId: string
  entries: string[]
}

export function PostCheck({ workspaceId, entries }: Props) {
  const posts = `/workspaces/${encodeURIComponent(workspaceId)}/posts`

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
            publishable or that any account is connected. Each saved entry is
            checked independently. This check does not split text or check
            media, account eligibility, permissions, or provider-specific
            counting rules.
          </Text>
          {Object.entries(entries).map(([position, body]) => (
            <EntryCheck key={position} body={body} index={Number(position)} />
          ))}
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

export function EntryCheck({ body, index }: { body: string; index: number }) {
  return (
    <Box render={<section />}>
      <Stack>
        <Heading
          render={<h2>{index === 0 ? "First entry" : `Follow-up ${index}`}</h2>}
        />
        <TextLimits body={body} />
      </Stack>
    </Box>
  )
}

export { PostCheck as default }

const styles = stylex.create({
  link: {
    color: tokens["--foreground"],
    textDecorationLine: "underline",
  },
})
