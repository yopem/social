import { Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
import { Badge } from "@/components/ui/badge"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { tokens } from "@/styles/tokens.stylex"

const styles = stylex.create({
  text: { maxInlineSize: "50ch" },
  detail: { marginBlockStart: tokens["--spacing"] },
  actions: {
    display: "flex",
    flexWrap: "wrap",
    gap: `calc(${tokens["--spacing"]} * 4)`,
  },
})

const errorCopy = new Map([
  [
    401,
    {
      title: "Sign in required",
      detail: "Open Social to sign in and continue.",
    },
  ],
  [
    403,
    {
      title: "Access denied",
      detail:
        "You don't have permission to do this. Go to Social to see what you can access.",
    },
  ],
  [
    404,
    {
      title: "Page not found",
      detail: "This page may have moved, or the link may be incorrect.",
    },
  ],
  [
    429,
    {
      title: "Too many requests",
      detail: "Wait a moment before you try again.",
    },
  ],
])

const fallback = {
  title: "Something went wrong",
  detail: "Social couldn't open this page. Try again or go to Social.",
}

function retryPage() {
  window.location.reload()
}

export function ErrorPage({ error }: { error: { status: number } }) {
  const { status } = error
  const { title, detail } = errorCopy.get(status) ?? fallback
  const canRetry = status === 429 || status >= 500

  return (
    <StandalonePage titleId="page-heading">
      <Head title={`${title} · Social`}>
        <meta name="robots" content="noindex, nofollow" />
      </Head>
      <Stack>
        <Box>
          <Badge variant="secondary">Error {status}</Badge>
        </Box>
        <Box render={<div {...stylex.props(styles.text)} />}>
          <Heading
            id="page-heading"
            render={<h1 tabIndex={-1}>{title}</h1>}
            xstyle={standaloneStyles.title}
          />
          <Text tone="muted" size="small" xstyle={styles.detail}>
            {detail}
          </Text>
        </Box>
        <Box render={<div {...stylex.props(styles.actions)} />}>
          {canRetry && <Button onClick={retryPage}>Try again</Button>}
          <Button
            variant={canRetry ? "outline" : "default"}
            render={<Link href="/" />}
          >
            Go to Social
          </Button>
        </Box>
      </Stack>
    </StandalonePage>
  )
}

export { ErrorPage as default }
