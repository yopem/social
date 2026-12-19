import type { ComponentProps } from "react"

import * as stylex from "@stylexjs/stylex"

import type { StyleXComponentProps } from "@/lib/stylex"

import { mergeStylexProps, stylexProps } from "@/lib/stylex"
import { tokens } from "@/styles/tokens.stylex"

const styles = stylex.create({
  root: {
    alignItems: "center",
    display: "flex",
    flex: 1,
    flexDirection: "column",
    gap: "1.5rem",
    justifyContent: "center",

    paddingBlock: { default: "3rem", "@media (min-width: 768px)": "5rem" },
    paddingInline: "1.5rem",
    textAlign: "center",
    textWrap: "balance",
  },
  header: {
    alignItems: "center",
    display: "flex",
    flexDirection: "column",
    maxInlineSize: "24rem",
    textAlign: "center",
  },
  mediaRoot: { marginBlockEnd: "1.5rem", position: "relative" },
  media: {
    alignItems: "center",
    display: "flex",
    flexShrink: 0,
    justifyContent: "center",
  },
  mediaDefault: { backgroundColor: "transparent" },
  mediaIcon: {
    backgroundColor: tokens["--card"],
    blockSize: "2.25rem",
    borderColor: tokens["--border"],
    borderRadius: tokens["--radius"],
    borderStyle: "solid",
    borderWidth: 1,
    boxShadow: tokens["--shadow-sm"],
    color: tokens["--foreground"],
    inlineSize: "2.25rem",
    position: "relative",
  },
  back: {
    bottom: 1,
    pointerEvents: "none",
    position: "absolute",
    transform: "translateX(-0.125rem) rotate(-10deg) scale(.84)",
    transformOrigin: "bottom left",
  },
  front: {
    bottom: 1,
    pointerEvents: "none",
    position: "absolute",
    transform: "translateX(0.125rem) rotate(10deg) scale(.84)",
    transformOrigin: "bottom right",
  },
  title: {
    fontFamily: tokens["--font-heading"],
    fontSize: "1.25rem",
    fontWeight: 400,
  },
  description: {
    color: tokens["--muted-foreground"],
    fontSize: "0.875rem",
    marginBlockStart: "0.25rem",
  },
  content: {
    alignItems: "center",
    display: "flex",
    flexDirection: "column",
    fontSize: "0.875rem",
    gap: "1rem",
    inlineSize: "100%",
    maxInlineSize: "24rem",

    textWrap: "balance",
  },
})

const mediaVariantStyles = {
  default: styles.mediaDefault,
  icon: styles.mediaIcon,
} as const

export function Empty({
  xstyle: consumerXstyle,
  className,
  ...restProps
}: StyleXComponentProps<ComponentProps<"div">>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <div
      data-slot="empty"
      {...mergeStylexProps(stylexProps(className, styles.root, xstyle), props)}
    />
  )
}

export function EmptyHeader({
  xstyle: consumerXstyle,
  className,
  ...restProps
}: StyleXComponentProps<ComponentProps<"div">>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <div
      data-slot="empty-header"
      {...mergeStylexProps(
        stylexProps(className, styles.header, xstyle),
        props,
      )}
    />
  )
}

export function EmptyMedia({
  xstyle: consumerXstyle,
  className,
  variant = "default",
  ...restProps
}: StyleXComponentProps<
  ComponentProps<"div">,
  {
    variant?: keyof typeof mediaVariantStyles
  }
>) {
  const props = restProps
  const xstyle = consumerXstyle

  const mediaStyle = mediaVariantStyles[variant]

  return (
    <div
      data-slot="empty-media"
      data-variant={variant}
      {...mergeStylexProps(
        stylexProps(className, styles.mediaRoot, xstyle),
        props,
      )}
    >
      {variant === "icon" ? (
        <>
          <div
            aria-hidden="true"
            {...stylexProps(className, styles.media, mediaStyle, styles.back)}
          />
          <div
            aria-hidden="true"
            {...stylexProps(className, styles.media, mediaStyle, styles.front)}
          />
        </>
      ) : null}
      <div {...stylexProps(className, styles.media, mediaStyle)} {...props} />
    </div>
  )
}

export function EmptyTitle({
  xstyle: consumerXstyle,
  className,
  ...restProps
}: StyleXComponentProps<ComponentProps<"div">>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <div
      data-slot="empty-title"
      {...mergeStylexProps(stylexProps(className, styles.title, xstyle), props)}
    />
  )
}

export function EmptyDescription({
  xstyle: consumerXstyle,
  className,
  ...restProps
}: StyleXComponentProps<ComponentProps<"p">>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <div
      data-slot="empty-description"
      {...mergeStylexProps(
        stylexProps(className, styles.description, xstyle),
        props,
      )}
    />
  )
}

export function EmptyContent({
  xstyle: consumerXstyle,
  className,
  ...restProps
}: StyleXComponentProps<ComponentProps<"div">>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <div
      data-slot="empty-content"
      {...mergeStylexProps(
        stylexProps(className, styles.content, xstyle),
        props,
      )}
    />
  )
}
