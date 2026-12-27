import type { FormEvent } from "react"

import { Head, Link, router } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { useId, useRef, useState } from "react"

import { StandalonePage, standaloneStyles } from "@/components/standalone-page"
import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Heading } from "@/components/ui/heading"
import { Label } from "@/components/ui/label"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { Textarea } from "@/components/ui/textarea"
import { useEventCallback } from "@/hooks/use-event-callback"
import { tokens } from "@/styles/tokens.stylex"

interface DraftImage {
  id: string
  altText: string
  url: string
}

interface Props {
  workspaceId: string
  postId: string
  revision: number
  images: DraftImage[]
}

type Errors = Record<string, string>

type ImageChange =
  | { kind: "upload"; image: File; altText: string }
  | { kind: "edit"; id: string; altText: string }
  | { kind: "remove"; id: string }

type ImageVisitOptions = NonNullable<Parameters<typeof router.post>[2]>

type ImageVisitPage = Parameters<NonNullable<ImageVisitOptions["onSuccess"]>>[0]

function confirmedImageChange(page: ImageVisitPage, revision: number) {
  const savedRevision = page.props.revision

  return (
    page.component === "posts/images" &&
    Number.isSafeInteger(savedRevision) &&
    Number(savedRevision) > revision
  )
}

function afterImageSave(
  revision: number,
  refreshRequired: () => void,
  saved?: HTMLFormElement,
) {
  return function confirm(page: ImageVisitPage) {
    if (!confirmedImageChange(page, revision)) {
      refreshRequired()

      return
    }

    saved?.reset()
  }
}

function afterImageRefresh(refreshed: () => void, refreshRequired: () => void) {
  return function confirm(page: ImageVisitPage) {
    if (page.component === "posts/images") refreshed()
    else refreshRequired()
  }
}

function sendImageChange(
  path: string,
  action: ImageChange,
  revision: number,
  options: ImageVisitOptions,
) {
  if (action.kind === "upload") {
    router.post(
      path,
      { image: action.image, altText: action.altText, revision },
      options,
    )

    return
  }

  const member = `${path}/${encodeURIComponent(action.id)}`

  if (action.kind === "edit") {
    router.patch(member, { altText: action.altText, revision }, options)
  } else {
    router.delete(member, { ...options, data: { revision } })
  }
}

function focusInvalidImageField(errors: Errors, form?: HTMLFormElement) {
  if (errors.image)
    form?.querySelector<HTMLInputElement>('[name="image"]')?.focus()
  else if (errors.altText)
    form?.querySelector<HTMLTextAreaElement>('[name="altText"]')?.focus()
}

export function useImageRequestStatus() {
  const lock = useRef(false)
  const [pending, setPending] = useState(false)
  const [needsRefresh, setNeedsRefresh] = useState(false)
  const [errors, setErrors] = useState<Errors>({})

  function begin() {
    if (lock.current) return false

    lock.current = true
    setPending(true)
    setErrors({})

    return true
  }

  function finish() {
    lock.current = false
    setPending(false)
  }

  function requireRefresh() {
    setNeedsRefresh(true)
    setErrors({
      request: "Could not confirm the change. Refresh before trying again.",
    })

    return false
  }

  return {
    begin,
    finish,
    requireRefresh,
    pending,
    errors,
    needsRefresh,
    setErrors,
    setNeedsRefresh,
  }
}

export function useImageChanges(path: string, revision: number) {
  const request = useImageRequestStatus()
  const [errorId, setErrorId] = useState<string | null>(null)

  const refresh = useEventCallback(() => {
    if (!request.begin()) return

    router.reload({
      onSuccess: afterImageRefresh(
        () => request.setNeedsRefresh(false),
        request.requireRefresh,
      ),
      onHttpException: request.requireRefresh,
      onNetworkError: request.requireRefresh,
      onFinish: request.finish,
    })
  })

  const change = useEventCallback(
    (action: ImageChange, form?: HTMLFormElement) => {
      if (request.needsRefresh || !request.begin()) return

      setErrorId(action.kind === "upload" ? null : action.id)

      sendImageChange(path, action, revision, {
        preserveScroll: true,
        preserveState: true,
        onSuccess: afterImageSave(
          revision,
          request.requireRefresh,
          action.kind === "upload" ? form : undefined,
        ),
        onError: (nextErrors) => {
          request.setErrors(nextErrors)
          request.setNeedsRefresh(Boolean(nextErrors.revision))
          focusInvalidImageField(nextErrors, form)
        },
        onCancel: request.requireRefresh,
        onHttpException: request.requireRefresh,
        onNetworkError: request.requireRefresh,
        onFinish: request.finish,
      })
    },
  )

  return {
    change,
    refresh,
    pending: request.pending,
    needsRefresh: request.needsRefresh,
    errors: request.errors,
    errorId,
  }
}

export function PostImages({ workspaceId, postId, revision, images }: Props) {
  const posts = `/workspaces/${encodeURIComponent(workspaceId)}/posts`

  const edits = useImageChanges(
    `${posts}/${encodeURIComponent(postId)}/images`,
    revision,
  )

  const disabled = edits.pending || edits.needsRefresh

  return (
    <>
      <Head title="Draft images | Social">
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
                Draft images
              </h1>
            }
            xstyle={standaloneStyles.title}
          />
          <Text tone="muted">
            These images are private. Adding an image does not send it to a
            social account or include it in a public preview.
          </Text>
          <output aria-live="polite">
            {edits.pending ? "Updating images…" : ""}
          </output>
          {(edits.errors.revision ?? edits.errors.request) && (
            <Text role="alert" tone="destructive">
              {edits.errors.revision ?? edits.errors.request}
            </Text>
          )}
          {edits.needsRefresh && (
            <Box>
              <Text>
                Refresh and review the current images before you try again.
              </Text>
              <Button
                type="button"
                variant="outline"
                onClick={edits.refresh}
                disabled={edits.pending}
              >
                Refresh latest version
              </Button>
            </Box>
          )}
          <ImageUpload
            disabled={disabled || images.length >= 4}
            errors={edits.errorId === null ? edits.errors : undefined}
            change={edits.change}
          />
          {images.length === 0 && <Text>No images attached.</Text>}
          {images.map((image, index) => (
            <ImageCard
              key={image.id}
              image={image}
              position={index + 1}
              disabled={disabled}
              altError={
                edits.errorId === image.id ? edits.errors?.altText : undefined
              }
              change={edits.change}
            />
          ))}
        </Stack>
      </StandalonePage>
    </>
  )
}

function readAltText(data: FormData) {
  const value = data.get("altText")

  return value instanceof File ? "" : (value ?? "")
}

export function ImageUpload({
  disabled,
  errors,
  change,
}: {
  disabled: boolean
  errors?: Errors
  change: (action: ImageChange, form?: HTMLFormElement) => void
}) {
  const id = useId()

  const upload = useEventCallback((event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()

    const form = event.currentTarget
    const data = new FormData(form)
    const image = data.get("image")

    if (image instanceof File && image.size > 0) {
      change({ kind: "upload", image, altText: readAltText(data) }, form)
    }
  })

  return (
    <Box render={<form onSubmit={upload} />}>
      <Stack>
        <Label htmlFor={`${id}-image`}>Image</Label>
        <input
          id={`${id}-image`}
          name="image"
          type="file"
          required
          accept="image/png,image/jpeg,image/webp"
          aria-invalid={Boolean(errors?.image)}
          aria-describedby={`${id}-help${errors?.image ? ` ${id}-error` : ""}`}
        />
        <Text id={`${id}-help`} tone="muted">
          PNG, JPEG, or WebP. Each image can be up to 2 MiB and 4096 pixels wide
          and high. A draft can have up to four images.
        </Text>
        {errors?.image && (
          <Text id={`${id}-error`} role="alert" tone="destructive">
            {errors?.image}
          </Text>
        )}
        <AltTextField error={errors?.altText} />
        <Button type="submit" disabled={disabled}>
          Add image
        </Button>
      </Stack>
    </Box>
  )
}

export function ImageCard({
  image,
  position,
  disabled,
  altError,
  change,
}: {
  image: DraftImage
  position: number
  disabled: boolean
  altError?: string
  change: (action: ImageChange, form?: HTMLFormElement) => void
}) {
  const titleId = useId()

  const save = useEventCallback((event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()

    const form = event.currentTarget
    const altText = readAltText(new FormData(form))

    change({ kind: "edit", id: image.id, altText }, form)
  })

  const remove = useEventCallback(() =>
    change({ kind: "remove", id: image.id }),
  )

  return (
    <Box
      render={
        <section
          aria-labelledby={titleId}
          {...stylex.props(styles.imageSection)}
        />
      }
    >
      <Stack>
        <Heading render={<h2 id={titleId}>Image {position}</h2>} />
        <img
          src={image.url}
          alt={image.altText}
          {...stylex.props(styles.image)}
        />
        <Box render={<form onSubmit={save} />}>
          <Stack>
            <AltTextField value={image.altText} error={altError} />
            <Button type="submit" disabled={disabled}>
              Save alternative text
            </Button>
          </Stack>
        </Box>
        <Box>
          <Button
            type="button"
            variant="outline"
            disabled={disabled}
            onClick={remove}
            aria-label={`Remove image ${position}`}
          >
            Remove image
          </Button>
        </Box>
      </Stack>
    </Box>
  )
}

export function AltTextField({
  value,
  error,
}: {
  value?: string
  error?: string
}) {
  const id = useId()

  return (
    <Box>
      <Label htmlFor={id}>Alternative text (optional)</Label>
      <Textarea
        key={value}
        id={id}
        name="altText"
        defaultValue={value}
        maxLength={500}
        aria-invalid={Boolean(error)}
        aria-describedby={error ? `${id}-error` : undefined}
      />
      {error && (
        <Text id={`${id}-error`} role="alert" tone="destructive">
          {error}
        </Text>
      )}
    </Box>
  )
}

export { PostImages as default }

const styles = stylex.create({
  link: { color: tokens["--foreground"], textDecorationLine: "underline" },
  imageSection: {
    borderTop: `1px solid ${tokens["--border"]}`,
    paddingBlockStart: "1rem",
  },
  image: { maxInlineSize: "100%", maxBlockSize: "24rem", objectFit: "contain" },
})
