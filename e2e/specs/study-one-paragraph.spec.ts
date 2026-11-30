// Exact spec for #323-#325, Study's "One paragraph at a time" switch. Off, a
// concept step shows all of its text. On (remembered in the browser), a
// concept step with two or more blocks shows its first one; each tap on the
// continue button, a tap on the text or the right arrow drops in the next, and
// the step is done only after the last. The test course's `one-paragraph`
// lesson (data/test-courses/test-course/lessons/5-edge/one-paragraph.json) has
// two concept steps: three blocks (paragraph, paragraph, list), then one.
import { expect, test, type Locator, type Page } from "@playwright/test";
import { devLogin, TEST_COURSE } from "../lib/app";

const SLUG = "one-paragraph";

test.use({ reducedMotion: "reduce" });

/** Starts the stage from its first step with the switch as `on` says; `step` is that first concept step. */
async function open(page: Page, on: boolean | null): Promise<{ stage: Locator; step: Locator; blocks: Locator; cont: Locator; sw: Locator }> {
  await devLogin(page, "open=" + TEST_COURSE);
  await page.goto(`/lessons/${SLUG}`); // opening the lesson makes it the current one, so its stage is not locked
  // Study remembers the step; start over so each test begins at the first one.
  const restart = await page.request.post("/api/guide/restart", { data: { lesson_id: "tc-one-paragraph" } });
  expect(restart.ok()).toBe(true);
  await page.evaluate((v) => v === null ? localStorage.removeItem("study:one-paragraph") : localStorage.setItem("study:one-paragraph", v ? "1" : "0"), on);
  await page.goto(`/study/${SLUG}`);
  const stage = page.getByTestId("stage");
  const step = page.locator('[data-testid="stage-step"][data-index="0"]');
  await expect(step).toBeVisible();
  await expect(step).toHaveAttribute("data-kind", "concept");
  return { stage, step, blocks: step.locator(".prose > *"), cont: step.getByTestId("stage-continue"), sw: page.getByTestId("stage-one-paragraph") };
}

test("off by default: the switch is off and every block of the step shows", async ({ page }) => {
  const { stage, step, blocks, sw } = await open(page, null);
  await expect(sw).toHaveAttribute("aria-checked", "false");
  await expect(stage).toHaveAttribute("data-one-paragraph", "false");
  await expect(blocks).toHaveCount(3);
  for (let i = 0; i < 3; i++) await expect(blocks.nth(i)).toBeVisible();
  await expect(step).not.toHaveAttribute("data-blocks", /.*/);
});

test("on: the switch is remembered, and the step shows its first block only", async ({ page }) => {
  const { stage, step, blocks, sw } = await open(page, false);
  await sw.click();
  await expect(sw).toHaveAttribute("aria-checked", "true");
  await expect(stage).toHaveAttribute("data-one-paragraph", "true");
  await page.reload();
  await expect(sw).toHaveAttribute("aria-checked", "true");
  await expect(stage).toHaveAttribute("data-one-paragraph", "true");
  await expect(step).toHaveAttribute("data-blocks", "3");
  await expect(step).toHaveAttribute("data-shown", "1");
  await expect(blocks).toHaveCount(3); // a list is one block
  await expect(blocks.nth(0)).toBeVisible();
  await expect(blocks.nth(1)).toBeHidden();
  await expect(blocks.nth(2)).toBeHidden();
});

test("each tap on continue shows one more block; after the last, the next step", async ({ page }) => {
  const { step, blocks, cont } = await open(page, true);
  await expect(step).toHaveAttribute("data-shown", "1");
  await cont.click();
  await expect(step).toHaveAttribute("data-shown", "2");
  await expect(step).toBeVisible();
  await expect(blocks.nth(1)).toBeVisible();
  await expect(blocks.nth(2)).toBeHidden();
  await cont.click();
  await expect(step).toHaveAttribute("data-shown", "3");
  await expect(step).toBeVisible();
  await expect(blocks.nth(2)).toBeVisible();
  // All blocks are on screen; one more tap finishes the step.
  await cont.click();
  await expect(step).toBeHidden();
  const next = page.locator('[data-testid="stage-step"]:visible');
  await expect(next).toHaveAttribute("data-index", "1");
  // One block only: nothing waits.
  await expect(next).not.toHaveAttribute("data-blocks", /.*/);
});

test("a tap on the text and the right arrow reveal a block", async ({ page }) => {
  const { step, blocks } = await open(page, true);
  await blocks.nth(0).click();
  await expect(step).toHaveAttribute("data-shown", "2");
  await page.keyboard.press("ArrowRight");
  await expect(step).toHaveAttribute("data-shown", "3");
  await expect(blocks.nth(2)).toBeVisible();
  // The arrow never completes the step.
  await page.keyboard.press("ArrowRight");
  await expect(step).toBeVisible();
  await expect(step).toHaveAttribute("data-shown", "3");
});

test("turning the switch off mid-step shows every block", async ({ page }) => {
  const { stage, step, blocks, sw } = await open(page, true);
  await expect(step).toHaveAttribute("data-shown", "1");
  await expect(blocks.nth(2)).toBeHidden();
  await sw.click();
  await expect(sw).toHaveAttribute("aria-checked", "false");
  await expect(stage).toHaveAttribute("data-one-paragraph", "false");
  await expect(step).toHaveAttribute("data-shown", "3");
  for (let i = 0; i < 3; i++) await expect(blocks.nth(i)).toBeVisible();
  // The step is now plain: one tap finishes it.
  await step.getByTestId("stage-continue").click();
  await expect(step).toBeHidden();
});
