export type Theme = "dark" | "light" | "system"

export type ResolvedTheme = Exclude<Theme, "system">

export const STORAGE_KEY = "yopem-ui-theme"

export const MEDIA_QUERY = "(prefers-color-scheme: dark)"
