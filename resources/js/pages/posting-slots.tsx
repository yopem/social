import type { ChangeEvent, FormEvent } from "react"

import { Head, Link, useForm } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { ArrowLeftIcon } from "lucide-react"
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
import { Input } from "@/components/ui/input"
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
import { formatTime, useTimeFormat } from "@/lib/time-preference"
import { tokens } from "@/styles/tokens.stylex"

interface Workspace {
  id: string
  name: string
  timezone: string
}

interface Slot {
  id: string
  weekday: number
  time: string
  status: "active" | "draft" | "in_trash"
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

export function SlotForm({
  path,
  slot,
  onClose,
}: {
  path: string
  slot?: Slot
  onClose: () => void
}) {
  const id = useId()
  const weekdayRef = useRef<HTMLButtonElement>(null)
  const timeRef = useRef<HTMLInputElement>(null)
  const statusRef = useRef<HTMLButtonElement>(null)

  const form = useForm({
    weekday: slot?.weekday ?? 0,
    time: slot?.time ?? "",
    status: slot?.status === "active" ? "active" : "draft",
  })

  const submit = useEventCallback((event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()

    const options = {
      preserveScroll: true,
      onError: (errors: Record<string, string>) => {
        if (errors.weekday) weekdayRef.current?.focus()
        else if (errors.time) timeRef.current?.focus()
        else if (errors.status) statusRef.current?.focus()
      },
      onSuccess: onClose,
    }

    if (slot) form.patch(`/slots/${encodeURIComponent(slot.id)}`, options)
    else form.post(path, options)
  })

  const changeTime = useEventCallback((event: ChangeEvent<HTMLInputElement>) =>
    form.setData("time", event.target.value),
  )

  const changeWeekday = useEventCallback((value: string | null) => {
    if (value !== null) form.setData("weekday", Number(value))
  })

  const changeStatus = useEventCallback((value: string | null) => {
    if (value !== null) form.setData("status", value)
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
      <Heading
        render={<h2 id={`${id}-title`}>{slot ? "Edit slot" : "New slot"}</h2>}
      />
      <Box render={<form onSubmit={submit} {...stylex.props(styles.form)} />}>
        <Box render={<div {...stylex.props(styles.field)} />}>
          <Label htmlFor={`${id}-weekday`}>Day</Label>
          <Select
            value={String(form.data.weekday)}
            onValueChange={changeWeekday}
          >
            <SelectTrigger
              id={`${id}-weekday`}
              ref={weekdayRef}
              aria-invalid={Boolean(form.errors.weekday)}
              aria-describedby={
                form.errors.weekday ? `${id}-weekday-error` : undefined
              }
            >
              <SelectValue>{weekdays[form.data.weekday]}</SelectValue>
            </SelectTrigger>
            <SelectPopup>
              {weekdays.map((day, index) => (
                <SelectItem key={day} value={String(index)}>
                  {day}
                </SelectItem>
              ))}
            </SelectPopup>
          </Select>
          {form.errors.weekday && (
            <Text id={`${id}-weekday-error`} role="alert" tone="destructive">
              {form.errors.weekday}
            </Text>
          )}
        </Box>
        <Box render={<div {...stylex.props(styles.field)} />}>
          <Label htmlFor={`${id}-time`}>Time</Label>
          <Input
            id={`${id}-time`}
            ref={timeRef}
            name="time"
            type="time"
            value={form.data.time}
            onChange={changeTime}
            required
            aria-invalid={Boolean(form.errors.time)}
            aria-describedby={form.errors.time ? `${id}-time-error` : undefined}
          />
          {form.errors.time && (
            <Text id={`${id}-time-error`} role="alert" tone="destructive">
              {form.errors.time}
            </Text>
          )}
        </Box>
        <Box render={<div {...stylex.props(styles.field)} />}>
          <Label htmlFor={`${id}-status`}>Status</Label>
          <Select value={form.data.status} onValueChange={changeStatus}>
            <SelectTrigger
              id={`${id}-status`}
              ref={statusRef}
              aria-invalid={Boolean(form.errors.status)}
              aria-describedby={
                form.errors.status ? `${id}-status-error` : undefined
              }
            >
              <SelectValue>
                {form.data.status === "active" ? "Active" : "Draft"}
              </SelectValue>
            </SelectTrigger>
            <SelectPopup>
              <SelectItem value="active">Active</SelectItem>
              <SelectItem value="draft">Draft</SelectItem>
            </SelectPopup>
          </Select>
          {form.errors.status && (
            <Text id={`${id}-status-error`} role="alert" tone="destructive">
              {form.errors.status}
            </Text>
          )}
        </Box>
        <Box render={<div {...stylex.props(styles.actions)} />}>
          <Button
            type="submit"
            disabled={form.processing}
            loading={form.processing}
          >
            {slot ? "Save changes" : "Create slot"}
          </Button>
          <Button
            type="button"
            variant="outline"
            onClick={onClose}
            disabled={form.processing}
          >
            Cancel
          </Button>
        </Box>
        <output aria-live="polite">
          {form.processing ? "Saving slot…" : ""}
        </output>
      </Box>
    </Box>
  )
}

export function SlotCard({
  slot,
  onEdit,
  editing,
}: {
  slot: Slot
  onEdit: (slot: Slot) => void
  editing: boolean
}) {
  const [confirmOpen, setConfirmOpen] = useState(false)
  const timeFormat = useTimeFormat()
  const form = useForm({ time: "", status: "" })
  const url = `/slots/${encodeURIComponent(slot.id)}`

  const options = {
    preserveScroll: true,
    onSuccess: () => setConfirmOpen(false),
  }

  const edit = useEventCallback(() => onEdit(slot))
  const trash = useEventCallback(() => form.post(`${url}/trash`, options))
  const restore = useEventCallback(() => form.post(`${url}/restore`, options))
  const destroy = useEventCallback(() => form.delete(url, options))

  return (
    <Box render={<li {...stylex.props(styles.card)} />}>
      <Heading
        render={
          <h3>
            {weekdays[slot.weekday]} at {formatTime(slot.time, timeFormat)}
          </h3>
        }
      />
      <Badge variant="secondary">
        {slot.status === "in_trash"
          ? "In trash"
          : slot.status === "active"
            ? "Active"
            : "Draft"}
      </Badge>
      <Box render={<div {...stylex.props(styles.actions)} />}>
        {slot.status !== "in_trash" ? (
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
              onClick={trash}
              disabled={form.processing || editing}
            >
              Move to trash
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
              Restore as draft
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
                Delete permanently
              </DialogTrigger>
              <DialogPopup>
                <DialogHeader>
                  <DialogTitle>Delete this slot permanently?</DialogTitle>
                  <DialogDescription>
                    This removes the {weekdays[slot.weekday]}{" "}
                    {formatTime(slot.time, timeFormat)} slot. This cannot be
                    undone.
                  </DialogDescription>
                </DialogHeader>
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
                    type="button"
                    variant="destructive"
                    onClick={destroy}
                    disabled={form.processing}
                    loading={form.processing}
                  >
                    Delete permanently
                  </Button>
                </DialogFooter>
                {form.errors.status && (
                  <Text role="alert" tone="destructive">
                    {form.errors.status}
                  </Text>
                )}
              </DialogPopup>
            </Dialog>
          </>
        )}
      </Box>
      {form.errors.time && (
        <Text role="alert" tone="destructive">
          {form.errors.time}
        </Text>
      )}
      {form.errors.status && !confirmOpen && (
        <Text role="alert" tone="destructive">
          {form.errors.status}
        </Text>
      )}
      <output aria-live="polite">
        {form.processing ? "Updating slot…" : ""}
      </output>
    </Box>
  )
}

export function PostingSlots({
  workspace,
  slots,
}: {
  workspace: Workspace
  slots: Slot[]
}) {
  const path = `/workspaces/${encodeURIComponent(workspace.id)}/slots`
  const [editor, setEditor] = useState<Slot | "new" | null>(null)
  const openNew = useEventCallback(() => setEditor("new"))
  const closeEditor = useEventCallback(() => setEditor(null))
  const editSlot = useEventCallback((slot: Slot) => setEditor(slot))
  const current = slots.filter((slot) => slot.status !== "in_trash")
  const trashed = slots.filter((slot) => slot.status === "in_trash")

  return (
    <>
      <Head title={`Posting slots · ${workspace.name} | Social`}>
        <meta name="robots" content="noindex" />
      </Head>
      <StandalonePage titleId="page-heading">
        <Box render={<div {...stylex.props(styles.page)} />}>
          <Link
            href={`/workspaces/${encodeURIComponent(workspace.id)}`}
            {...stylex.props(styles.back)}
          >
            <ArrowLeftIcon aria-hidden="true" size={16} /> Back to workspace
          </Link>
          <Box>
            <Text tone="muted">{workspace.name}</Text>
            <Heading
              render={
                <h1 id="page-heading" tabIndex={-1}>
                  Posting slots
                </h1>
              }
            />
            <Text tone="muted">
              Recurring weekly times in {workspace.timezone}.
            </Text>
          </Box>
          <Box>
            <Button type="button" onClick={openNew} disabled={editor !== null}>
              New slot
            </Button>
          </Box>
          {editor !== null && (
            <SlotForm
              key={editor === "new" ? "new" : editor.id}
              path={path}
              slot={editor === "new" ? undefined : editor}
              onClose={closeEditor}
            />
          )}
          <Box
            render={
              <section
                {...stylex.props(styles.section)}
                aria-labelledby="current-slots"
              />
            }
          >
            <Heading render={<h2 id="current-slots">Weekly slots</h2>} />
            {current.length === 0 ? (
              <Text tone="muted">No weekly slots yet.</Text>
            ) : (
              <Box render={<ul {...stylex.props(styles.list)} />}>
                {current.map((slot) => (
                  <SlotCard
                    key={slot.id}
                    slot={slot}
                    onEdit={editSlot}
                    editing={editor !== null}
                  />
                ))}
              </Box>
            )}
          </Box>
          <Box
            render={
              <section
                {...stylex.props(styles.section)}
                aria-labelledby="trash-slots"
              />
            }
          >
            <Heading render={<h2 id="trash-slots">Trash</h2>} />
            {trashed.length === 0 ? (
              <Text tone="muted">Trash is empty.</Text>
            ) : (
              <Box render={<ul {...stylex.props(styles.list)} />}>
                {trashed.map((slot) => (
                  <SlotCard
                    key={slot.id}
                    slot={slot}
                    onEdit={editSlot}
                    editing={editor !== null}
                  />
                ))}
              </Box>
            )}
          </Box>
        </Box>
      </StandalonePage>
    </>
  )
}

export { PostingSlots as default }

const styles = stylex.create({
  page: { display: "grid", gap: "1.75rem" },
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
  section: { display: "grid", gap: "1rem" },
  editor: {
    backgroundColor: tokens["--muted"],
    border: `1px solid ${tokens["--border"]}`,
    borderRadius: tokens["--radius-lg"],
    display: "grid",
    gap: "1rem",
    padding: "1.25rem",
  },
  form: { display: "grid", gap: "1rem" },
  field: { display: "grid", gap: "0.375rem" },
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
    gap: "0.75rem",
    justifyItems: "start",
    padding: "1.25rem",
  },
  actions: { display: "flex", flexWrap: "wrap", gap: "0.5rem" },
})
