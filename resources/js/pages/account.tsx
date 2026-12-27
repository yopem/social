import { Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import type { AccountProfile } from "@/components/user-menu"

import { Box } from "@/components/ui/box"
import { Heading } from "@/components/ui/heading"
import { HStack } from "@/components/ui/hstack"
import { Text } from "@/components/ui/text"
import { UserMenu } from "@/components/user-menu"
import { tokens } from "@/styles/tokens.stylex"

interface Props {
  account: { subject: string }
  profile: AccountProfile
}

export function Account({ account, profile }: Props) {
  return (
    <>
      <Head title="Account | Social">
        <meta name="robots" content="noindex" />
      </Head>
      <Box render={<main {...stylex.props(styles.page)} />}>
        <HStack>
          <Link href="/" {...stylex.props(styles.link)}>
            Social
          </Link>
          <UserMenu authEnabled identity={profile} />
        </HStack>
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
