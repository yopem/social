import type { ChangeEvent, FormEvent } from "react"

import { Head, Link, router, useForm } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import {
  ArrowLeftIcon,
  CopyIcon,
  FileTextIcon,
  PlusIcon,
  RotateCcwIcon,
  Trash2Icon,
} from "lucide-react"
import { useId, useRef, useState, useSyncExternalStore } from "react"

import { StandalonePage } from "@/components/standalone-page"
import { Badge } from "@/components/ui/badge"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogClose,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogPopup,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog"
import { Heading } from "@/components/ui/heading"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { Text } from "@/components/ui/text"
import { Textarea } from "@/components/ui/textarea"
import { useEventCallback } from "@/hooks/use-event-callback"
import { tokens } from "@/styles/tokens.stylex"

import type { SaveRequest } from "./autosave"

import { DraftAutosave } from "./autosave"
import { LiveTextLimits } from "./text-limits"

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
  planned_date: string | null
}

interface Props {
  workspace: Workspace
  posts: Post[]
  createdPostId: string | null
  statusFilter: "all" | Post["status"]
  planDate: string | null
  draftCount: number
  trashCount: number
}

export function RevisionConflict({
  error,
  latest,
  refreshed,
  refreshing,
  acceptLatestRevision,
  refresh,
}: {
  error: string
  latest?: Post
  refreshed: boolean
  refreshing: boolean
  acceptLatestRevision: () => void
  refresh: () => void
}) {
  return (
    <Box render={<div {...stylex.props(styles.conflict)} role="alert" />}>
      <Text tone="destructive">{error}</Text>
      <Text>
        Your text is still here. Refresh the latest version before saving again.
      </Text>
      {refreshed && latest?.status === "draft" && (
        <>
          <Text tone="muted">Latest saved text:</Text>
          <Box render={<p {...stylex.props(styles.latest)} />}>
            {latest.body}
          </Box>
          <Button
            type="button"
            variant="outline"
            onClick={acceptLatestRevision}
          >
            Keep my text and use latest revision
          </Button>
        </>
      )}
      {refreshed && (!latest || latest.status !== "draft") && (
        <Text tone="destructive">
          This draft is no longer available to edit. Copy your text before
          closing.
        </Text>
      )}
      <Button
        type="button"
        variant="outline"
        onClick={refresh}
        disabled={refreshing}
        loading={refreshing}
      >
        Refresh latest version
      </Button>
    </Box>
  )
}

function confirmedDraftId(
  props: { posts: unknown; createdPostId: unknown },
  request: SaveRequest,
) {
  const id = request.id ?? props.createdPostId

  if (!id || !Array.isArray(props.posts)) return null
  const candidates: readonly Post[] = props.posts

  const saved = candidates.find(
    (post) =>
      post?.id === id &&
      post.id === String(id) &&
      post.revision === (request.data.revision ?? 0) + 1 &&
      post.body === request.data.body &&
      post.status === "draft",
  )

  return saved?.id
}

export function useDraftNavigationGuard(
  draft: DraftAutosave,
  internalVisit: { current: boolean },
) {
  return useEventCallback((node: HTMLElement | null) => {
    if (!node) return

    function beforeUnload(event: BeforeUnloadEvent) {
      const current = draft.getSnapshot()

      if (
        current.status === "saving" ||
        current.status === "uncertain" ||
        current.body.trim() !== current.savedBody
      ) {
        event.preventDefault()
      }
    }

    const remove = router.on("before", () => {
      const current = draft.getSnapshot()

      if (
        internalVisit.current ||
        (current.status !== "saving" &&
          current.status !== "uncertain" &&
          current.body.trim() === current.savedBody)
      )
        return

      return window.confirm("Your draft may not be saved. Leave this page?")
    })

    window.addEventListener("beforeunload", beforeUnload)

    return () => {
      remove()
      window.removeEventListener("beforeunload", beforeUnload)
    }
  })
}

export function SaveStatus({
  state,
  refreshing,
}: {
  state: ReturnType<DraftAutosave["getSnapshot"]>
  refreshing: boolean
}) {
  return (
    <>
      {state.status === "error" &&
        !state.errors.body &&
        !state.errors.planDate && (
          <Text role="alert" tone="destructive">
            Could not save this draft. Change the text and try again.
          </Text>
        )}
      {state.status === "uncertain" && (
        <Text role="alert" tone="destructive">
          The save result is unknown. Copy your text and check the draft list
          before trying again.
        </Text>
      )}
      <output aria-live="polite">
        {state.status === "saving"
          ? "Saving draft…"
          : refreshing
            ? "Refreshing…"
            : state.status === "saved"
              ? "Draft saved."
              : state.status === "waiting"
                ? "Unsaved changes"
                : ""}
      </output>
    </>
  )
}

export function Editor({
  path,
  post,
  posts,
  planDate,
  onClose,
}: {
  path: string
  post?: Post
  posts: Post[]
  planDate: string | null
  onClose: () => void
}) {
  const id = useId()
  const bodyRef = useRef<HTMLTextAreaElement>(null)
  const closeRequested = useRef(false)
  const internalVisit = useRef(false)
  const [refreshed, setRefreshed] = useState(false)
  const [refreshing, setRefreshing] = useState(false)

  const send = useEventCallback((request: SaveRequest): void => {
    let settled = false
    internalVisit.current = true
    router.visit(
      request.id ? `${path}/${encodeURIComponent(request.id)}` : path,
      {
        method: request.id ? "patch" : "post",
        data:
          !request.id && planDate
            ? { ...request.data, planDate }
            : request.data,
        preserveState: true,
        preserveScroll: true,
        async: true,
        onSuccess: (page) => {
          settled = true

          const savedId = confirmedDraftId(
            {
              posts: page.props.posts,
              createdPostId: page.props.createdPostId,
            },
            request,
          )

          if (!savedId) {
            request.uncertain()

            return
          }

          const complete = request.success(savedId)

          if (complete && closeRequested.current) onClose()
        },
        onError: (errors) => {
          settled = true
          closeRequested.current = false
          setRefreshed(false)
          request.error(errors)

          if (errors.body) bodyRef.current?.focus()
        },
        onCancel: () => {
          settled = true
          closeRequested.current = false
          request.uncertain()
        },
        onFinish: () => {
          if (!settled) {
            closeRequested.current = false
            request.uncertain()
          }
        },
      },
    )
    internalVisit.current = false
  })

  const [draft] = useState(() => new DraftAutosave(post ?? null, send))

  const state = useSyncExternalStore(
    draft.subscribe,
    draft.getSnapshot,
    draft.getSnapshot,
  )

  const latest = state.id
    ? posts.find((item) => item.id === state.id)
    : undefined

  const dirty = state.body.trim() !== state.savedBody
  const saving = state.status === "saving"

  const guard = useDraftNavigationGuard(draft, internalVisit)

  const submit = useEventCallback((event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()

    if (
      state.status === "conflict" ||
      state.status === "uncertain" ||
      state.status === "error"
    )
      return
    closeRequested.current = true
    draft.save()
    const current = draft.getSnapshot()

    if (current.status === "saved" && current.body.trim() === current.savedBody)
      onClose()
  })

  const changeBody = useEventCallback(
    (event: ChangeEvent<HTMLTextAreaElement>) => {
      closeRequested.current = false
      draft.change(event.target.value)
    },
  )

  const close = useEventCallback(() => {
    if (
      (dirty || state.status === "uncertain") &&
      !window.confirm("Your draft may not be saved. Close the editor?")
    )
      return
    onClose()
  })

  const refresh = useEventCallback(() => {
    setRefreshing(true)
    internalVisit.current = true
    router.reload({
      onSuccess: () => setRefreshed(true),
      onFinish: () => setRefreshing(false),
    })
    internalVisit.current = false
  })

  const acceptLatestRevision = useEventCallback(() => {
    if (latest?.status !== "draft") return
    draft.acceptRevision(latest.revision, latest.body)
    setRefreshed(false)
  })

  return (
    <Box
      render={
        <section
          ref={guard}
          {...stylex.props(styles.editor)}
          aria-labelledby={`${id}-title`}
        />
      }
    >
      <Box render={<div {...stylex.props(styles.editorHeader)} />}>
        <Box>
          <Heading
            render={
              <h2 id={`${id}-title`}>{post ? "Edit draft" : "New draft"}</h2>
            }
          />
          {planDate ? (
            <Text tone="muted">
              Plan for <time dateTime={planDate}>{planDate}</time>. Saving does
              not schedule or publish this draft.
            </Text>
          ) : (
            <Text tone="muted">Write now, refine whenever you’re ready.</Text>
          )}
        </Box>
        <Button
          type="button"
          variant="ghost"
          onClick={close}
          disabled={saving || refreshing}
        >
          Close editor
        </Button>
      </Box>
      <Box render={<form onSubmit={submit} {...stylex.props(styles.form)} />}>
        <Label htmlFor={`${id}-body`}>Post text</Label>
        <Textarea
          id={`${id}-body`}
          ref={bodyRef}
          name="body"
          rows={6}
          value={state.body}
          onChange={changeBody}
          placeholder="What would you like to share?"
          required
          aria-invalid={Boolean(state.errors.body)}
          aria-describedby={`${id}-count${state.errors.body ? ` ${id}-error` : ""}`}
        />
        <Box render={<div {...stylex.props(styles.formFooter)} />}>
          <Text id={`${id}-count`} tone="muted">
            {Array.from(state.body).length} characters
          </Text>
          <Button
            type="submit"
            disabled={
              refreshing ||
              state.status === "conflict" ||
              state.status === "uncertain" ||
              state.status === "error"
            }
            loading={saving}
          >
            Save and close
          </Button>
        </Box>
        {state.errors.planDate && (
          <Text role="alert" tone="destructive">
            {state.errors.planDate}
          </Text>
        )}
        {state.errors.body && (
          <Text id={`${id}-error`} role="alert" tone="destructive">
            {state.errors.body}
          </Text>
        )}
        {state.errors.revision && (
          <RevisionConflict
            error={state.errors.revision}
            latest={latest}
            refreshed={refreshed}
            refreshing={refreshing}
            acceptLatestRevision={acceptLatestRevision}
            refresh={refresh}
          />
        )}
        <SaveStatus state={state} refreshing={refreshing} />
      </Box>
      <LiveTextLimits body={state.body} />
    </Box>
  )
}

export function PlanForm({
  post,
  url,
  plan,
  disabled,
  refresh,
  refreshing,
}: {
  post: Post
  url: string
  plan: ReturnType<typeof useForm<{ revision: number; date: string }>>
  disabled: boolean
  refresh: () => void
  refreshing: boolean
}) {
  const planId = useId()

  const changeDate = useEventCallback(
    (event: ChangeEvent<HTMLInputElement>) => {
      plan.setData("date", event.target.value)
    },
  )

  const savePlan = useEventCallback((event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    plan.transform((data) => ({ ...data, date: data.date || null }))
    plan.patch(`${url}/plan`, { preserveScroll: true })
  })

  const clearPlan = useEventCallback(() => {
    plan.transform((data) => ({ ...data, date: null }))
    plan.patch(`${url}/plan`, {
      preserveScroll: true,
      onSuccess: () => plan.setData("date", ""),
    })
  })

  return (
    <Box render={<form onSubmit={savePlan} {...stylex.props(styles.form)} />}>
      <Label htmlFor={planId}>Planned date</Label>
      <Input
        id={planId}
        type="date"
        value={plan.data.date}
        onChange={changeDate}
        disabled={plan.processing || disabled}
        aria-invalid={Boolean(plan.errors.date)}
        aria-describedby={`${planId}-help${plan.errors.date ? ` ${planId}-error` : ""}`}
      />
      <Text id={`${planId}-help`} tone="muted">
        Planning only. This does not send or schedule a post.
      </Text>
      {plan.errors.date && (
        <Text id={`${planId}-error`} role="alert" tone="destructive">
          {plan.errors.date}
        </Text>
      )}
      {plan.errors.revision && (
        <Box render={<div {...stylex.props(styles.conflict)} role="alert" />}>
          <Text tone="destructive">{plan.errors.revision}</Text>
          <Button
            type="button"
            variant="outline"
            onClick={refresh}
            disabled={refreshing}
          >
            Refresh list
          </Button>
        </Box>
      )}
      <Box render={<div {...stylex.props(styles.actions)} />}>
        <Button
          type="submit"
          variant="outline"
          disabled={!plan.data.date || plan.processing || disabled}
          loading={plan.processing}
        >
          Save planned date
        </Button>
        {post.planned_date && (
          <Button
            type="button"
            variant="ghost"
            onClick={clearPlan}
            disabled={plan.processing || disabled}
          >
            Clear planned date
          </Button>
        )}
      </Box>
    </Box>
  )
}

export function PostCard({
  path,
  post,
  onEdit,
  editing,
}: {
  path: string
  post: Post
  onEdit: (post: Post) => void
  editing: boolean
}) {
  const form = useForm({ revision: post.revision })

  const plan = useForm({
    revision: post.revision,
    date: post.planned_date ?? "",
  })

  const [confirmOpen, setConfirmOpen] = useState(false)
  const [refreshing, setRefreshing] = useState(false)
  const url = `${path}/${encodeURIComponent(post.id)}`

  const options = {
    preserveScroll: true,
    onSuccess: () => setConfirmOpen(false),
  }

  const refresh = useEventCallback(() => {
    setRefreshing(true)
    router.reload({ onFinish: () => setRefreshing(false) })
  })

  const duplicate = useEventCallback(() =>
    form.post(`${url}/duplicate`, options),
  )

  const trashPost = useEventCallback(() => form.post(`${url}/trash`, options))
  const restore = useEventCallback(() => form.post(`${url}/restore`, options))
  const destroy = useEventCallback(() => form.delete(url, options))
  const edit = useEventCallback(() => onEdit(post))

  return (
    <Box render={<li id={`draft-${post.id}`} {...stylex.props(styles.card)} />}>
      <Box render={<div {...stylex.props(styles.cardTop)} />}>
        <Badge variant="secondary">
          {post.status === "draft" ? "Draft" : "In trash"}
        </Badge>
        <Text tone="muted">{Array.from(post.body).length} characters</Text>
      </Box>
      <Box render={<p {...stylex.props(styles.postBody)} />}>{post.body}</Box>
      {post.status === "draft" && (
        <PlanForm
          post={post}
          url={url}
          plan={plan}
          disabled={form.processing || editing}
          refresh={refresh}
          refreshing={refreshing}
        />
      )}
      <Box render={<div {...stylex.props(styles.actions)} />}>
        {post.status === "draft" ? (
          <>
            <Button
              type="button"
              variant="outline"
              onClick={edit}
              disabled={form.processing || plan.processing || editing}
            >
              Edit
            </Button>
            <Button
              type="button"
              variant="ghost"
              onClick={duplicate}
              disabled={form.processing || plan.processing}
            >
              <CopyIcon aria-hidden="true" /> Duplicate
            </Button>
            <Link href={`${url}/images`} {...stylex.props(styles.back)}>
              Draft images
            </Link>
            <Link href={`${url}/thread`} {...stylex.props(styles.back)}>
              Edit thread
            </Link>
            <Link href={`${url}/check`} {...stylex.props(styles.back)}>
              Check text limits
            </Link>
            <Link href={`${url}/shares`} {...stylex.props(styles.back)}>
              Preview links
            </Link>
            <Button
              type="button"
              variant="ghost"
              onClick={trashPost}
              disabled={form.processing || plan.processing}
            >
              <Trash2Icon aria-hidden="true" /> Move to trash
            </Button>
          </>
        ) : (
          <>
            <Button
              type="button"
              variant="outline"
              onClick={restore}
              disabled={form.processing}
            >
              <RotateCcwIcon aria-hidden="true" /> Restore
            </Button>
            <Dialog open={confirmOpen} onOpenChange={setConfirmOpen}>
              <DialogTrigger
                render={
                  <Button
                    type="button"
                    variant="ghost"
                    disabled={form.processing}
                  />
                }
              >
                <Trash2Icon aria-hidden="true" /> Delete permanently
              </DialogTrigger>
              <DialogPopup>
                <DialogHeader>
                  <DialogTitle>Delete this draft permanently?</DialogTitle>
                  <DialogDescription>
                    This cannot be undone. The draft, its text, and its images
                    will be permanently deleted.
                  </DialogDescription>
                </DialogHeader>
                <DialogFooter>
                  <DialogClose
                    render={
                      <Button variant="outline" disabled={form.processing} />
                    }
                  >
                    Cancel
                  </DialogClose>
                  <Button
                    type="button"
                    variant="destructive"
                    disabled={form.processing}
                    loading={form.processing}
                    onClick={destroy}
                  >
                    Delete permanently
                  </Button>
                </DialogFooter>
                {form.errors.revision && (
                  <Text role="alert" tone="destructive">
                    {form.errors.revision} Close this dialog and refresh the
                    list.
                  </Text>
                )}
              </DialogPopup>
            </Dialog>
          </>
        )}
      </Box>
      {form.errors.revision && (
        <Box render={<div {...stylex.props(styles.conflict)} role="alert" />}>
          <Text tone="destructive">{form.errors.revision}</Text>
          <Text>Refresh the list to use the latest version.</Text>
          <Button
            type="button"
            variant="outline"
            onClick={refresh}
            disabled={refreshing}
            loading={refreshing}
          >
            Refresh list
          </Button>
        </Box>
      )}
      <output aria-live="polite">
        {form.processing || plan.processing
          ? "Updating draft…"
          : refreshing
            ? "Refreshing…"
            : ""}
      </output>
    </Box>
  )
}

export function DraftList({
  posts,
  filter,
  editor,
  newDraft,
  path,
  editPost,
}: {
  posts: Post[]
  filter: string
  editor: Post | "new" | null
  newDraft: () => void
  path: string
  editPost: (post: Post) => void
}) {
  const trashOnly = filter === "in_trash"

  return posts.length === 0 ? (
    <Box render={<div {...stylex.props(styles.empty)} />}>
      <FileTextIcon aria-hidden="true" size={28} />
      <Heading
        render={<h2>{trashOnly ? "Trash is empty" : "No drafts yet"}</h2>}
      />
      <Text tone="muted">
        {trashOnly
          ? "Drafts you move to trash will appear here."
          : "Start with an idea and save it here for later."}
      </Text>
      {!trashOnly && editor === null && (
        <Button type="button" variant="outline" onClick={newDraft}>
          <PlusIcon aria-hidden="true" /> Create a draft
        </Button>
      )}
    </Box>
  ) : (
    <Box render={<ul {...stylex.props(styles.list)} />}>
      {posts.map((post) => (
        <PostCard
          key={`${post.id}-${post.revision}`}
          path={path}
          post={post}
          editing={editor !== null}
          onEdit={editPost}
        />
      ))}
    </Box>
  )
}

export function PostsIndex({
  workspace,
  posts,
  planDate,
  statusFilter,
  draftCount,
  trashCount,
}: Props) {
  const path = `/workspaces/${encodeURIComponent(workspace.id)}/posts`

  const [editor, setEditor] = useState<Post | "new" | null>(
    planDate ? "new" : null,
  )

  const newDraft = useEventCallback(() => setEditor("new"))

  const closeEditor = useEventCallback(() => {
    setEditor(null)

    if (planDate) {
      const url =
        statusFilter === "all" ? path : `${path}?status=${statusFilter}`

      router.get(url, {}, { replace: true, preserveScroll: true })
    }
  })

  const editPost = useEventCallback((post: Post) => setEditor(post))

  const selected = editor === "new" ? undefined : (editor ?? undefined)

  return (
    <>
      <Head title={`Drafts · ${workspace.name} | Social`}>
        <meta name="robots" content="noindex" />
      </Head>
      <StandalonePage titleId="page-heading">
        <Box render={<div {...stylex.props(styles.page)} />}>
          <Link href="/workspaces" {...stylex.props(styles.back)}>
            <ArrowLeftIcon aria-hidden="true" size={16} /> Workspaces
          </Link>
          <Box render={<header {...stylex.props(styles.header)} />}>
            <Box>
              <Text tone="muted">{workspace.name}</Text>
              <Heading
                render={
                  <h1 id="page-heading" tabIndex={-1}>
                    Drafts
                  </h1>
                }
              />
              <Text tone="muted">
                A space for your ideas, before they go anywhere.
              </Text>
            </Box>
            <Button type="button" onClick={newDraft} disabled={editor !== null}>
              <PlusIcon aria-hidden="true" /> New draft
            </Button>
          </Box>
          {editor !== null && (
            <Editor
              key={selected?.id ?? "new"}
              path={path}
              post={selected}
              posts={posts}
              planDate={selected ? null : planDate}
              onClose={closeEditor}
            />
          )}
          <Box
            render={
              <nav {...stylex.props(styles.filters)} aria-label="Post status" />
            }
          >
            {[
              { status: "all", label: "All", count: draftCount + trashCount },
              { status: "draft", label: "Drafts", count: draftCount },
              { status: "in_trash", label: "Trash", count: trashCount },
            ].map(({ status, label, count }) => (
              <Link
                key={status}
                href={status === "all" ? path : `${path}?status=${status}`}
                preserveScroll
                aria-current={statusFilter === status ? "page" : undefined}
                {...stylex.props(
                  styles.filter,
                  statusFilter === status && styles.activeFilter,
                )}
              >
                {label} <Box render={<span />}>{count}</Box>
              </Link>
            ))}
          </Box>
          <DraftList
            posts={posts}
            filter={statusFilter}
            editor={editor}
            newDraft={newDraft}
            path={path}
            editPost={editPost}
          />
        </Box>
      </StandalonePage>
    </>
  )
}

export { PostsIndex as default }

const styles = stylex.create({
  page: { display: "grid", gap: "1.75rem" },
  back: {
    alignItems: "center",
    color: tokens["--muted-foreground"],
    display: "inline-flex",
    fontSize: "0.875rem",
    gap: "0.375rem",
    justifySelf: "start",
    outlineColor: tokens["--ring"],
    textDecoration: "none",
    ":hover": { color: tokens["--foreground"] },
  },
  header: {
    alignItems: {
      default: "flex-start",
      "@media (min-width: 640px)": "center",
    },
    display: "flex",
    flexDirection: { default: "column", "@media (min-width: 640px)": "row" },
    gap: "1rem",
    justifyContent: "space-between",
  },
  editor: {
    backgroundColor: tokens["--muted"],
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius-lg"],
    display: "grid",
    gap: "1.25rem",
    padding: "1.25rem",
  },
  editorHeader: {
    alignItems: "flex-start",
    display: "flex",
    flexWrap: "wrap",
    gap: "0.75rem",
    justifyContent: "space-between",
  },
  form: { display: "grid", gap: "0.75rem" },
  formFooter: {
    alignItems: "center",
    display: "flex",
    flexWrap: "wrap",
    gap: "1rem",
    justifyContent: "space-between",
  },
  conflict: {
    alignItems: "start",
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius"],
    display: "grid",
    gap: "0.75rem",
    justifyItems: "start",
    padding: "1rem",
  },
  latest: { margin: 0, overflowWrap: "anywhere", whiteSpace: "pre-wrap" },
  filters: {
    borderBottom: `1px solid ${tokens["--border"]}`,
    display: "flex",
    gap: "1.5rem",
  },
  filter: {
    alignItems: "center",
    borderBottom: "2px solid transparent",
    color: tokens["--muted-foreground"],
    display: "inline-flex",
    gap: "0.5rem",
    marginBottom: "-1px",
    minBlockSize: "2.75rem",
    outlineColor: tokens["--ring"],
    textDecoration: "none",
  },
  activeFilter: {
    borderBottomColor: tokens["--foreground"],
    color: tokens["--foreground"],
    fontWeight: 600,
  },
  list: {
    display: "grid",
    gap: "1rem",
    listStyle: "none",
    margin: 0,
    padding: 0,
  },
  card: {
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius-lg"],
    display: "grid",
    gap: "1rem",
    minWidth: 0,
    padding: "1.25rem",
  },
  cardTop: {
    alignItems: "center",
    display: "flex",
    flexWrap: "wrap",
    gap: "0.75rem",
    justifyContent: "space-between",
  },
  postBody: {
    lineHeight: 1.6,
    margin: 0,
    overflowWrap: "anywhere",
    whiteSpace: "pre-wrap",
  },
  actions: { display: "flex", flexWrap: "wrap", gap: "0.5rem" },
  empty: {
    alignItems: "center",
    color: tokens["--muted-foreground"],
    display: "flex",
    flexDirection: "column",
    gap: "0.75rem",
    paddingBlock: "3rem",
    textAlign: "center",
  },
})
