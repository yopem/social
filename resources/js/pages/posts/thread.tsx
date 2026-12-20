import type { ChangeEvent, FormEvent, MouseEvent } from "react"

import { Head, Link, useForm } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { useRef, useState } from "react"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { Label } from "@/components/ui/label"
import {
  Select,
  SelectItem,
  SelectPopup,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { Textarea } from "@/components/ui/textarea"
import { useEventCallback } from "@/hooks/use-event-callback"
import { tokens } from "@/styles/tokens.stylex"

import {
  followUpByteLimit,
  followUpBytes,
  followUpLimit,
  splitFollowUps,
} from "./thread-paste"

interface Props {
  workspaceId: string
  postId: string
  revision: number
  firstEntry: string
  replies: string[]
}

export function PostThread({
  workspaceId,
  postId,
  revision,
  firstEntry,
  replies,
}: Props) {
  const posts = `/workspaces/${encodeURIComponent(workspaceId)}/posts`
  const action = `${posts}/${encodeURIComponent(postId)}/thread`
  const form = useForm({ revision, replies })
  const [keys, setKeys] = useState(() => replies.map((_, index) => index))
  const nextKey = useRef(replies.length)
  const formRef = useRef<HTMLFormElement>(null)
  const [requestError, setRequestError] = useState("")

  const byteCounts = form.data.replies.map(followUpBytes)

  const overLimit = byteCounts.some((count) => count > followUpByteLimit)

  const appendReplies = useEventCallback((replies: string[]) => {
    const addedKeys = replies.map(() => nextKey.current++)

    form.clearErrors()
    form.setData("replies", [...form.data.replies, ...replies])
    setKeys([...keys, ...addedKeys])
  })

  const submit = useEventCallback((event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()

    if (
      form.processing ||
      overLimit ||
      form.data.replies.length > followUpLimit
    )
      return

    setRequestError("")
    form.put(action, {
      preserveScroll: true,
      preserveState: "errors",
      onError: (errors) => {
        const first = Object.keys(errors).find((key) =>
          /^replies\.\d+$/.test(key),
        )

        if (first) {
          const index = Number(first.split(".")[1])
          formRef.current
            ?.querySelector<HTMLTextAreaElement>(`[name="reply-${index}"]`)
            ?.focus()
        }
      },
      onHttpException: () => {
        setRequestError(
          "Could not save. Your changes are still here. Check the latest version before trying again.",
        )

        return false
      },
      onNetworkError: () => {
        setRequestError(
          "Could not confirm the save. Your changes are still here. Check the latest version before trying again.",
        )

        return false
      },
    })
  })

  function move(index: number, direction: number) {
    const target = index + direction

    if (target < 0 || target >= form.data.replies.length) return

    const reordered = [...form.data.replies]
    const reorderedKeys = [...keys]

    reordered[index] = form.data.replies[target]
    reordered[target] = form.data.replies[index]
    reorderedKeys[index] = keys[target]
    reorderedKeys[target] = keys[index]

    form.clearErrors()
    form.setData("replies", reordered)
    setKeys(reorderedKeys)
  }

  const changeReply = useEventCallback(
    (event: ChangeEvent<HTMLTextAreaElement>) => {
      const target = event.currentTarget

      const index = Number(target.dataset.index)

      form.clearErrors()
      form.setData(
        "replies",
        form.data.replies.map((value, i) =>
          i === index ? target.value : value,
        ),
      )
    },
  )

  const clickControl = useEventCallback(
    (event: MouseEvent<HTMLButtonElement>) => {
      const button = event.currentTarget
      const index = Number(button.dataset.index)
      const action = button.dataset.action

      form.clearErrors()

      if (action === "up") move(index, -1)
      else if (action === "down") move(index, 1)
      else if (action === "remove") {
        form.setData(
          "replies",
          form.data.replies.filter((_, i) => i !== index),
        )
        setKeys(keys.filter((_, i) => i !== index))
      } else if (action === "add") {
        appendReplies([""])
      }
    },
  )

  return (
    <>
      <Head title="Text follow-ups | Social">
        <meta name="robots" content="noindex" />
      </Head>
      <StandalonePage
        titleId="page-heading"
        actions={
          <Link href={posts} {...stylex.props(styles.link)}>
            Back to posts
          </Link>
        }
      >
        <Stack>
          <Heading
            render={
              <h1 id="page-heading" tabIndex={-1}>
                Text follow-ups
              </h1>
            }
            xstyle={standaloneStyles.title}
          />
          <Text tone="muted">
            Add ordered text follow-ups to this post. Compatibility checks
            include each saved entry. Shared previews show only the first entry.
          </Text>
          <ThreadPreview
            firstEntry={firstEntry}
            replies={form.data.replies}
            replyKeys={keys}
          />
          <PasteFollowUps
            available={followUpLimit - form.data.replies.length}
            disabled={form.processing}
            onAppend={appendReplies}
          />
          <Box render={<form ref={formRef} onSubmit={submit} />}>
            <Stack>
              {form.data.replies.map((reply, index) => {
                const error = form.errors[`replies.${index}`]
                const tooLong = byteCounts[index] > followUpByteLimit
                const id = `reply-${keys[index]}`

                return (
                  <Box
                    key={keys[index]}
                    render={<section aria-labelledby={`${id}-label`} />}
                  >
                    <Stack>
                      <Label id={`${id}-label`} htmlFor={id}>
                        Follow-up {index + 1}
                      </Label>
                      <Textarea
                        id={id}
                        name={`reply-${index}`}
                        value={reply}
                        disabled={form.processing}
                        aria-invalid={Boolean(error) || tooLong}
                        aria-describedby={`${id}-help${error ? ` ${id}-error` : ""}`}
                        data-index={index}
                        onChange={changeReply}
                      />
                      <Text
                        id={`${id}-help`}
                        tone={tooLong ? "destructive" : "muted"}
                      >
                        {byteCounts[index]} / {followUpByteLimit} UTF-8 bytes
                        {tooLong ? "; over limit" : ""}
                      </Text>
                      {error && (
                        <Text
                          id={`${id}-error`}
                          tone="destructive"
                          role="alert"
                        >
                          {error}
                        </Text>
                      )}
                      <Box render={<div {...stylex.props(styles.controls)} />}>
                        <Button
                          type="button"
                          variant="outline"
                          disabled={form.processing || index === 0}
                          aria-label={`Move follow-up ${index + 1} up`}
                          onClick={clickControl}
                          data-action="up"
                          data-index={index}
                        >
                          Move up
                        </Button>
                        <Button
                          type="button"
                          variant="outline"
                          disabled={
                            form.processing ||
                            index === form.data.replies.length - 1
                          }
                          aria-label={`Move follow-up ${index + 1} down`}
                          onClick={clickControl}
                          data-action="down"
                          data-index={index}
                        >
                          Move down
                        </Button>
                        <Button
                          type="button"
                          variant="outline"
                          disabled={form.processing}
                          aria-label={`Remove follow-up ${index + 1}`}
                          onClick={clickControl}
                          data-action="remove"
                          data-index={index}
                        >
                          Remove
                        </Button>
                      </Box>
                    </Stack>
                  </Box>
                )
              })}
              <Button
                type="button"
                variant="outline"
                disabled={
                  form.processing || form.data.replies.length >= followUpLimit
                }
                onClick={clickControl}
                data-action="add"
              >
                Add follow-up
              </Button>
              <Text tone="muted">
                {form.data.replies.length} / {followUpLimit} follow-ups. Remove
                all follow-ups to clear them.
              </Text>
              {Object.entries(form.errors)
                .filter(([key]) => !/^replies\.\d+$/.test(key))
                .map(([key, error]) => (
                  <Text key={key} tone="destructive" role="alert">
                    {error}
                  </Text>
                ))}
              {requestError && (
                <Text tone="destructive" role="alert">
                  {requestError}
                </Text>
              )}
              <Button
                type="submit"
                disabled={
                  form.processing ||
                  overLimit ||
                  form.data.replies.length > followUpLimit
                }
                loading={form.processing}
              >
                Save follow-ups
              </Button>
            </Stack>
          </Box>
        </Stack>
      </StandalonePage>
    </>
  )
}

export { PostThread as default }

export function ThreadPreview({
  firstEntry,
  replies,
  replyKeys,
}: {
  firstEntry: string
  replies: string[]
  replyKeys: number[]
}) {
  return (
    <Box render={<details />}>
      <summary>Private thread preview</summary>
      <Stack>
        <Text tone="muted">
          This preview includes unsaved follow-ups. It does not show how a
          platform will render the thread.
        </Text>
        <Box render={<ol {...stylex.props(styles.previewList)} />}>
          <Box render={<li />}>
            <Text variant="label">First entry</Text>
            <Box render={<p {...stylex.props(styles.previewBody)} />}>
              {firstEntry}
            </Box>
          </Box>
          {replies.map((body, index) => (
            <Box key={replyKeys[index]} render={<li />}>
              <Text variant="label">Follow-up {index + 1}</Text>
              <Box render={<p {...stylex.props(styles.previewBody)} />}>
                {body.trim() ? body : "No text yet."}
              </Box>
            </Box>
          ))}
        </Box>
      </Stack>
    </Box>
  )
}

export function PasteFollowUps({
  available,
  disabled,
  onAppend,
}: {
  available: number
  disabled: boolean
  onAppend: (replies: string[]) => void
}) {
  const [text, setText] = useState("")

  const [target, setTarget] = useState<
    "paragraphs" | "x" | "bluesky" | "threads"
  >("paragraphs")

  const [error, setError] = useState("")
  const [status, setStatus] = useState("")

  const changeText = useEventCallback(
    (event: ChangeEvent<HTMLTextAreaElement>) => {
      setText(event.currentTarget.value)
      setError("")
      setStatus("")
    },
  )

  const changeTarget = useEventCallback((value: string | null) => {
    if (
      value === "paragraphs" ||
      value === "x" ||
      value === "bluesky" ||
      value === "threads"
    ) {
      setTarget(value)
      setError("")
      setStatus("")
    }
  })

  const add = useEventCallback((event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()

    const batch = splitFollowUps(
      text,
      available,
      target === "paragraphs" ? undefined : target,
    )

    if (batch.error !== undefined) {
      setError(batch.error)

      return
    }

    onAppend(batch.replies)
    setText("")
    setError("")
    setStatus(
      `Added ${batch.replies.length} to the list. Save to keep these changes.`,
    )
  })

  return (
    <Box render={<form onSubmit={add} />}>
      <Stack>
        <Label htmlFor="follow-up-paste">Paste multiple follow-ups</Label>
        <Text id="follow-up-paste-help" tone="muted">
          Leave a blank line between follow-ups. Optional target splitting uses
          estimates, not a publishing check. Review the list before you save.
        </Text>
        <Label htmlFor="follow-up-split-target">Split option</Label>
        <Select value={target} onValueChange={changeTarget} disabled={disabled}>
          <SelectTrigger id="follow-up-split-target">
            <SelectValue>
              {target === "paragraphs"
                ? "Blank lines only"
                : target === "x"
                  ? "X standard estimate"
                  : target === "bluesky"
                    ? "Bluesky estimate"
                    : "Threads estimate"}
            </SelectValue>
          </SelectTrigger>
          <SelectPopup>
            <SelectItem value="paragraphs">Blank lines only</SelectItem>
            <SelectItem value="x">X standard estimate</SelectItem>
            <SelectItem value="bluesky">Bluesky estimate</SelectItem>
            <SelectItem value="threads">Threads estimate</SelectItem>
          </SelectPopup>
        </Select>
        <Textarea
          id="follow-up-paste"
          value={text}
          disabled={disabled}
          aria-invalid={Boolean(error)}
          aria-describedby={`follow-up-paste-help${error ? " follow-up-paste-error" : ""}`}
          onChange={changeText}
        />
        {error && (
          <Text id="follow-up-paste-error" tone="destructive" role="alert">
            {error}
          </Text>
        )}
        <Box>
          <Button type="submit" variant="outline" disabled={disabled}>
            Add to follow-ups
          </Button>
        </Box>
        <output aria-live="polite">{status}</output>
      </Stack>
    </Box>
  )
}

const styles = stylex.create({
  controls: { display: "flex", flexWrap: "wrap", gap: "0.5rem" },
  link: { color: tokens["--foreground"], textDecorationLine: "underline" },
  previewBody: { whiteSpace: "pre-wrap", overflowWrap: "anywhere" },
  previewList: { display: "grid", gap: "1rem" },
})
