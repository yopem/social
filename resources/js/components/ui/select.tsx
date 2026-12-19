"use client"

import type { ButtonHTMLAttributes } from "react"

import { mergeProps } from "@base-ui/react/merge-props"
import { Select as SelectPrimitive } from "@base-ui/react/select"
import { useRender } from "@base-ui/react/use-render"
import * as stylex from "@stylexjs/stylex"
import { clsx } from "clsx"
import {
  ChevronDownIcon,
  ChevronsUpDownIcon,
  ChevronUpIcon,
} from "lucide-react"

import type { StyleXComponentProps } from "@/lib/stylex"

import {
  isCallback,
  isString,
  mergeStylexProps,
  stylexProps,
} from "@/lib/stylex"
import { tokens } from "@/styles/tokens.stylex"

export const selectSlotStyles = stylex.create({
  icon: {
    blockSize: { default: "1.125rem", "@media (min-width: 640px)": "1rem" },
    inlineSize: { default: "1.125rem", "@media (min-width: 640px)": "1rem" },
    flexShrink: 0,
    pointerEvents: "none",
  },
})

const styles = stylex.create({
  trigger: {
    lineHeight: "1.25rem",
    alignItems: "center",
    backgroundClip: "padding-box",
    backgroundColor: tokens["--control-background"],
    borderColor: {
      default: tokens["--input"],
      ":focus-visible": tokens["--ring"],
      "[aria-invalid]":
        "color-mix(in oklab, var(--destructive, currentColor) 36%, transparent)",
    },
    borderRadius: tokens["--radius"],
    borderStyle: "solid",
    borderWidth: 1,
    boxShadow: {
      default: tokens["--shadow-sm"],
      ":focus-visible": `0 0 0 3px color-mix(in oklab, var(--ring, currentColor) 24%, transparent)`,
      "[data-pressed]": "none",
    },
    color: tokens["--foreground"],
    display: "inline-flex",
    fontSize: "0.875rem",
    fontWeight: 450,
    gap: "0.5rem",
    inlineSize: "100%",
    justifyContent: "space-between",
    minBlockSize: {
      default: "2.5rem",
      "@media (min-width: 640px)": "2.5rem",
    },
    minInlineSize: "9rem",
    outline: "none",
    paddingBlock: "0.5rem",
    paddingInline: "0.75rem",
    position: "relative",
    textAlign: "start",
    transitionProperty: "box-shadow",
    userSelect: "none",
    opacity: {
      default: null,
      "[data-disabled]": 0.64,
    },
    pointerEvents: {
      default: null,
      "[data-disabled]": "none",
    },
    "::after": {
      content: {
        default: null,
        "@media (pointer: coarse)": '""',
      },
      minBlockSize: {
        default: null,
        "@media (pointer: coarse)": "2.75rem",
      },
      position: {
        default: null,
        "@media (pointer: coarse)": "absolute",
      },
      inlineSize: {
        default: null,
        "@media (pointer: coarse)": "100%",
      },
    },
  },
  triggerLarge: {
    minBlockSize: "3rem",
  },
  triggerSmall: {
    gap: "0.375rem",
    minBlockSize: "2rem",
    paddingBlock: "0.25rem",
    paddingInline: "calc(0.625rem - 1px)",
  },
  button: { minInlineSize: 0 },
  buttonValue: {
    flex: 1,
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
  },
  value: {
    flex: 1,
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
    "[data-placeholder]": { color: tokens["--muted-foreground"] },
  },
  triggerIcon: {
    blockSize: { default: "1.125rem", "@media (min-width: 640px)": "1rem" },
    inlineSize: { default: "1.125rem", "@media (min-width: 640px)": "1rem" },
    marginInlineEnd: "-0.25rem",
    opacity: 0.8,
  },
  positioner: { userSelect: "none", zIndex: 50 },
  popup: {
    color: tokens["--foreground"],
    outline: "none",
    transformOrigin: "var(--transform-origin)",
  },
  scrollArrow: {
    alignItems: "center",
    blockSize: "1.5rem",
    cursor: "default",
    display: "flex",
    inlineSize: "100%",
    justifyContent: "center",
    position: "relative",
    zIndex: 50,
  },
  scrollUp: { insetBlockStart: 0 },
  scrollDown: { insetBlockEnd: 0 },
  arrowIcon: {
    blockSize: { default: "1.125rem", "@media (min-width: 640px)": "1rem" },
    inlineSize: { default: "1.125rem", "@media (min-width: 640px)": "1rem" },
    position: "relative",
  },
  popupSurface: {
    backgroundClip: "padding-box",
    backgroundColor: tokens["--popover"],
    blockSize: "100%",
    borderRadius: tokens["--radius"],
    boxShadow: tokens["--shadow-md"],
    minInlineSize: "var(--anchor-width)",
    position: "relative",
  },
  list: {
    maxBlockSize: "var(--available-height)",
    overflowY: "auto",
    padding: "0.25rem",
  },
  item: {
    minInlineSize: {
      default: null,
      ':is([data-slot="select-positioner"][data-side="none"] [data-slot="select-item"])':
        "calc(var(--anchor-width) + 1.25rem)",
    },
    alignItems: "center",
    borderRadius: tokens["--radius-sm"],
    cursor: "default",
    display: "grid",
    fontSize: "0.875rem",
    fontWeight: 450,
    gap: "0.5rem",
    gridTemplateColumns: "1rem 1fr",
    lineHeight: "1.25rem",
    minBlockSize: "2rem",
    outline: "none",
    paddingBlock: "0.375rem",
    paddingInline: "0.5rem",
    backgroundColor: {
      default: null,
      "[data-highlighted]": tokens["--accent"],
      "[data-selected]": tokens["--accent-solid"],
      "[data-selected][data-highlighted]": tokens["--accent-solid"],
    },
    color: {
      default: null,
      "[data-highlighted]": tokens["--accent-foreground"],
      "[data-selected]": tokens["--accent-solid-foreground"],
      "[data-selected][data-highlighted]": tokens["--accent-solid-foreground"],
    },
    opacity: {
      default: null,
      "[data-disabled]": 0.64,
    },
    pointerEvents: {
      default: null,
      "[data-disabled]": "none",
    },
  },
  itemIndicator: { gridColumnStart: 1 },
  itemText: { gridColumnStart: 2 },
  separator: {
    backgroundColor: tokens["--border"],
    blockSize: 1,
    marginBlock: "0.25rem",
    marginInline: "0.5rem",
  },
  label: {
    marginBlockEnd: {
      default: null,
      ':not([data-slot="field"] *)': "0.5rem",
    },
    alignItems: "center",
    color: tokens["--foreground"],
    cursor: "default",
    display: "inline-flex",
    fontSize: {
      default: "1rem",
      "@media (min-width: 640px)": "0.875rem",
    },
    fontWeight: 500,
    gap: "0.5rem",
    lineHeight: {
      default: "1.125rem",
      "@media (min-width: 640px)": "1rem",
    },
  },
  groupLabel: {
    color: tokens["--muted-foreground"],
    fontSize: "0.75rem",
    fontWeight: 500,
    paddingBlock: "0.375rem",
    paddingInline: "0.5rem",
  },
})

const sizeStyles = {
  default: null,
  lg: styles.triggerLarge,
  sm: styles.triggerSmall,
} as const

type SelectSize = keyof typeof sizeStyles

export const Select: typeof SelectPrimitive.Root = SelectPrimitive.Root

export function selectTriggerVariants({
  className,
  size = "default",
}: { className?: string; size?: SelectSize | null } = {}) {
  return clsx(
    stylex.props(styles.trigger, sizeStyles[size ?? "default"]).className,
    className,
  )
}

export const selectTriggerIconClassName = stylex.props(
  styles.triggerIcon,
).className

export type SelectButtonProps = StyleXComponentProps<
  useRender.ComponentProps<"button">,
  {
    size?: SelectSize | null
  }
>

export function SelectButton({
  xstyle: consumerXstyle,
  className,
  size,
  render,
  children,
  ...restProps
}: StyleXComponentProps<SelectButtonProps>) {
  const props = restProps
  const xstyle = consumerXstyle

  const typeValue: ButtonHTMLAttributes<HTMLButtonElement>["type"] = render
    ? undefined
    : "button"

  const defaultProps = {
    children: (
      <>
        <span {...stylex.props(styles.buttonValue)}>{children}</span>
        <ChevronsUpDownIcon className={selectTriggerIconClassName} />
      </>
    ),
    ...stylexProps(
      className,
      styles.trigger,
      sizeStyles[size ?? "default"],
      styles.button,
      xstyle,
    ),
    "data-slot": "select-button",
    type: typeValue,
  }

  return useRender({
    defaultTagName: "button",
    props: mergeProps<"button">(defaultProps, props),
    render,
  })
}

export function SelectTrigger({
  xstyle: consumerXstyle,
  className,
  size = "default",
  children,
  ...restProps
}: StyleXComponentProps<
  SelectPrimitive.Trigger.Props,
  { size?: SelectSize | null }
>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <SelectPrimitive.Trigger
      data-slot="select-trigger"
      {...mergeStylexProps(
        stylexProps(
          className,
          styles.trigger,
          sizeStyles[size ?? "default"],
          xstyle,
        ),
        props,
      )}
    >
      {children}
      <SelectPrimitive.Icon data-slot="select-icon">
        <ChevronsUpDownIcon className={selectTriggerIconClassName} />
      </SelectPrimitive.Icon>
    </SelectPrimitive.Trigger>
  )
}

export function SelectValue({
  xstyle: consumerXstyle,
  className,
  ...restProps
}: StyleXComponentProps<SelectPrimitive.Value.Props>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <SelectPrimitive.Value
      data-slot="select-value"
      {...mergeStylexProps(stylexProps(className, styles.value, xstyle), props)}
    />
  )
}

export function SelectPopup({
  xstyle: consumerXstyle,
  className,
  children,
  side = "bottom",
  sideOffset = 4,
  align = "start",
  alignOffset = 0,
  alignItemWithTrigger = true,
  anchor,
  portalProps,
  ...restProps
}: StyleXComponentProps<
  SelectPrimitive.Popup.Props,
  {
    portalProps?: SelectPrimitive.Portal.Props
    side?: SelectPrimitive.Positioner.Props["side"]
    sideOffset?: SelectPrimitive.Positioner.Props["sideOffset"]
    align?: SelectPrimitive.Positioner.Props["align"]
    alignOffset?: SelectPrimitive.Positioner.Props["alignOffset"]
    alignItemWithTrigger?: SelectPrimitive.Positioner.Props["alignItemWithTrigger"]
    anchor?: SelectPrimitive.Positioner.Props["anchor"]
  }
>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <SelectPrimitive.Portal {...portalProps}>
      <SelectPrimitive.Positioner
        align={align}
        alignItemWithTrigger={alignItemWithTrigger}
        alignOffset={alignOffset}
        anchor={anchor}
        {...stylex.props(styles.positioner)}
        data-slot="select-positioner"
        side={side}
        sideOffset={sideOffset}
      >
        <SelectPrimitive.Popup
          data-slot="select-popup"
          {...mergeStylexProps(
            stylexProps(
              isCallback(className) ? className : undefined,
              styles.popup,
              xstyle,
            ),
            props,
          )}
        >
          <SelectPrimitive.ScrollUpArrow
            {...stylex.props(styles.scrollArrow, styles.scrollUp)}
            data-slot="select-scroll-up-arrow"
          >
            <ChevronUpIcon {...stylex.props(styles.arrowIcon)} />
          </SelectPrimitive.ScrollUpArrow>
          <div {...stylex.props(styles.popupSurface)}>
            <SelectPrimitive.List
              {...stylexProps(
                isString(className) ? className : undefined,
                styles.list,
              )}
              data-slot="select-list"
            >
              {children}
            </SelectPrimitive.List>
          </div>
          <SelectPrimitive.ScrollDownArrow
            {...stylex.props(styles.scrollArrow, styles.scrollDown)}
            data-slot="select-scroll-down-arrow"
          >
            <ChevronDownIcon {...stylex.props(styles.arrowIcon)} />
          </SelectPrimitive.ScrollDownArrow>
        </SelectPrimitive.Popup>
      </SelectPrimitive.Positioner>
    </SelectPrimitive.Portal>
  )
}

export function SelectItem({
  xstyle: consumerXstyle,
  className,
  children,
  ...restProps
}: StyleXComponentProps<SelectPrimitive.Item.Props>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <SelectPrimitive.Item
      data-slot="select-item"
      {...mergeStylexProps(stylexProps(className, styles.item, xstyle), props)}
    >
      <SelectPrimitive.ItemIndicator {...stylex.props(styles.itemIndicator)}>
        <svg
          {...stylex.props(selectSlotStyles.icon)}
          aria-hidden="true"
          fill="none"
          height="24"
          stroke="currentColor"
          strokeLinecap="round"
          strokeLinejoin="round"
          strokeWidth="2"
          viewBox="0 0 24 24"
          width="24"
          xmlns="http://www.w3.org/2000/svg"
        >
          <path d="M5.252 12.7 10.2 18.63 18.748 5.37" />
        </svg>
      </SelectPrimitive.ItemIndicator>
      <SelectPrimitive.ItemText {...stylex.props(styles.itemText)}>
        {children}
      </SelectPrimitive.ItemText>
    </SelectPrimitive.Item>
  )
}

export function SelectSeparator({
  xstyle: consumerXstyle,
  className,
  ...restProps
}: StyleXComponentProps<SelectPrimitive.Separator.Props>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <SelectPrimitive.Separator
      data-slot="select-separator"
      {...mergeStylexProps(
        stylexProps(className, styles.separator, xstyle),
        props,
      )}
    />
  )
}

export function SelectGroup({
  xstyle: consumerXstyle,
  className,
  ...restProps
}: StyleXComponentProps<SelectPrimitive.Group.Props>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <SelectPrimitive.Group
      data-slot="select-group"
      {...mergeStylexProps(stylexProps(className, xstyle), props)}
    />
  )
}

export function SelectLabel({
  xstyle: consumerXstyle,
  className,
  ...restProps
}: StyleXComponentProps<SelectPrimitive.Label.Props>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <SelectPrimitive.Label
      data-slot="select-label"
      {...mergeStylexProps(stylexProps(className, styles.label, xstyle), props)}
    />
  )
}

export function SelectGroupLabel({
  className,
  xstyle: consumerXstyle,
  ...restProps
}: StyleXComponentProps<SelectPrimitive.GroupLabel.Props>) {
  const props = restProps
  const xstyle = consumerXstyle

  return (
    <SelectPrimitive.GroupLabel
      data-slot="select-group-label"
      {...mergeStylexProps(
        stylexProps(className, styles.groupLabel, xstyle),
        props,
      )}
    />
  )
}

export { SelectPrimitive, SelectPopup as SelectContent }
