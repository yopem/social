import type { ChangeEvent, FormEvent } from "react"

import { Head, Link, useForm } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { useId } from "react"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { useEventCallback } from "@/hooks/use-event-callback"
import { tokens } from "@/styles/tokens.stylex"

interface Props {
  query: string
  workspaces: { id: string; name: string }[]
  drafts: {
    id: string
    workspace_id: string
    workspace_name: string
    body: string
  }[]
}

export function Search({ query, workspaces, drafts }: Props) {
  const id = useId()
  const form = useForm({ q: query })

  const changeQuery = useEventCallback(
    (event: ChangeEvent<HTMLInputElement>) => {
      form.setData("q", event.target.value)
    },
  )

  const submit = useEventCallback((event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    form.get("/search", { preserveState: false })
  })

  return (
    <>
      <Head title="Search | Social">
        <meta name="robots" content="noindex" />
      </Head>
      <StandalonePage titleId="page-heading">
        <Stack>
          <Heading
            render={
              <h1 id="page-heading" tabIndex={-1}>
                Search
              </h1>
            }
            xstyle={standaloneStyles.title}
          />
          <Link href="/workspaces" {...stylex.props(styles.link)}>
            Manage workspaces
          </Link>
          <Box
            render={<form onSubmit={submit} {...stylex.props(styles.form)} />}
          >
            <Label htmlFor={id}>Search workspaces and drafts</Label>
            <Input
              id={id}
              name="q"
              type="search"
              value={form.data.q}
              onChange={changeQuery}
              maxLength={100}
              aria-invalid={Boolean(form.errors.q)}
              aria-describedby={form.errors.q ? `${id}-error` : undefined}
            />
            {form.errors.q && (
              <Text id={`${id}-error`} role="alert" tone="destructive">
                {form.errors.q}
              </Text>
            )}
            <Button
              type="submit"
              disabled={form.processing}
              loading={form.processing}
            >
              Search
            </Button>
          </Box>
          <Box render={<div aria-live="polite" />}>
            {!query ? (
              <Text tone="muted">
                Enter a search term to find workspaces and drafts.
              </Text>
            ) : (
              <Text tone="muted">
                Up to 20 results per category for “{query}”.
              </Text>
            )}
          </Box>
          {query && (
            <>
              <Box render={<section aria-labelledby={`${id}-workspaces`} />}>
                <Heading render={<h2 id={`${id}-workspaces`}>Workspaces</h2>} />
                {workspaces.length === 0 ? (
                  <Text tone="muted">No matching workspaces.</Text>
                ) : (
                  <Box render={<ul />}>
                    {workspaces.map((workspace) => (
                      <Box key={workspace.id} render={<li />}>
                        <Link
                          href={`/workspaces/${encodeURIComponent(workspace.id)}`}
                          {...stylex.props(styles.link)}
                        >
                          {workspace.name}
                        </Link>
                      </Box>
                    ))}
                  </Box>
                )}
              </Box>
              <Box render={<section aria-labelledby={`${id}-drafts`} />}>
                <Heading render={<h2 id={`${id}-drafts`}>Drafts</h2>} />
                {drafts.length === 0 ? (
                  <Text tone="muted">No matching drafts.</Text>
                ) : (
                  <Box render={<ul />}>
                    {drafts.map((draft) => (
                      <Box key={draft.id} render={<li />}>
                        <a
                          href={`/workspaces/${encodeURIComponent(draft.workspace_id)}/posts#draft-${encodeURIComponent(draft.id)}`}
                          {...stylex.props(styles.link)}
                        >
                          Check text compatibility: {draft.body}
                        </a>
                        <Text size="small" tone="muted">
                          {draft.workspace_name}
                        </Text>
                      </Box>
                    ))}
                  </Box>
                )}
              </Box>
            </>
          )}
        </Stack>
      </StandalonePage>
    </>
  )
}

const styles = stylex.create({
  form: { display: "grid", gap: "0.75rem" },
  link: {
    color: tokens["--foreground"],
    outlineColor: tokens["--ring"],
    textDecorationLine: "underline",
  },
})
