import "/resources/css/app.css"
import "@fontsource-variable/geist"
import * as stylex from "@stylexjs/stylex"
import { createRoot } from "react-dom/client"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
} from "@/components/ui/empty"
import { Heading } from "@/components/ui/heading"
import { themeMarker, tokens } from "@/styles/tokens.stylex"
import { ThemeProvider } from "@/themes/theme-provider"

const styles = stylex.create({
  frame: {
    display: "grid",
    placeItems: "center",
    minBlockSize: "100dvh",
    padding: `calc(${tokens["--spacing"]} * 4)`,
    backgroundColor: tokens["--muted"],
  },
  logo: {
    filter: {
      default: "none",
      [stylex.when.ancestor('[data-theme="dark"]', themeMarker)]: "invert(1)",
    },
  },
  panel: {
    inlineSize: "100%",
    maxInlineSize: "28rem",
    backgroundColor: tokens["--card"],
    color: tokens["--card-foreground"],
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius-lg"],
  },
})

export function StatusPage({
  title,
  detail,
  action,
}: {
  title: string
  detail: string
  action?: { href: string; label: string }
}) {
  return (
    <Box
      aria-labelledby="status-title"
      render={<main {...stylex.props(styles.frame)} />}
    >
      <Box render={<div {...stylex.props(styles.panel)} />}>
        <Empty>
          <EmptyHeader>
            <EmptyMedia>
              <img
                src="/icons/favicon.svg"
                width={28}
                height={28}
                alt=""
                {...stylex.props(styles.logo)}
              />
            </EmptyMedia>
            <Heading id="status-title" render={<h1>{title}</h1>} />
            <EmptyDescription>{detail}</EmptyDescription>
          </EmptyHeader>
          {action && (
            <Button render={<a href={action.href}>{action.label}</a>} />
          )}
        </Empty>
      </Box>
    </Box>
  )
}

const root = document.getElementById("status-page")

const title = root?.querySelector("#status-title")?.textContent

const detail = root?.querySelector("#status-detail")?.textContent

const link = root?.querySelector<HTMLAnchorElement>("a#status-action")

const action = link ? { href: link.href, label: link.textContent } : undefined

if (root && title && detail) {
  createRoot(root).render(
    <ThemeProvider storageKey="social-theme">
      <StatusPage title={title} detail={detail} action={action} />
    </ThemeProvider>,
  )
}
