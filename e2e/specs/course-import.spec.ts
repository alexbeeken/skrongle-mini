// Add a course from a file (#252): the one file a course's download makes
// goes back in through the form on Courses (a plain multipart form with a
// file field) and makes a course of its own with the same files, which
// opens in the editor. A file that would not load makes nothing and the
// page says why. The form needs no script.
import { expect, test, type Page } from "@playwright/test";
import { createCourse, devLogin, devReset } from "../lib/app";

test.afterAll(async ({ browser }) => {
  const page = await browser.newPage();
  await devReset(page);
  await page.close();
});

/** A course's download as JSON, without what a new course changes (the manifest's id). */
async function files(page: Page, course: string): Promise<Record<string, unknown>> {
  const res = await page.request.get(`/courses/${course}/export.json`);
  expect(res.ok()).toBeTruthy();
  const json = JSON.parse(await res.text());
  delete json["course.json"].id;
  return json;
}

/** On Courses, pick `text` as the file `name` in the form's file chooser and send it. */
async function addFromFile(page: Page, name: string, text: string): Promise<void> {
  await page.goto("/courses");
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByTestId("courses-import-file").click()]);
  await chooser.setFiles({ name, mimeType: "application/json", buffer: Buffer.from(text) });
  await page.getByTestId("courses-import-button").click();
}

const editorOf = /\/courses\/([^/?]+)\?notice=imported$/;

test("a downloaded course is added from its file, with the same files", async ({ page }) => {
  await devLogin(page, "next=/courses");
  const id = await createCourse(page);
  const download = await page.request.get(`/courses/${id}/export.json`);
  expect(download.ok()).toBeTruthy();
  const text = await download.text();

  // The form says how large a file may be.
  await page.goto("/courses");
  await expect(page.getByTestId("courses-import")).toContainText("25 MB");

  await addFromFile(page, `${id}.json`, text);
  await expect(page).toHaveURL(editorOf);
  const newId = editorOf.exec(page.url())![1];
  expect(newId).not.toBe(id);
  await expect(page.getByTestId("course-edit-notice")).toContainText("Added from a file");
  await expect(page.getByTestId("course-edit")).toHaveAttribute("data-loads", "true");
  expect(await files(page, newId)).toEqual(await files(page, id));
  // It is on the list as a course of the account's own.
  await page.goto("/courses");
  await expect(page.locator(`[data-testid=courses-card][data-course-id="${newId}"]`)).toHaveCount(1);

  // A file that would not load: nothing is made and the page says why, with the form still there.
  const broken = JSON.parse(text);
  const lesson = Object.keys(broken).find((k) => k.startsWith("lessons/"))!;
  delete broken[lesson].id;
  await addFromFile(page, "broken.json", JSON.stringify(broken));
  await expect(page.getByTestId("courses-notice")).toContainText("The course was not added");
  await expect(page.getByTestId("courses-import-form")).toBeVisible();

  // A file that is no course file at all.
  await addFromFile(page, "notes.json", "these are my notes");
  await expect(page.getByTestId("courses-notice")).toContainText("That is not a course file");

  // A file from a newer version of the app.
  await addFromFile(page, "newer.json", JSON.stringify({ ...JSON.parse(text), version: "2.0" }));
  await expect(page.getByTestId("courses-notice")).toContainText("newer version");
});

test("the form works with JavaScript off", async ({ browser }) => {
  const ctx = await browser.newContext({ javaScriptEnabled: false });
  const page = await ctx.newPage();
  await page.goto("/dev/login?next=/courses");
  // A draft made with the Create a course button, as a form post.
  await page.getByTestId("courses-create").click();
  const id = (await page.getByTestId("course-edit").getAttribute("data-course-id")) ?? "";
  const text = await (await page.request.get(`/courses/${id}/export.json`)).text();

  await page.goto("/courses");
  await page.getByTestId("courses-import-file").setInputFiles({ name: "course.json", mimeType: "application/json", buffer: Buffer.from(text) });
  await page.getByTestId("courses-import-button").click();
  await expect(page).toHaveURL(editorOf);
  const newId = editorOf.exec(page.url())![1];
  expect(await files(page, newId)).toEqual(await files(page, id));
  await ctx.close();
});
