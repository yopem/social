import { Head } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Heading } from "@/components/ui/heading"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"

export function Preview({ body }: { body: string }) {
  return (
    <>
      <Head title="Post preview | Social">
        <meta name="robots" content="noindex, nofollow" />
        <meta name="referrer" content="no-referrer" />
      </Head>
      <StandalonePage titleId="page-heading">
        <Stack>
          <Heading
            render={
              <h1 id="page-heading" tabIndex={-1}>
                Post preview
              </h1>
            }
            xstyle={standaloneStyles.title}
          />
          <Text tone="muted">Read-only draft</Text>
          <Box render={<p {...stylex.props(styles.body)} />}>{body}</Box>
        </Stack>
      </StandalonePage>
    </>
  )
}

export { Preview as default }

const styles = stylex.create({
  body: { whiteSpace: "pre-wrap", overflowWrap: "anywhere" },
})
