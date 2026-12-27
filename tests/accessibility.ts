import AxeBuilder from "@axe-core/playwright"
import assert from "node:assert/strict"
import { chromium, type Page } from "playwright"

async function scan(page: Page, state: string) {
  const { violations } = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze()

  const findings = violations.map(({ id, help, nodes }) => ({
    id,
    help,
    elements: nodes.map(({ target, failureSummary }) => ({
      target,
      failureSummary,
    })),
  }))

  assert.equal(
    findings.length,
    0,
    `${state}: ${JSON.stringify(findings, null, 2)}`,
  )
  console.info(`${state}: no axe violations`)
}

const [url, trace] = process.argv.slice(2)

assert.ok(url && trace, "Usage: node tests/accessibility.ts <url> <trace.zip>")

const browser = await chromium.launch()

try {
  const context = await browser.newContext({ colorScheme: "light" })
  await context.tracing.start({ screenshots: true, snapshots: true })

  try {
    const page = await context.newPage()
    const response = await page.goto(url)
    assert.ok(response?.ok(), `Could not open ${url}`)

    const menu = page.getByRole("button", { name: "User menu", exact: true })
    await menu.waitFor()
    await scan(page, "Guest page")
    await menu.press("Enter")

    const appearance = page.getByRole("menuitem", { name: "Appearance" })
    await appearance.press("ArrowRight")

    for (const name of ["System", "Light", "Dark"]) {
      await page.getByRole("menuitemradio", { name, exact: true }).waitFor()
    }

    await scan(page, "Appearance menu")
    await page.keyboard.press("Escape")
    await page.keyboard.press("Escape")
    await menu.and(page.locator(":focus")).waitFor()
  } finally {
    await context.tracing.stop({ path: trace })
  }
} finally {
  await browser.close()
}
