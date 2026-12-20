import { Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { ArrowLeftIcon } from "lucide-react"

import { StandalonePage } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Heading } from "@/components/ui/heading"
import { Label } from "@/components/ui/label"
import {
  Select,
  SelectItem,
  SelectPopup,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Text } from "@/components/ui/text"
import { useEventCallback } from "@/hooks/use-event-callback"
import { setTimeFormat, useTimeFormat } from "@/lib/time-preference"
import { tokens } from "@/styles/tokens.stylex"
import { useTheme } from "@/themes/theme-provider"

export function Settings() {
  const { theme, setTheme } = useTheme()
  const timeFormat = useTimeFormat()

  const changeTheme = useEventCallback((value: string | null) => {
    if (value === "system" || value === "light" || value === "dark") {
      setTheme(value)
    }
  })

  const changeTimeFormat = useEventCallback((value: string | null) => {
    if (value === "12" || value === "24") setTimeFormat(value)
  })

  return (
    <>
      <Head title="Settings | Social">
        <meta name="robots" content="noindex" />
      </Head>
      <StandalonePage titleId="page-heading">
        <Box render={<div {...stylex.props(styles.page)} />}>
          <Link href="/workspaces" {...stylex.props(styles.back)}>
            <ArrowLeftIcon aria-hidden="true" size={16} /> Back to workspaces
          </Link>
          <Box>
            <Heading
              render={
                <h1 id="page-heading" tabIndex={-1}>
                  Settings
                </h1>
              }
            />
            <Text tone="muted">
              These preferences apply to this browser only.
            </Text>
          </Box>
          <Box render={<div {...stylex.props(styles.field)} />}>
            <Label htmlFor="appearance">Appearance</Label>
            <Select value={theme} onValueChange={changeTheme}>
              <SelectTrigger id="appearance">
                <SelectValue>
                  {theme === "system"
                    ? "System"
                    : theme === "light"
                      ? "Light"
                      : "Dark"}
                </SelectValue>
              </SelectTrigger>
              <SelectPopup>
                <SelectItem value="system">System</SelectItem>
                <SelectItem value="light">Light</SelectItem>
                <SelectItem value="dark">Dark</SelectItem>
              </SelectPopup>
            </Select>
          </Box>
          <Box render={<div {...stylex.props(styles.field)} />}>
            <Label htmlFor="time-format">Time format</Label>
            <Select value={timeFormat} onValueChange={changeTimeFormat}>
              <SelectTrigger id="time-format">
                <SelectValue>
                  {timeFormat === "24"
                    ? "24-hour (13:00)"
                    : "12-hour (1:00 PM)"}
                </SelectValue>
              </SelectTrigger>
              <SelectPopup>
                <SelectItem value="24">24-hour (13:00)</SelectItem>
                <SelectItem value="12">12-hour (1:00 PM)</SelectItem>
              </SelectPopup>
            </Select>
          </Box>
        </Box>
      </StandalonePage>
    </>
  )
}

export { Settings as default }

const styles = stylex.create({
  page: { display: "grid", gap: "1.75rem" },
  field: { display: "grid", gap: "0.375rem", maxInlineSize: "20rem" },
  back: {
    alignItems: "center",
    color: tokens["--muted-foreground"],
    display: "inline-flex",
    gap: "0.375rem",
    justifySelf: "start",
    outlineColor: tokens["--ring"],
    textDecoration: "none",
    ":hover": { color: tokens["--foreground"] },
  },
})
