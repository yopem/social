import type { ChangeEvent } from "react"

import { Form, Head, Link } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { useId, useState } from "react"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
import { Badge } from "@/components/ui/badge"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { useEventCallback } from "@/hooks/use-event-callback"
import { tokens } from "@/styles/tokens.stylex"

interface Workspace {
  id: string
  name: string
  timezone: string
  status: string
}

interface Post {
  id: string
  body: string
  status: "draft" | "in_trash"
  revision: number
}

interface Props {
  workspace: Workspace
  workspaces: Workspace[]
  recentPosts: Post[]
  draftCount: number
  trashCount: number
  onboarding: {
    workspace: boolean
    draft: boolean
    slot: boolean
    dismissed: boolean
  }
}

export function Dashboard({
  workspace,
  workspaces,
  recentPosts,
  draftCount,
  trashCount,
  onboarding,
}: Props) {
  const searchId = useId()
  const [search, setSearch] = useState("")

  const changeSearch = useEventCallback(
    (event: ChangeEvent<HTMLInputElement>) => {
      setSearch(event.target.value)
    },
  )

  const query = search.trim().toLocaleLowerCase()

  const matchingWorkspaces = workspaces.filter((item) =>
    item.name.toLocaleLowerCase().includes(query),
  )

  const matchingPosts = recentPosts.filter((post) =>
    post.body.toLocaleLowerCase().includes(query),
  )

  const postsPath = `/workspaces/${encodeURIComponent(workspace.id)}/posts`

  return (
    <>
      <Head title={`${workspace.name} | Social`}>
        <meta name="robots" content="noindex" />
      </Head>
      <StandalonePage titleId="page-heading">
        <Stack>
          <Box render={<header {...stylex.props(styles.header)} />}>
            <Box>
              <Text variant="eyebrow">Workspace dashboard</Text>
              <Heading
                render={
                  <h1 id="page-heading" tabIndex={-1}>
                    {workspace.name}
                  </h1>
                }
                xstyle={standaloneStyles.title}
              />
              <Text tone="muted">Timezone: {workspace.timezone}</Text>
            </Box>
            <Box render={<nav aria-label="Dashboard navigation" />}>
              <Stack>
                <Link href="/workspaces" {...stylex.props(styles.link)}>
                  Manage workspaces
                </Link>
                <Link href="/search" {...stylex.props(styles.link)}>
                  Search
                </Link>
                <Link
                  href={`/workspaces/${encodeURIComponent(workspace.id)}/calendar`}
                  {...stylex.props(styles.link)}
                >
                  Calendar
                </Link>
              </Stack>
            </Box>
          </Box>

          <Box render={<div {...stylex.props(styles.summary)} />}>
            <Link href={postsPath} {...stylex.props(styles.summaryLink)}>
              <Text tone="muted">Drafts</Text>
              <Text format="numeric" variant="label">
                {draftCount}
              </Text>
              <Text size="small">View drafts →</Text>
            </Link>
            <Link
              href={`${postsPath}?filter=trash`}
              {...stylex.props(styles.summaryLink)}
            >
              <Text tone="muted">Trash</Text>
              <Text format="numeric" variant="label">
                {trashCount}
              </Text>
              <Text size="small">View trash →</Text>
            </Link>
          </Box>

          <Box
            render={
              <section
                {...stylex.props(styles.section)}
                aria-labelledby="setup"
              />
            }
          >
            <Heading render={<h2 id="setup">Setup checklist</h2>} />
            {!onboarding.dismissed && (
              <Box render={<ul {...stylex.props(styles.list)} />}>
                <Box render={<li />}>
                  <Text>
                    Workspace:{" "}
                    {onboarding.workspace ? "Complete" : "Incomplete"}
                  </Text>
                </Box>
                <Box render={<li />}>
                  <Text>
                    Draft: {onboarding.draft ? "Complete" : "Incomplete"}
                    {" · "}
                    <Link href={postsPath} {...stylex.props(styles.link)}>
                      {onboarding.draft
                        ? "View drafts"
                        : "Create your first draft"}
                    </Link>
                  </Text>
                </Box>
                <Box render={<li />}>
                  <Text>
                    Weekly posting slot:{" "}
                    {onboarding.slot ? "Complete" : "Incomplete"}
                    {" · "}
                    <Link
                      href={`/workspaces/${encodeURIComponent(workspace.id)}/slots`}
                      {...stylex.props(styles.link)}
                    >
                      Manage weekly posting slots
                    </Link>
                  </Text>
                </Box>
              </Box>
            )}
            <Form
              action={`/workspaces/${encodeURIComponent(workspace.id)}/onboarding`}
              method="post"
            >
              {({ processing, errors }) => (
                <>
                  <input
                    type="hidden"
                    name="state"
                    value={onboarding.dismissed ? "open" : "dismissed"}
                  />
                  <Button type="submit" disabled={processing}>
                    {onboarding.dismissed
                      ? "Reopen checklist"
                      : "Dismiss checklist"}
                  </Button>
                  {errors.state && <Text role="alert">{errors.state}</Text>}
                </>
              )}
            </Form>
          </Box>

          <Box render={<div {...stylex.props(styles.search)} />}>
            <Label htmlFor={searchId}>
              Search workspaces and recent drafts
            </Label>
            <Input
              id={searchId}
              type="search"
              value={search}
              onChange={changeSearch}
              placeholder="Search by name or text"
            />
            <Text size="small" tone="muted">
              Search covers active workspaces and up to five recent drafts.
            </Text>
          </Box>

          <Box
            render={
              <section
                {...stylex.props(styles.section)}
                aria-labelledby="switch-workspace"
              />
            }
          >
            <Heading render={<h2 id="switch-workspace">Switch workspace</h2>} />
            {matchingWorkspaces.length === 0 ? (
              <Text tone="muted">No matching workspaces.</Text>
            ) : (
              <Box render={<ul {...stylex.props(styles.cards)} />}>
                {matchingWorkspaces.map((item) => (
                  <Box
                    key={item.id}
                    render={<li {...stylex.props(styles.card)} />}
                  >
                    <Link
                      href={`/workspaces/${encodeURIComponent(item.id)}`}
                      aria-current={
                        item.id === workspace.id ? "page" : undefined
                      }
                      {...stylex.props(styles.link)}
                    >
                      {item.name}
                    </Link>
                    {item.id === workspace.id && <Badge>Current</Badge>}
                    <Text size="small" tone="muted">
                      {item.timezone}
                    </Text>
                  </Box>
                ))}
              </Box>
            )}
          </Box>

          <Box
            render={
              <section
                {...stylex.props(styles.section)}
                aria-labelledby="recent-drafts"
              />
            }
          >
            <Box render={<div {...stylex.props(styles.header)} />}>
              <Heading render={<h2 id="recent-drafts">Recent drafts</h2>} />
              <Link href={postsPath} {...stylex.props(styles.link)}>
                View all drafts
              </Link>
            </Box>
            {matchingPosts.length === 0 ? (
              <Text tone="muted">
                {recentPosts.length === 0
                  ? "No drafts yet."
                  : "No matching recent drafts."}
              </Text>
            ) : (
              <Box render={<ul {...stylex.props(styles.cards)} />}>
                {matchingPosts.map((post) => (
                  <Box
                    key={post.id}
                    render={<li {...stylex.props(styles.card)} />}
                  >
                    <Text variant="note">{post.body}</Text>
                    <Text size="small" tone="muted">
                      Draft · Revision {post.revision}
                    </Text>
                  </Box>
                ))}
              </Box>
            )}
          </Box>
        </Stack>
      </StandalonePage>
    </>
  )
}

export { Dashboard as default }

const styles = stylex.create({
  header: {
    display: "flex",
    alignItems: "start",
    justifyContent: "space-between",
    flexWrap: "wrap",
    gap: "1rem",
  },
  section: { display: "grid", gap: "0.75rem", paddingBlockStart: "0.5rem" },
  search: { display: "grid", gap: "0.375rem" },
  summary: {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fit, minmax(min(100%, 12rem), 1fr))",
    gap: "0.75rem",
  },
  summaryLink: {
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius-lg"],
    color: tokens["--foreground"],
    display: "grid",
    gap: "0.25rem",
    padding: "1rem",
    textDecorationLine: "none",
    outlineColor: tokens["--ring"],
  },
  list: {
    display: "grid",
    gap: "0.5rem",
    paddingInlineStart: "1.25rem",
    margin: 0,
  },
  cards: {
    display: "grid",
    gap: "0.5rem",
    listStyle: "none",
    margin: 0,
    padding: 0,
  },
  card: {
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius-lg"],
    display: "grid",
    gap: "0.375rem",
    minInlineSize: 0,
    padding: "0.875rem",
  },
  link: {
    color: tokens["--foreground"],
    justifySelf: "start",
    outlineColor: tokens["--ring"],
    textDecorationLine: "underline",
  },
})
