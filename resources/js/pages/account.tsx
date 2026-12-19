import { Form, Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { Text } from "@/components/ui/text"
import { tokens } from "@/styles/tokens.stylex"

interface Props {
  account: { subject: string }
}

export function Account({ account }: Props) {
  return (
    <>
      <Head title="Account | Social">
        <meta name="robots" content="noindex" />
      </Head>
      <Box render={<main {...stylex.props(styles.page)} />}>
        <Link href="/" {...stylex.props(styles.link)}>
          Social
        </Link>
        <Heading
          render={
            <h1 id="page-heading" tabIndex={-1}>
              Account
            </h1>
          }
        />
        <Link href="/workspaces" {...stylex.props(styles.link)}>
          Workspaces
        </Link>
        <Text>Signed in with Accounts.</Text>
        <Text tone="muted">Account ID: {account.subject}</Text>
        <Form action="/auth/logout" method="post" disableWhileProcessing>
          {({ processing }) => (
            <Button type="submit" disabled={processing} loading={processing}>
              Sign out
            </Button>
          )}
        </Form>
      </Box>
    </>
  )
}

export { Account as default }

const styles = stylex.create({
  page: {
    display: "grid",
    gap: "1rem",
    marginInline: "auto",
    maxInlineSize: "40rem",
    padding: "1.5rem",
  },
  link: {
    color: tokens["--foreground"],
    justifySelf: "start",
    textDecorationLine: "underline",
  },
})
