import { Form, Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { tokens } from "@/styles/tokens.stylex"

interface Props {
  workspaceId: string
  postId: string
  shares: { id: string; url: string }[]
}

export function Shares({ workspaceId, postId, shares }: Props) {
  const posts = `/workspaces/${encodeURIComponent(workspaceId)}/posts`
  const action = `${posts}/${encodeURIComponent(postId)}/shares`

  return (
    <>
      <Head title="Preview links | Social">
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
                Preview links
              </h1>
            }
            xstyle={standaloneStyles.title}
          />
          <Text tone="muted">
            Anyone with a link can read this draft and see your saved changes.
            Revoke a link to stop access through it.
          </Text>
          <Form action={action} method="post" disableWhileProcessing>
            {({ processing, errors }) => (
              <>
                <Button
                  type="submit"
                  disabled={processing}
                  loading={processing}
                >
                  Create preview link
                </Button>
                {Object.values(errors).map((error) => (
                  <Text key={error} role="alert">
                    {error}
                  </Text>
                ))}
              </>
            )}
          </Form>
          <output>
            {shares.length === 0
              ? "No active links."
              : `Active links: ${shares.length}`}
          </output>
          {shares.map(({ id, url }) => (
            <Box key={id} render={<div {...stylex.props(styles.row)} />}>
              <a
                href={url}
                target="_blank"
                rel="noreferrer"
                {...stylex.props(styles.link)}
              >
                {url}
              </a>
              <Form
                action={`${action}/${encodeURIComponent(id)}`}
                method="delete"
                disableWhileProcessing
              >
                {({ processing }) => (
                  <Button
                    type="submit"
                    variant="outline"
                    aria-label={`Revoke link ${id}`}
                    disabled={processing}
                    loading={processing}
                  >
                    Revoke
                  </Button>
                )}
              </Form>
            </Box>
          ))}
        </Stack>
      </StandalonePage>
    </>
  )
}

export { Shares as default }

const styles = stylex.create({
  row: {
    display: "flex",
    flexWrap: "wrap",
    alignItems: "center",
    justifyContent: "space-between",
    gap: "1rem",
    borderTop: `1px solid ${tokens["--border"]}`,
    paddingBlockStart: "1rem",
  },
  link: {
    color: tokens["--foreground"],
    overflowWrap: "anywhere",
    textDecorationLine: "underline",
  },
})
