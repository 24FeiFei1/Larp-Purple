import assert from "node:assert/strict";
import { chromium, devices } from "playwright";

const base = "http://127.0.0.1:4173/Larp-Purple/";
const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH || undefined });
const profiles = {
  desktop: { viewport: { width: 1440, height: 900 } },
  mobile: { ...devices["iPhone 13"] },
};

try {
  for (const [name, options] of Object.entries(profiles)) {
    const page = await browser.newPage({ ...options, reducedMotion: "reduce" });
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    page.on("response", response => {
      if (response.url().startsWith(base) && response.status() >= 400) {
        errors.push(response.status() + " " + response.url());
      }
    });

    const response = await page.goto(base);
    assert(response.ok());
    assert.equal(await page.locator("html").getAttribute("lang"), "en");
    await page.waitForFunction(() => !!customElements.get("md-outlined-button"), undefined, { timeout: 8000 });
    await page.evaluate(() => document.fonts.ready);
    assert(await page.evaluate(() => document.fonts.check("700 16px Manrope")));
    assert((await page.request.get(base + "assets/bay.svg")).ok());
    await page.screenshot({ path: "captures/home-" + name + ".png", scale: "css" });
    const shortcuts = page.getByRole("navigation").getByRole("link");
    async function panel(id) {
      await page.locator("#" + id).waitFor({ state: "visible", timeout: 4000 });
      assert.equal(await page.locator("main > section:visible").count(), 1);
      assert.equal(await page.locator(".nav [aria-current]").getAttribute("href"), "#" + id);
      assert.equal(await page.evaluate(() => window.scrollY), 0);
      assert(await page.locator(".nav").evaluate(el => el.getBoundingClientRect().bottom <= innerHeight + 1));
    }
    await panel("home");
    await page.locator(".secondary").click();
    await panel("installation");
    await page.goBack();
    await panel("home");
    await page.goForward();
    await panel("installation");
    await shortcuts.first().click();
    await shortcuts.first().focus();
    await page.keyboard.press("ArrowLeft");
    await panel("releases");
    assert(await shortcuts.last().evaluate(el => el === document.activeElement));
    await page.keyboard.press("ArrowRight");
    await panel("home");
    assert(await shortcuts.first().evaluate(el => el === document.activeElement));
    await page.getByRole("link", { name: "TR", exact: true }).click();
    assert.equal(page.url(), base + "tr/");
    assert.equal(await page.locator("html").getAttribute("lang"), "tr");
    const css = await page.locator('link[rel="stylesheet"]').getAttribute("href");
    assert.match(css, /^\.\.\/style\.[a-f\d]{12}\.css$/);
    assert((await page.request.get(new URL(css, page.url()).href)).ok());
    assert.equal(await page.getByRole("heading", { level: 1 }).innerText(), "Larp-Purple");
    const download = page.locator("[data-download]");
    assert.match(await download.getAttribute("href"),
      /^https:\/\/github\.com\/24FeiFei1\/Larp-Purple\/releases\/download\/[^/]+\/Larp-Purple-[^/]+-windows-x64(?:-standalone)?\.zip$/);
    const button = await download.boundingBox();
    assert(button && button.y + button.height <= (await page.evaluate(() => innerHeight)),
      "The Windows download should fit in the first viewport");
    assert(await page.locator(".package-details").getByRole("link", { name: "SHA256SUMS.txt" }).isVisible());
    await page.getByRole("navigation").getByRole("link", { name: "Gereksinimler" }).click();
    assert.equal(new URL(page.url()).hash, "#compatibility");
    await panel("compatibility");
    assert(await page.getByRole("heading", { name: "Sistem gereksinimleri" }).isVisible());
    await shortcuts.nth(3).click();
    await panel("performance");
    const chart = page.getByRole("img", { name: "27 ölçüm aralığında ortalama FPS" });
    assert.equal(await chart.locator("circle").count(), 27);
    await page.getByRole("navigation").getByRole("link", { name: "Kurulum" }).click();
    await panel("installation");
    const photos = page.locator("img.capture");
    for (const photo of await photos.all()) {
      await photo.scrollIntoViewIfNeeded();
      assert(await photo.evaluate(image => image.decode().then(() => true)), "Launcher capture must load");
    }

    await page.getByRole("navigation").getByRole("link", { name: "Medya" }).click();
    await panel("media");
    assert(await page.locator("#media").evaluate(el => el.scrollTop === 0 && el.scrollWidth <= el.clientWidth));
    if (name === "desktop") {
      assert(await page.locator("#media").evaluate(el => el.scrollHeight <= el.clientHeight));
    }
    const tour = page.getByRole("link", { name: "Arayüz turunu izle" });
    if (await tour.count()) {
      const picture = tour.locator("img");
      assert.match(await picture.getAttribute("src"), /launcher-tour-poster\.png$/);
      assert(await picture.evaluate(img => img.decode().then(() => true)), "Launcher preview must load");
    }
    await page.screenshot({ path: "captures/media-" + name + ".png", scale: "css" });
    if (await tour.count()) {
      const picture = tour.locator("img");
      await tour.click();
      assert.match(await picture.getAttribute("src"), /launcher-tour\.gif$/);
      assert(await tour.locator(".button").isHidden());
      assert(await picture.evaluate(img => img.decode().then(() => true)), "Launcher GIF must load");
    }
    assert.equal(await page.locator(".trailer canvas").count(), 0);
    if (name === "desktop") await page.emulateMedia({ reducedMotion: "no-preference" });
    await page.locator("[data-trailer-play]").click();
    await page.locator(".trailer canvas, [data-fallback]:visible").first().waitFor({ timeout: 10000 });
    if (await page.locator(".trailer canvas").count()) {
      const seek = page.locator(".trailer input");
      if (name === "mobile") assert.equal(await seek.inputValue(), "1000");
      else await page.waitForFunction(() => document.querySelector(".trailer input").valueAsNumber > 0);
      await seek.press("End");
      assert.equal(await seek.inputValue(), "1000");
      await page.locator(".trailer").screenshot({ path: "captures/intro-" + name + ".png", scale: "css" });
      await page.locator("[data-trailer-play]").click();
      await page.waitForFunction(() => document.querySelector(".trailer input").valueAsNumber < 1000);
    } else {
      assert(await page.locator("[data-fallback]").isVisible());
      console.log(name + ": 3D unavailable, verified fallback");
    }
    await page.emulateMedia({ reducedMotion: "reduce" });
    await shortcuts.last().click();
    await panel("releases");
    assert.equal(await page.locator(".trailer canvas").count(), 0);
    await page.getByRole("link", { name: "EN", exact: true }).click();
    assert.equal(new URL(page.url()).pathname, "/Larp-Purple/");
    assert.equal(await page.locator("html").getAttribute("lang"), "en");
    assert(await page.getByRole("heading", { name: "Release history" }).isVisible());
    await shortcuts.first().click();
    await panel("home");
    assert(await page.getByRole("link", { name: "Download for Windows" }).isVisible());
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    await page.screenshot({ path: "captures/en-" + name + ".png", fullPage: true });

    await page.getByRole("link", { name: "TR", exact: true }).click();
    assert.equal(page.url(), base + "tr/");
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    await page.goto(base + "en/#performance");
    await panel("performance");
    assert.equal(await page.locator("html").getAttribute("lang"), "en");
    await page.goto(base + "tr/");
    await page.screenshot({ path: "captures/tr-" + name + ".png", fullPage: true });
    assert.deepEqual(errors, []);
    console.log(name + ": Turkish and English pages, download URL, chart, assets, navigation and width passed");
    await page.close();

    const plain = await browser.newPage({ ...options, javaScriptEnabled: false });
    await plain.goto(base);
    assert.equal(await plain.locator("main > section:visible").count(), 6);
    await plain.close();
  }
} finally {
  await browser.close();
}
