import { Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { BrandLogo } from "@/components/brand-logo"
import { Box } from "@/components/ui/box"
import { Heading } from "@/components/ui/heading"
import { HStack } from "@/components/ui/hstack"
import { Text } from "@/components/ui/text"
import { UserMenu } from "@/components/user-menu"
import { tokens } from "@/styles/tokens.stylex"
import { AnalyticsConsent } from "@/welcome/analytics-consent"
import { RustArtwork } from "@/welcome/artwork"

interface Props {
  canonicalUrl: string
  laravelVersion: string
  signInEnabled: boolean
  socialImageUrl: string
}

const description =
  "Social is a self-hosted web application built with Laravel for Rust."

export function Welcome({
  canonicalUrl,
  laravelVersion,
  signInEnabled,
  socialImageUrl,
}: Props) {
  return (
    <>
      <Head title="Social">
        <meta name="description" content={description} />
        <link rel="canonical" href={canonicalUrl} />
        <meta property="og:type" content="website" />
        <meta property="og:title" content="Social" />
        <meta property="og:description" content={description} />
        <meta property="og:url" content={canonicalUrl} />
        <meta property="og:image" content={socialImageUrl} />
        <meta name="twitter:card" content="summary_large_image" />
        <meta name="twitter:title" content="Social" />
        <meta name="twitter:description" content={description} />
        <meta name="twitter:image" content={socialImageUrl} />
      </Head>
      <Box render={<main {...stylex.props(styles.page)} />}>
        <Box render={<div {...stylex.props(styles.card)} data-welcome-card />}>
          <Box render={<section {...stylex.props(styles.intro)} />}>
            <HStack>
              <BrandLogo />
              <UserMenu authEnabled={signInEnabled} />
            </HStack>
            <Heading
              render={
                <h1
                  id="page-heading"
                  tabIndex={-1}
                  {...stylex.props(styles.heading)}
                >
                  Social
                </h1>
              }
            />
            <Text tone="muted">Let&apos;s get started.</Text>
            <Link href="/workspaces" {...stylex.props(styles.link)}>
              Workspaces
            </Link>
            {signInEnabled && (
              <a href="/auth/login" {...stylex.props(styles.link)}>
                Sign in with Accounts
              </a>
            )}
            <Box
              render={<ul data-slot="list" {...stylex.props(styles.links)} />}
            >
              <Box render={<li />}>
                <a
                  href="https://laravel.com/rust/docs"
                  {...stylex.props(styles.link)}
                >
                  Documentation
                </a>
              </Box>
              <Box render={<li />}>
                <a
                  href="https://laravel.com/rust"
                  {...stylex.props(styles.link)}
                >
                  Laravel Rust
                </a>
              </Box>
              <Box render={<li />}>
                <a
                  href="https://cloud.laravel.com"
                  {...stylex.props(styles.link)}
                >
                  Deploy now
                </a>
              </Box>
            </Box>
            <Text tone="muted">Laravel Rust v{laravelVersion}</Text>
            <AnalyticsConsent />
          </Box>
          <Box
            render={
              <div {...stylex.props(styles.artwork)} aria-hidden="true" />
            }
          >
            <RustArtwork />
          </Box>
        </Box>
      </Box>
    </>
  )
}

export { Welcome as default }

const styles = stylex.create({
  page: {
    alignItems: "center",
    backgroundColor: tokens["--muted"],
    color: tokens["--foreground"],
    display: "grid",
    fontFamily: tokens["--font-sans"],
    justifyItems: "center",
    minBlockSize: "100svh",
    padding: "1.5rem",
  },
  card: {
    backgroundColor: tokens["--card"],
    borderRadius: tokens["--radius-lg"],
    boxShadow: tokens["--shadow-lg"],
    display: "grid",
    gridTemplateColumns: {
      default: "1fr",
      "@media (min-width: 48rem)": "1fr 1fr",
    },
    inlineSize: "100%",
    maxInlineSize: "54rem",
    overflow: "hidden",
  },
  intro: {
    alignContent: "center",
    display: "grid",
    gap: "1rem",
    padding: { default: "1.5rem", "@media (min-width: 48rem)": "3rem" },
  },
  heading: { fontSize: "2rem", fontWeight: 600 },
  links: { display: "grid", gap: "0.5rem" },
  link: {
    display: "inline-block",
    lineHeight: 1.5,
    minBlockSize: "1.5rem",
    textDecorationLine: "underline",
    textUnderlineOffset: "0.2em",
  },
  artwork: {
    aspectRatio: { default: "1 / 1", "@media (min-width: 48rem)": "auto" },
    minBlockSize: { default: "0", "@media (min-width: 48rem)": "23rem" },
    position: "relative",
  },
})
