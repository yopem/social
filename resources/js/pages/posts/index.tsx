import type { ChangeEvent, FormEvent } from "react"

import { Head, Link, router, useForm, usePage } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import {
  ArrowLeftIcon,
  CopyIcon,
  FileTextIcon,
  PlusIcon,
  RotateCcwIcon,
  Trash2Icon,
} from "lucide-react"
import { useId, useRef, useState } from "react"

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
import { Label } from "@/components/ui/label"
import { Text } from "@/components/ui/text"
import { Textarea } from "@/components/ui/textarea"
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
  posts: Post[]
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

export function Editor({
  path,
  post,
  latest,
  onClose,
}: {
  path: string
  post?: Post
  latest?: Post
  onClose: () => void
}) {
  const id = useId()
  const bodyRef = useRef<HTMLTextAreaElement>(null)
  const [refreshed, setRefreshed] = useState(false)
  const [refreshing, setRefreshing] = useState(false)

  const form = useForm({
    body: post?.body ?? "",
    revision: post?.revision ?? 0,
  })

  const submit = useEventCallback((event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()

    const options = {
      preserveScroll: true,
      onError: (errors: Record<string, string>) => {
        setRefreshed(false)

        if (errors.body) bodyRef.current?.focus()
      },
      onSuccess: onClose,
    }

    if (post) form.patch(`${path}/${encodeURIComponent(post.id)}`, options)
    else {
      form.transform((data) => ({ body: data.body }))
      form.post(path, options)
    }
  })

  const changeBody = useEventCallback(
    (event: ChangeEvent<HTMLTextAreaElement>) =>
      form.setData("body", event.target.value),
  )

  const refresh = useEventCallback(() => {
    setRefreshing(true)
    router.reload({
      onSuccess: () => setRefreshed(true),
      onFinish: () => setRefreshing(false),
    })
  })

  const acceptLatestRevision = useEventCallback(() => {
    if (latest?.status !== "draft") return
    form.setData("revision", latest.revision)
    form.clearErrors("revision")
    setRefreshed(false)
  })

  return (
    <Box
      render={
        <section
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
          <Text tone="muted">Write now, refine whenever you’re ready.</Text>
        </Box>
        <Button
          type="button"
          variant="ghost"
          onClick={onClose}
          disabled={form.processing || refreshing}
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
          value={form.data.body}
          onChange={changeBody}
          placeholder="What would you like to share?"
          required
          aria-invalid={Boolean(form.errors.body)}
          aria-describedby={`${id}-count${form.errors.body ? ` ${id}-error` : ""}`}
        />
        <Box render={<div {...stylex.props(styles.formFooter)} />}>
          <Text id={`${id}-count`} tone="muted">
            {Array.from(form.data.body).length} characters
          </Text>
          <Button
            type="submit"
            disabled={
              form.processing || refreshing || Boolean(form.errors.revision)
            }
            loading={form.processing}
          >
            {post ? "Save changes" : "Save draft"}
          </Button>
        </Box>
        {form.errors.body && (
          <Text id={`${id}-error`} role="alert" tone="destructive">
            {form.errors.body}
          </Text>
        )}
        {form.errors.revision && (
          <RevisionConflict
            error={form.errors.revision}
            latest={latest}
            refreshed={refreshed}
            refreshing={refreshing}
            acceptLatestRevision={acceptLatestRevision}
            refresh={refresh}
          />
        )}
        <output aria-live="polite">
          {form.processing ? "Saving draft…" : refreshing ? "Refreshing…" : ""}
        </output>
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
    <Box render={<li {...stylex.props(styles.card)} />}>
      <Box render={<div {...stylex.props(styles.cardTop)} />}>
        <Badge variant="secondary">
          {post.status === "draft" ? "Draft" : "In trash"}
        </Badge>
        <Text tone="muted">{Array.from(post.body).length} characters</Text>
      </Box>
      <Box render={<p {...stylex.props(styles.postBody)} />}>{post.body}</Box>
      <Box render={<div {...stylex.props(styles.actions)} />}>
        {post.status === "draft" ? (
          <>
            <Button
              type="button"
              variant="outline"
              onClick={edit}
              disabled={form.processing || editing}
            >
              Edit
            </Button>
            <Button
              type="button"
              variant="ghost"
              onClick={duplicate}
              disabled={form.processing}
            >
              <CopyIcon aria-hidden="true" /> Duplicate
            </Button>
            <Link href={`${url}/shares`} {...stylex.props(styles.back)}>
              Preview links
            </Link>
            <Button
              type="button"
              variant="ghost"
              onClick={trashPost}
              disabled={form.processing}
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
                    This cannot be undone. The draft and its text will be
                    permanently deleted.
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
        {form.processing ? "Updating draft…" : refreshing ? "Refreshing…" : ""}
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
  const visible = posts.filter(
    (post) => post.status === (filter === "trash" ? "in_trash" : "draft"),
  )

  return visible.length === 0 ? (
    <Box render={<div {...stylex.props(styles.empty)} />}>
      <FileTextIcon aria-hidden="true" size={28} />
      <Heading
        render={
          <h2>{filter === "draft" ? "No drafts yet" : "Trash is empty"}</h2>
        }
      />
      <Text tone="muted">
        {filter === "draft"
          ? "Start with an idea and save it here for later."
          : "Drafts you move to trash will appear here."}
      </Text>
      {filter === "draft" && editor === null && (
        <Button type="button" variant="outline" onClick={newDraft}>
          <PlusIcon aria-hidden="true" /> Create a draft
        </Button>
      )}
    </Box>
  ) : (
    <Box render={<ul {...stylex.props(styles.list)} />}>
      {visible.map((post) => (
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

export function PostsIndex({ workspace, posts }: Props) {
  const path = `/workspaces/${encodeURIComponent(workspace.id)}/posts`
  const page = usePage()

  const filter =
    new URL(page.url, "http://localhost").searchParams.get("filter") === "trash"
      ? "trash"
      : "draft"

  const [editor, setEditor] = useState<Post | "new" | null>(null)
  const newDraft = useEventCallback(() => setEditor("new"))
  const closeEditor = useEventCallback(() => setEditor(null))
  const editPost = useEventCallback((post: Post) => setEditor(post))

  const drafts = posts.filter((post) => post.status === "draft").length
  const trash = posts.length - drafts
  const selected = editor === "new" ? undefined : (editor ?? undefined)

  const latest = selected
    ? posts.find((post) => post.id === selected.id)
    : undefined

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
              latest={latest}
              onClose={closeEditor}
            />
          )}
          <Box
            render={
              <nav {...stylex.props(styles.filters)} aria-label="Post status" />
            }
          >
            <Link
              href={path}
              preserveState
              preserveScroll
              aria-current={filter === "draft" ? "page" : undefined}
              {...stylex.props(
                styles.filter,
                filter === "draft" && styles.activeFilter,
              )}
            >
              Drafts <Box render={<span />}>{drafts}</Box>
            </Link>
            <Link
              href={`${path}?filter=trash`}
              preserveState
              preserveScroll
              aria-current={filter === "trash" ? "page" : undefined}
              {...stylex.props(
                styles.filter,
                filter === "trash" && styles.activeFilter,
              )}
            >
              Trash <Box render={<span />}>{trash}</Box>
            </Link>
          </Box>
          <DraftList
            posts={posts}
            filter={filter}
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
