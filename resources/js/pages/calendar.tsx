import { Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"

import { StandalonePage } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Heading } from "@/components/ui/heading"
import { Text } from "@/components/ui/text"
import { formatTime, useTimeFormat } from "@/lib/time-preference"
import { tokens } from "@/styles/tokens.stylex"

interface Props {
  workspace: { id: string; name: string; timezone: string }
  month?: string
  week?: string
  firstWeekday: number
  previousMonth?: string | null
  nextMonth?: string | null
  previousWeek?: string | null
  nextWeek?: string | null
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

export function Calendar(props: Props) {
  const { workspace, month, week, firstWeekday, hasMorePlannedDrafts, days } =
    props

  const base = `/workspaces/${encodeURIComponent(workspace.id)}`
  const weekly = week !== undefined
  const timeFormat = useTimeFormat()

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
              Select a date to start a draft. This does not schedule or publish
              a post.
            </Text>
            {hasMorePlannedDrafts && (
              <Text tone="muted">
                Showing the first 200 planned drafts. Open the draft list to see
                the rest.
              </Text>
            )}
          </Box>
          <CalendarNavigation {...props} />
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
                aria-label={
                  weekly ? `Days in week of ${week}` : `Days in ${month}`
                }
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
                  <Link
                    href={`${base}/posts?planDate=${encodeURIComponent(day.date)}`}
                    aria-label={`${weekdays[(firstWeekday + index) % 7]} ${weekly ? day.date : Number(day.date.slice(-2))} — open draft editor`}
                    {...stylex.props(styles.link)}
                  >
                    <time dateTime={day.date}>
                      {weekdays[(firstWeekday + index) % 7]}{" "}
                      {weekly ? day.date : Number(day.date.slice(-2))}
                    </time>
                  </Link>
                </Text>
                {day.times.map((time) => (
                  <Text key={time} size="small">
                    {formatTime(time, timeFormat)}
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

export function CalendarNavigation(props: Props) {
  const {
    workspace,
    month,
    week,
    previousMonth,
    nextMonth,
    previousWeek,
    nextWeek,
  } = props

  const base = `/workspaces/${encodeURIComponent(workspace.id)}`
  const weekly = week !== undefined
  const period = week ?? month
  const previous = weekly ? previousWeek : previousMonth
  const next = weekly ? nextWeek : nextMonth
  const parameter = weekly ? "week" : "month"

  return (
    <>
      <CalendarViewLinks {...props} />
      {weekly && <Text tone="muted">Weeks start on Sunday.</Text>}
      <Box
        render={
          <nav
            aria-label={weekly ? "Calendar weeks" : "Calendar months"}
            {...stylex.props(styles.navigation)}
          />
        }
      >
        {previous ? (
          <Link
            href={`${base}/calendar?${parameter}=${previous}`}
            {...stylex.props(styles.link)}
          >
            ← Previous {weekly ? "week" : "month"}
          </Link>
        ) : (
          <Box render={<span />} />
        )}
        <Heading render={<h2>{weekly ? `Week of ${period}` : period}</h2>} />
        {next && (
          <Link
            href={`${base}/calendar?${parameter}=${next}`}
            {...stylex.props(styles.link)}
          >
            Next {weekly ? "week" : "month"} →
          </Link>
        )}
      </Box>
    </>
  )
}

export function CalendarViewLinks({
  workspace,
  month,
  week,
  firstWeekday,
  days,
}: Props) {
  const base = `/workspaces/${encodeURIComponent(workspace.id)}`
  const weekly = week !== undefined
  const weekStart = weekly ? week : days[(7 - firstWeekday) % 7]?.date

  return (
    <Box
      render={
        <nav aria-label="Calendar view" {...stylex.props(styles.navigation)} />
      }
    >
      <Link
        href={`${base}/calendar?month=${(month ?? week)?.slice(0, 7)}`}
        aria-current={!weekly ? "page" : undefined}
        {...stylex.props(styles.link)}
      >
        Month
      </Link>
      {weekStart && (
        <Link
          href={`${base}/calendar?week=${weekStart}`}
          aria-current={weekly ? "page" : undefined}
          {...stylex.props(styles.link)}
        >
          Week
        </Link>
      )}
    </Box>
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
