import type { ReactNode } from "react"

import { Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { Box } from "@/components/ui/box"
import { HStack } from "@/components/ui/hstack"
import { UserMenu } from "@/components/user-menu"
import { themeMarker, tokens } from "@/styles/tokens.stylex"

const styles = stylex.create({
  frame: {
    minBlockSize: "100dvh",
    backgroundColor: {
      default: tokens["--muted"],
      [stylex.when.ancestor('[data-theme="dark"]', themeMarker)]:
        tokens["--background"],
    },
  },
  page: {
    maxInlineSize: "44rem",
    marginInline: "auto",
    paddingInline: `calc(${tokens["--spacing"]} * 4)`,
    paddingBlockEnd: `calc(${tokens["--spacing"]} * 8)`,
  },
  toolbar: {
    display: "flex",
    alignItems: "center",
    gap: `calc(${tokens["--spacing"]} * 4)`,
    justifyContent: "space-between",
    minBlockSize: "4rem",
  },
  brand: {
    display: "inline-flex",
    alignItems: "center",
    gap: tokens["--spacing"],
    fontSize: "0.875rem",
    fontWeight: 500,
    outlineColor: tokens["--ring"],
  },
  logo: {
    filter: {
      default: "none",
      [stylex.when.ancestor('[data-theme="dark"]', themeMarker)]: "invert(1)",
    },
  },
  panel: {
    backgroundColor: tokens["--card"],
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius-lg"],
    padding: {
      default: `calc(${tokens["--spacing"]} * 8)`,
      "@media (max-width: 720px)": `calc(${tokens["--spacing"]} * 4)`,
    },
  },
})

export const standaloneStyles = stylex.create({
  title: {
    fontSize: "1.5rem",
    fontWeight: 500,
  },
})

export function StandalonePage({
  children,
  actions,
  titleId,
}: {
  children: ReactNode
  actions?: ReactNode
  titleId: string
}) {
  return (
    <Box render={<div {...stylex.props(styles.frame)} />}>
      <Box render={<div {...stylex.props(styles.page)} />}>
        <Box render={<header {...stylex.props(styles.toolbar)} />}>
          <Link href="/" {...stylex.props(styles.brand)}>
            <img
              alt=""
              src="/icons/favicon.svg"
              width={28}
              height={28}
              {...stylex.props(styles.logo)}
            />
            Social
          </Link>
          <HStack>
            {actions}
            <UserMenu />
          </HStack>
        </Box>
        <Box
          render={<main {...stylex.props(styles.panel)} />}
          aria-labelledby={titleId}
        >
          {children}
        </Box>
      </Box>
    </Box>
  )
}
