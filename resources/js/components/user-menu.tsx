import type { ReactNode } from "react"

import { Link, router, usePage } from "@inertiajs/react"
import * as stylex from "@stylexjs/stylex"
import { LogInIcon, LogOutIcon, MonitorIcon, UserRoundIcon } from "lucide-react"
import { useRef, useState } from "react"

import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogDescription,
  DialogHeader,
  DialogPanel,
  DialogPopup,
  DialogTitle,
} from "@/components/ui/dialog"
import { HStack } from "@/components/ui/hstack"
import {
  Menu,
  MenuGroup,
  MenuGroupLabel,
  MenuItem,
  MenuLinkItem,
  MenuPopup,
  MenuRadioGroup,
  MenuRadioItem,
  MenuSeparator,
  MenuSub,
  MenuSubPopup,
  MenuSubTrigger,
  MenuTrigger,
  menuSlotStyles,
} from "@/components/ui/menu"
import { Stack } from "@/components/ui/stack"
import { Text } from "@/components/ui/text"
import { useEventCallback } from "@/hooks/use-event-callback"
import { useTheme } from "@/themes/theme-provider"

export interface AccountProfile {
  name: string | null
  email: string | null
}

export function UserMenu({
  authEnabled,
  identity: accountIdentity,
  children,
}: {
  authEnabled?: boolean
  identity?: AccountProfile
  children?: ReactNode
}) {
  const { menuAuthEnabled, menuSignedIn, menuIdentity } = usePage<{
    menuAuthEnabled?: boolean
    menuSignedIn?: boolean
    menuIdentity?: AccountProfile
  }>().props

  const allowSignIn = authEnabled ?? menuAuthEnabled ?? false
  const identity = accountIdentity ?? menuIdentity
  const { theme, setTheme } = useTheme()
  const [open, setOpen] = useState(false)
  const triggerRef = useRef<HTMLButtonElement>(null)
  const { className: iconClassName } = stylex.props(menuSlotStyles.icon)
  const selectSystem = useEventCallback(() => setTheme("system"))
  const selectLight = useEventCallback(() => setTheme("light"))
  const selectDark = useEventCallback(() => setTheme("dark"))
  const openAccount = useEventCallback(() => setOpen(true))
  const displayName = identity?.name?.trim()
  const name = displayName?.length ? displayName : "Your account"
  const signedIn = identity !== undefined || menuSignedIn === true

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <Menu>
        <MenuTrigger
          ref={triggerRef}
          aria-label="User menu"
          render={<Button size="icon" variant="ghost" />}
        >
          <UserRoundIcon size={16} aria-hidden="true" />
        </MenuTrigger>
        <MenuPopup align="end" sideOffset={4} xstyle={styles.panel}>
          <MenuGroup>
            {signedIn && (
              <>
                <MenuGroupLabel>
                  <Stack>
                    <Text variant="label" size="small">
                      {name}
                    </Text>
                    {identity?.email && (
                      <Text tone="muted" size="small">
                        {identity.email}
                      </Text>
                    )}
                  </Stack>
                </MenuGroupLabel>
                <MenuSeparator />
              </>
            )}
            {children}
            {identity ? (
              <MenuItem onClick={openAccount}>
                <UserRoundIcon className={iconClassName} aria-hidden="true" />{" "}
                Account details
              </MenuItem>
            ) : (
              signedIn && (
                <MenuLinkItem render={<Link href="/account" />}>
                  <UserRoundIcon className={iconClassName} aria-hidden="true" />{" "}
                  Account details
                </MenuLinkItem>
              )
            )}
            <MenuSub>
              <MenuSubTrigger>
                <MonitorIcon className={iconClassName} aria-hidden="true" />{" "}
                Appearance
              </MenuSubTrigger>
              <MenuSubPopup>
                <MenuRadioGroup aria-label="Theme" value={theme}>
                  <MenuRadioItem value="system" onClick={selectSystem}>
                    System
                  </MenuRadioItem>
                  <MenuRadioItem value="light" onClick={selectLight}>
                    Light
                  </MenuRadioItem>
                  <MenuRadioItem value="dark" onClick={selectDark}>
                    Dark
                  </MenuRadioItem>
                </MenuRadioGroup>
              </MenuSubPopup>
            </MenuSub>
          </MenuGroup>
          {allowSignIn && (
            <>
              <MenuSeparator />
              {signedIn ? (
                <MenuItem onClick={signOut}>
                  <LogOutIcon className={iconClassName} aria-hidden="true" />{" "}
                  Log out
                </MenuItem>
              ) : (
                <MenuLinkItem
                  render={<a href="/auth/login" aria-label="Sign in" />}
                >
                  <LogInIcon className={iconClassName} aria-hidden="true" />{" "}
                  Sign in
                </MenuLinkItem>
              )}
            </>
          )}
        </MenuPopup>
      </Menu>
      {identity && (
        <DialogPopup finalFocus={triggerRef}>
          <DialogHeader>
            <DialogTitle>Account details</DialogTitle>
            <DialogDescription>
              View your Yopem Accounts profile.
            </DialogDescription>
          </DialogHeader>
          <DialogPanel>
            <HStack>
              <UserRoundIcon size={32} aria-hidden="true" />
              <Stack>
                <Text variant="eyebrow">Signed in as</Text>
                <Text variant="label">{name}</Text>
                {identity.email && (
                  <Text tone="muted" size="small">
                    {identity.email}
                  </Text>
                )}
              </Stack>
            </HStack>
          </DialogPanel>
        </DialogPopup>
      )}
    </Dialog>
  )
}

function signOut() {
  router.post("/auth/logout")
}

const styles = stylex.create({
  panel: { inlineSize: "min(13rem, calc(100vw - 2rem))" },
})
