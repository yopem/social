import type { ChangeEvent, FormEvent } from "react"

import { Head, Link, useForm } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { useId, useRef, useState } from "react"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogClose,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogPanel,
  DialogPopup,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog"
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

interface Props {
  workspaces: Workspace[]
  lastWorkspaceId: string | null
}

export function WorkspaceForm({ workspace }: { workspace?: Workspace }) {
  const id = useId()
  const nameRef = useRef<HTMLInputElement>(null)
  const timezoneRef = useRef<HTMLInputElement>(null)

  const form = useForm({
    name: workspace?.name ?? "",
    timezone: workspace?.timezone ?? "UTC",
  })

  const submit = useEventCallback((event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()

    const options = {
      preserveScroll: true,
      onError: (errors: Record<string, string>) => {
        if (errors.name) nameRef.current?.focus()
        else if (errors.timezone) timezoneRef.current?.focus()
      },
      onSuccess: () => {
        if (!workspace) form.reset()
      },
    }

    if (workspace) {
      form.patch(`/workspaces/${encodeURIComponent(workspace.id)}`, options)
    } else {
      form.post("/workspaces", options)
    }
  })

  const changeName = useEventCallback(
    (event: ChangeEvent<HTMLInputElement>) => {
      form.setData("name", event.target.value)
    },
  )

  const changeTimezone = useEventCallback(
    (event: ChangeEvent<HTMLInputElement>) => {
      form.setData("timezone", event.target.value)
    },
  )

  return (
    <Box render={<form onSubmit={submit} {...stylex.props(styles.form)} />}>
      <Box render={<div {...stylex.props(styles.field)} />}>
        <Label htmlFor={`${id}-name`}>Name</Label>
        <Input
          id={`${id}-name`}
          ref={nameRef}
          name="name"
          value={form.data.name}
          onChange={changeName}
          aria-invalid={Boolean(form.errors.name)}
          aria-describedby={form.errors.name ? `${id}-name-error` : undefined}
          required
        />
        {form.errors.name && (
          <Text id={`${id}-name-error`} role="alert" tone="destructive">
            {form.errors.name}
          </Text>
        )}
      </Box>
      <Box render={<div {...stylex.props(styles.field)} />}>
        <Label htmlFor={`${id}-timezone`}>Timezone</Label>
        <Input
          id={`${id}-timezone`}
          ref={timezoneRef}
          name="timezone"
          value={form.data.timezone}
          onChange={changeTimezone}
          aria-invalid={Boolean(form.errors.timezone)}
          aria-describedby={`${id}-timezone-help${form.errors.timezone ? ` ${id}-timezone-error` : ""}`}
          required
        />
        <Text id={`${id}-timezone-help`} tone="muted">
          Use an IANA timezone, such as UTC or America/New_York.
        </Text>
        {form.errors.timezone && (
          <Text id={`${id}-timezone-error`} role="alert" tone="destructive">
            {form.errors.timezone}
          </Text>
        )}
      </Box>
      <Button
        type="submit"
        disabled={form.processing}
        loading={form.processing}
      >
        {workspace ? "Save changes" : "Create workspace"}
      </Button>
    </Box>
  )
}

export function WorkspaceLifecycle({
  workspace,
  hasActiveWorkspace,
}: {
  workspace: Workspace
  hasActiveWorkspace: boolean
}) {
  const id = useId()
  const nameRef = useRef<HTMLInputElement>(null)
  const [confirmOpen, setConfirmOpen] = useState(false)
  const form = useForm({ name: "" })
  const url = `/workspaces/${encodeURIComponent(workspace.id)}`

  const trash = useEventCallback(() =>
    form.post(`${url}/trash`, { preserveScroll: true }),
  )

  const restore = useEventCallback(() =>
    form.post(`${url}/restore`, { preserveScroll: true }),
  )

  const changeName = useEventCallback(
    (event: ChangeEvent<HTMLInputElement>) => {
      form.setData("name", event.target.value)
    },
  )

  const changeOpen = useEventCallback((open: boolean) => {
    if (form.processing) return
    setConfirmOpen(open)

    if (!open) {
      form.reset()
      form.clearErrors()
    }
  })

  const destroy = useEventCallback((event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    form.delete(url, {
      preserveScroll: true,
      onError: (errors: Record<string, string>) => {
        if (errors.name) nameRef.current?.focus()
      },
      onSuccess: () => setConfirmOpen(false),
    })
  })

  return (
    <>
      {workspace.status === "active" ? (
        <>
          <Text tone="muted">Moving to trash hides public links.</Text>
          <Button
            type="button"
            variant="outline"
            onClick={trash}
            disabled={form.processing}
          >
            Move to trash
          </Button>
        </>
      ) : workspace.status === "in_trash" ? (
        <>
          <Text tone="muted">
            Restoring this workspace re-enables its public links.
          </Text>
          <Button
            type="button"
            variant="outline"
            onClick={restore}
            disabled={form.processing}
          >
            Restore
          </Button>
          {!hasActiveWorkspace ? (
            <Text tone="muted">
              Create or restore another workspace before you delete this one
              permanently.
            </Text>
          ) : (
            <Dialog open={confirmOpen} onOpenChange={changeOpen}>
              <DialogTrigger
                render={
                  <Button
                    type="button"
                    variant="ghost"
                    disabled={form.processing}
                  />
                }
              >
                Delete permanently
              </DialogTrigger>
              <DialogPopup>
                <DialogHeader>
                  <DialogTitle>
                    Delete {workspace.name} permanently?
                  </DialogTitle>
                  <DialogDescription>
                    This cannot be undone. This permanently removes the
                    workspace, all its posts, and their public links.
                  </DialogDescription>
                </DialogHeader>
                <Box render={<form onSubmit={destroy} />}>
                  <DialogPanel>
                    <Box render={<div {...stylex.props(styles.field)} />}>
                      <Label htmlFor={`${id}-delete-name`}>
                        Type {workspace.name} exactly to confirm
                      </Label>
                      <Input
                        id={`${id}-delete-name`}
                        ref={nameRef}
                        name="name"
                        value={form.data.name}
                        onChange={changeName}
                        aria-invalid={Boolean(form.errors.name)}
                        aria-describedby={
                          form.errors.name
                            ? `${id}-delete-name-error`
                            : undefined
                        }
                        required
                      />
                      {form.errors.name && (
                        <Text
                          id={`${id}-delete-name-error`}
                          role="alert"
                          tone="destructive"
                        >
                          {form.errors.name}
                        </Text>
                      )}
                    </Box>
                  </DialogPanel>
                  <DialogFooter>
                    <DialogClose
                      render={
                        <Button
                          type="button"
                          variant="outline"
                          disabled={form.processing}
                        />
                      }
                    >
                      Cancel
                    </DialogClose>
                    <Button
                      type="submit"
                      variant="destructive"
                      disabled={form.processing}
                      loading={form.processing}
                    >
                      Delete permanently
                    </Button>
                  </DialogFooter>
                </Box>
              </DialogPopup>
            </Dialog>
          )}
        </>
      ) : null}
      <output aria-live="polite">
        {form.processing ? "Updating workspace…" : ""}
      </output>
    </>
  )
}

export function Workspaces({ workspaces, lastWorkspaceId }: Props) {
  const hasActiveWorkspace = workspaces.some(
    (workspace) => workspace.status === "active",
  )

  return (
    <>
      <Head title="Workspaces | Social">
        <meta name="robots" content="noindex" />
      </Head>
      <StandalonePage
        titleId="page-heading"
        actions={
          <Link href="/settings" {...stylex.props(styles.link)}>
            Settings
          </Link>
        }
      >
        <Stack>
          <Heading
            render={
              <h1 id="page-heading" tabIndex={-1}>
                Workspaces
              </h1>
            }
            xstyle={standaloneStyles.title}
          />
          <Text tone="muted">Create and manage your workspaces.</Text>
          {lastWorkspaceId && (
            <Link
              href={`/workspaces/${encodeURIComponent(lastWorkspaceId)}`}
              {...stylex.props(styles.link)}
            >
              Continue to last workspace
            </Link>
          )}
          <Box
            render={
              <section
                {...stylex.props(styles.section)}
                aria-labelledby="create-workspace"
              />
            }
          >
            <Heading render={<h2 id="create-workspace">Create workspace</h2>} />
            <WorkspaceForm />
          </Box>
          <Box
            render={
              <section
                {...stylex.props(styles.section)}
                aria-labelledby="workspace-list"
              />
            }
          >
            <Heading render={<h2 id="workspace-list">Your workspaces</h2>} />
            {workspaces.length === 0 ? (
              <Text tone="muted">
                No workspaces yet. Create one to get started.
              </Text>
            ) : (
              <Box render={<ul {...stylex.props(styles.list)} />}>
                {workspaces.map((workspace) => (
                  <Box
                    key={workspace.id}
                    render={<li {...stylex.props(styles.workspace)} />}
                  >
                    <Heading render={<h3>{workspace.name}</h3>} />
                    <Text tone="muted">
                      Status:{" "}
                      {workspace.status === "in_trash"
                        ? "In trash"
                        : workspace.status}
                    </Text>
                    {workspace.status === "active" && (
                      <>
                        <Link
                          href={`/workspaces/${encodeURIComponent(workspace.id)}`}
                          aria-label={`Open dashboard for ${workspace.name}`}
                          {...stylex.props(styles.link)}
                        >
                          Open dashboard
                        </Link>
                        <Link
                          href={`/workspaces/${encodeURIComponent(workspace.id)}/posts`}
                          aria-label={`Open posts for ${workspace.name}`}
                          {...stylex.props(styles.link)}
                        >
                          Open posts
                        </Link>
                      </>
                    )}
                    {workspace.status === "active" && (
                      <WorkspaceForm
                        key={`${workspace.name}-${workspace.timezone}`}
                        workspace={workspace}
                      />
                    )}
                    <WorkspaceLifecycle
                      workspace={workspace}
                      hasActiveWorkspace={hasActiveWorkspace}
                    />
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

export { Workspaces as default }

const styles = stylex.create({
  section: { display: "grid", gap: "1rem", paddingBlockStart: "1rem" },
  list: {
    display: "grid",
    gap: "1rem",
    listStyle: "none",
    margin: 0,
    padding: 0,
  },
  link: {
    color: tokens["--foreground"],
    justifySelf: "start",
    textDecorationLine: "underline",
  },
  workspace: {
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius-lg"],
    display: "grid",
    gap: "0.75rem",
    padding: "1rem",
  },
  form: { display: "grid", gap: "1rem", justifyItems: "start" },
  field: { display: "grid", gap: "0.375rem", inlineSize: "100%" },
})
