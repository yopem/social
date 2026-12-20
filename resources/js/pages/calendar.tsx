import { Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { StandalonePage } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Heading } from "@/components/ui/heading"
import { Text } from "@/components/ui/text"
import { tokens } from "@/styles/tokens.stylex"

interface Props {
  workspace: { id: string; name: string; timezone: string }
  month: string
  firstWeekday: number
  previousMonth: string | null
  nextMonth: string | null
  hasMorePlannedDrafts: boolean
  days: {
    date: string
    times: string[]
    plannedDrafts: { id: string; body: string }[]
  }[]
}

const weekdays = [
  "Sunday",
  "Monday",
  "Tuesday",
  "Wednesday",
  "Thursday",
  "Friday",
  "Saturday",
]

export function Calendar({
  workspace,
  month,
  firstWeekday,
  previousMonth,
  nextMonth,
  hasMorePlannedDrafts,
  days,
}: Props) {
  const base = `/workspaces/${encodeURIComponent(workspace.id)}`

  const hasEntries = days.some(
    (day) => day.times.length > 0 || (day.plannedDrafts?.length ?? 0) > 0,
  )

  return (
    <>
      <Head title={`Calendar · ${workspace.name} | Social`}>
        <meta name="robots" content="noindex" />
      </Head>
      <StandalonePage titleId="page-heading">
        <Box render={<div {...stylex.props(styles.page)} />}>
          <Link href={base} {...stylex.props(styles.link)}>
            ← Back to workspace
          </Link>
          <Box>
            <Text tone="muted">{workspace.name}</Text>
            <Heading
              render={
                <h1 id="page-heading" tabIndex={-1}>
                  Calendar
                </h1>
              }
            />
            <Text tone="muted">
              Recurring weekly slots in {workspace.timezone}.
            </Text>
            <Text tone="muted">
              Planned drafts and posting slots do not send or schedule posts.
            </Text>
            {hasMorePlannedDrafts && (
              <Text tone="muted">
                Showing the first 200 planned drafts. Open the draft list to see
                the rest.
              </Text>
            )}
          </Box>
          <Box
            render={
              <nav
                aria-label="Calendar months"
                {...stylex.props(styles.navigation)}
              />
            }
          >
            {previousMonth ? (
              <Link
                href={`${base}/calendar?month=${previousMonth}`}
                {...stylex.props(styles.link)}
              >
                ← Previous month
              </Link>
            ) : (
              <Box render={<span />} />
            )}
            <Heading render={<h2>{month}</h2>} />
            {nextMonth && (
              <Link
                href={`${base}/calendar?month=${nextMonth}`}
                {...stylex.props(styles.link)}
              >
                Next month →
              </Link>
            )}
          </Box>
          {!hasEntries && (
            <Text tone="muted">
              No active weekly posting slots.{" "}
              <Link href={`${base}/slots`} {...stylex.props(styles.link)}>
                Manage posting slots
              </Link>
            </Text>
          )}
          <Box
            render={
              <ol
                aria-label={`Days in ${month}`}
                {...stylex.props(styles.days)}
              />
            }
          >
            {weekdays.slice(0, firstWeekday).map((day) => (
              <Box
                key={day}
                render={
                  <li aria-hidden="true" {...stylex.props(styles.blank)} />
                }
              />
            ))}
            {days.map((day, index) => (
              <Box key={day.date} render={<li {...stylex.props(styles.day)} />}>
                <Text variant="label">
                  <time dateTime={day.date}>
                    {weekdays[(firstWeekday + index) % 7]}{" "}
                    {Number(day.date.slice(-2))}
                  </time>
                </Text>
                {day.times.map((time) => (
                  <Text key={time} size="small">
                    {time}
                  </Text>
                ))}
                {day.plannedDrafts?.map((draft) => (
                  <Text key={draft.id} size="small">
                    <Link
                      href={`${base}/posts#draft-${encodeURIComponent(draft.id)}`}
                      {...stylex.props(styles.link)}
                    >
                      {draft.body}
                    </Link>
                  </Text>
                ))}
              </Box>
            ))}
          </Box>
        </Box>
      </StandalonePage>
    </>
  )
}

const styles = stylex.create({
  page: {
    display: "grid",
    gap: `calc(${tokens["--spacing"]} * 6)`,
  },
  link: {
    color: tokens["--foreground"],
    textDecoration: "underline",
    outlineColor: tokens["--ring"],
  },
  navigation: {
    display: "flex",
    justifyContent: "space-between",
    alignItems: "center",
    flexWrap: "wrap",
    gap: `calc(${tokens["--spacing"]} * 2)`,
  },
  days: {
    display: "grid",
    gridTemplateColumns: {
      default: "repeat(7, minmax(0, 1fr))",
      "@media (max-width: 600px)": "1fr",
    },
    gap: tokens["--spacing"],
    listStyle: "none",
    padding: 0,
    margin: 0,
  },
  blank: {
    display: { default: "block", "@media (max-width: 600px)": "none" },
  },
  day: {
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius-lg"],
    padding: `calc(${tokens["--spacing"]} * 2)`,
    overflowWrap: "anywhere",
  },
})
