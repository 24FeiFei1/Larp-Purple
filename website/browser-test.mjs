import assert from "node:assert/strict";
import { chromium, devices } from "playwright";

const base = "https://24feifei1.github.io/Larp-Purple/";
const browser = await chromium.launch();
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
    assert.equal(await page.locator("html").getAttribute("lang"), "tr");
    assert.equal(await page.getByRole("heading", { level: 1 }).innerText(), "Larp-Purple");
    const download = page.locator("[data-download]");
    assert.match(await download.getAttribute("href"),
      /^https:\/\/github\.com\/24FeiFei1\/Larp-Purple\/releases\/download\/[^/]+\/Larp-Purple-[^/]+-windows-x64(?:-standalone)?\.zip$/);
    const button = await download.boundingBox();
    assert(button && button.y + button.height <= (await page.evaluate(() => innerHeight)),
      "The Windows download should fit in the first viewport");
    const details = page.locator(".package-details");
    assert(await details.getByRole("link", { name: "SHA256SUMS.txt" }).isVisible());
    await details.getByRole("link", { name: "Sistem gereksinimleri" }).click();
    assert.equal(new URL(page.url()).hash, "#compatibility");
    const chart = page.getByRole("img", { name: "27 ölçüm aralığında ortalama FPS" });
    assert.equal(await chart.locator("circle").count(), 27);
    const photos = page.locator("img.capture");
    for (const photo of await photos.all()) {
      await photo.scrollIntoViewIfNeeded();
      assert(await photo.evaluate(image => image.decode().then(() => true)), "Launcher capture must load");
    }

    await page.getByRole("navigation").getByRole("link", { name: "Kurulum" }).click();
    assert.equal(new URL(page.url()).hash, "#installation");
    assert(await page.getByRole("heading", { name: "Sistem gereksinimleri" }).isVisible());
    await page.getByRole("link", { name: "EN", exact: true }).click();
    assert.equal(new URL(page.url()).pathname, "/Larp-Purple/en/");
    assert.equal(await page.locator("html").getAttribute("lang"), "en");
    assert(await page.getByRole("heading", { name: "Release history" }).isVisible());
    assert(await page.getByRole("link", { name: "Download for Windows" }).isVisible());
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    await page.screenshot({ path: "captures/en-" + name + ".png", fullPage: true });

    await page.getByRole("link", { name: "TR", exact: true }).click();
    assert.equal(page.url(), base);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    assert.equal(await page.locator(".hero-image").evaluate(image => image.decode().then(() => image.naturalWidth)), 1600);
    await page.screenshot({ path: "captures/tr-" + name + ".png", fullPage: true });
    const normalCss = await page.request.get(base + "style.css");
    const refreshedCss = await page.request.get(base + "style.css?pages-audit=1800689");
    assert(normalCss.ok() && refreshedCss.ok());
    assert.deepEqual(await normalCss.body(), await refreshedCss.body());
    await page.screenshot({ path: "captures/live-" + name + ".png", fullPage: true });
    await page.goto(base + "?pages-audit=1800689");
    await page.screenshot({ path: "captures/live-fresh-" + name + ".png", fullPage: true });
    assert.deepEqual(errors, []);
    console.log(name + ": Turkish and English pages, download URL, chart, assets, navigation and width passed");
    await page.close();
  }
} finally {
  await browser.close();
}
