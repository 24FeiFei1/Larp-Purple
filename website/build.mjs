import { createHash } from "node:crypto";
import { cp, mkdir, readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import copy from "./copy.mjs";

const [releaseFile, destination] = process.argv.slice(2);
const out = resolve(destination);
const css = await readFile(new URL("./style.css", import.meta.url));
const stylesheet = `style.${createHash("sha256").update(css).digest("hex").slice(0, 12)}.css`;
const repo = "https://github.com/24FeiFei1/Larp-Purple";
const docs = repo + "/blob/main";
const releases = JSON.parse((await readFile(releaseFile, "utf8")).replace(/^\uFEFF/, ""))
  .filter(release => !release.draft && release.published_at)
  .sort((a, b) => b.published_at.localeCompare(a.published_at));
const asset = (release, matcher) => release?.assets.find(item => matcher.test(item.name));
const overlayFile = /^Larp-Purple-[\w.-]+-windows-x64\.zip$/i;
const standaloneFile = /^Larp-Purple-[\w.-]+-windows-x64-standalone\.zip$/i;
const latest = releases.find(release => asset(release, standaloneFile) || asset(release, overlayFile));
const standalone = asset(latest, standaloneFile);
const packageAsset = standalone || asset(latest, overlayFile);
const download = packageAsset?.browser_download_url;
const checksum = asset(latest, /^SHA256SUMS\.txt$/)?.browser_download_url;
const redist = "https://aka.ms/vc14/vc_redist.x64.exe";
const launcherImage = /^launcher-verified-[\w-]+\.(?:png|webp)$/i;
const galleryRelease = releases.find(release => release.assets.some(item => launcherImage.test(item.name)));
const launcherImages = (galleryRelease?.assets ?? []).filter(item => launcherImage.test(item.name));
const escape = value => String(value).replace(/[&<>"']/g, char =>
  ({"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"})[char]);

// Window FPS = frame count divided by summed present intervals in seconds.
const fps = [24.31, 25.05, 23.75, 25.71, 25.12, 25.83, 28.75, 30.73, 31.93, 31.31, 31.67, 32.64,
  30.62, 33.77, 33.20, 31.82, 31.74, 31.72, 29.39, 26.18, 25.43, 26.52, 19.12, 17.61,
  27.34, 20.91, 19.19];
const axisY = value => 194 - value * 4.15;
const points = fps.map((value, i) => [42 + 476 * i / (fps.length - 1), axisY(value)]);
const line = points.map(([x, y]) => x + "," + y.toFixed(2)).join(" ");
const anchors = ["installation", "launcher", "performance", "releases"];
const down = '<svg aria-hidden="true" viewBox="0 0 24 24"><path d="M12 3v12m-5-5 5 5 5-5M4 17v4h16v-4"/></svg>';
const arrow = '<span aria-hidden="true">↗</span>';

function chart(t, lang) {
  return `<svg class="chart" viewBox="0 0 550 229" role="img" aria-labelledby="chart-title">
    <title id="chart-title">${t.chartLabel}</title>
    <defs><linearGradient id="chart-fill" x2="0" y2="1"><stop stop-color="#9561bc" stop-opacity=".37"/><stop offset="1" stop-color="#9561bc" stop-opacity=".02"/></linearGradient></defs>
    <text x="5" y="13">FPS</text>
    ${[0, 10, 20, 30, 40].map(value => `<path d="M42 ${axisY(value)}H518" stroke="#ded3df"/><text x="30" y="${axisY(value) + 4}" text-anchor="end">${value}</text>`).join("")}
    <polygon points="42,194 ${line} 518,194" fill="url(#chart-fill)"/>
    <polyline points="${line}" stroke="#74429f" stroke-width="3" stroke-linejoin="round" fill="none"/>
    ${points.map(([x, y], i) => `<circle cx="${x}" cy="${y.toFixed(2)}" r="3" fill="#74429f"><title>${i + 1} · ${fps[i].toLocaleString(lang, { maximumFractionDigits: 2 })} FPS</title></circle>`).join("")}
    <text x="42" y="218">1</text><text x="280" y="218" text-anchor="middle">${t.window}</text><text x="518" y="218" text-anchor="end">${fps.length}</text>
  </svg>`;
}

function page(lang) {
  const t = copy[lang];
  const root = lang === "tr" ? "./" : "../";
  const switchUrl = lang === "tr" ? "./en/" : "../";
  const packageKind = standalone ? t.standaloneLabel : t.overlayLabel;
  const releaseStatus = latest?.prerelease ? t.published : t.release;
  const packageSize = packageAsset?.size
    ? new Intl.NumberFormat(lang, { style: "unit", unit: "megabyte", maximumFractionDigits: 1 }).format(packageAsset.size / 1_000_000)
    : "";
  const checksumLink = checksum ? `<a class="text-link" href="${escape(checksum)}">SHA256SUMS.txt ${arrow}</a>` : "";
  const steps = standalone ? t.standaloneSteps : t.steps;
  const packageLink = download || repo + "/releases";
  const logo = `<img src="${root}assets/mark.svg" alt="" width="33" height="33"> <span>Larp-Purple</span>`;
  return `<!doctype html>
<html lang="${lang}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="theme-color" content="#111017">
  <meta name="description" content="${t.description}">
  <title>Larp-Purple · Windows x64</title>
  <link rel="icon" href="${root}assets/mark.svg" type="image/svg+xml">
  <link rel="alternate" hreflang="tr" href="${root}">
  <link rel="alternate" hreflang="en" href="${root}en/">
  <link rel="stylesheet" href="${root}${stylesheet}">
</head>
<body>
  <a class="skip" href="#main">${t.skip}</a>
  <header class="masthead">
    <div class="bar">
      <a class="brand" href="${root}${lang === "en" ? "en/" : ""}">${logo}</a>
      <nav class="nav" aria-label="${lang === "tr" ? "Ana sayfa bölümleri" : "Page sections"}">${anchors.map((id, i) => `<a href="#${id}">${t.nav[i]}</a>`).join("")}</nav>
      <div class="translations"><a href="${root}" hreflang="tr" lang="tr" ${lang === "tr" ? 'aria-current="page"' : ""}>TR</a><a href="${lang === "tr" ? switchUrl : "./"}" hreflang="en" lang="en" ${lang === "en" ? 'aria-current="page"' : ""}>EN</a></div>
    </div>
  </header>
  <main id="main">
    <section class="hero" aria-labelledby="title">
      <div class="wrap product">
        <div class="product-title">
          <h1 id="title">Larp<span>-Purple</span></h1>
          <p class="label">${t.platform} <span aria-hidden="true">/</span> ${t.openSource}</p>
        </div>
        <div class="product-panel${launcherImages.length ? "" : " no-preview"}">
          ${launcherImages.length ? `<a class="featured-launcher" href="#launcher"><img src="${escape(launcherImages[0].browser_download_url)}" alt="${t.imageCaption}" width="1280" height="800"><span>${t.viewLauncher} <span aria-hidden="true">↓</span></span></a>` : ""}
          <div class="hero-content">
            <p class="hero-description">${t.description}</p>
            ${latest ? `<div class="release-data"><p><a href="${escape(latest.html_url)}">${escape(latest.tag_name)}</a> <span>· ${releaseStatus}</span></p><p>${packageKind}${packageSize ? ` · ${packageSize}` : ""}</p></div>` : ""}
            <div class="hero-actions">
              <a class="button" data-download href="${escape(packageLink)}">${download ? down + t.download : t.releases}</a>
              <a class="text-link" href="#installation">${t.setupLink} <span aria-hidden="true">↓</span></a>
            </div>
          </div>
        </div>
      </div>
    </section>
    <div class="wrap package-details">
      <p>${latest ? (standalone ? t.standaloneNote : t.overlayNote) : t.gameFiles}</p>
      <a class="text-link" href="#compatibility">${t.requirements} <span aria-hidden="true">↓</span></a>
      ${checksumLink}
    </div>

    <section class="wrap section" id="installation">
      <div class="install-grid">
        <div><h2>${t.install}</h2><ol class="steps">${steps.map(([title, detail]) => `<li><strong>${title}</strong><p>${detail}</p></li>`).join("")}</ol>
          ${standalone ? `<a class="text-link" href="${redist}">${t.redist} ${arrow}</a>` : `<a class="text-link" href="${docs}/docs/releases.md#older-releases">${t.fullGuide} ${arrow}</a>`}
          ${standalone ? `<a class="text-link" href="${docs}/docs/releases.md">${t.fullSetup} ${arrow}</a>` : ""}
        </div>
        <div id="compatibility"><h2>${t.requirements}</h2><dl class="specs">${t.specs.map(([name, description]) => `<div><dt>${name}</dt><dd>${description}</dd></div>`).join("")}</dl>
          <a class="text-link" href="${docs}/COMPATIBILITY.md">${t.compatibility} ${arrow}</a>
        </div>
      </div>
    </section>

    <section class="showcase" id="launcher">
      <div class="wrap section">
        <div class="show-heading"><h2>${t.launcher}</h2><p class="muted">${t.launchDescription}</p></div>
        ${launcherImages.length ? `<div class="gallery">${launcherImages.map((image, i) => `<figure><a class="capture-link" href="${escape(image.browser_download_url)}"><img class="capture" src="${escape(image.browser_download_url)}" alt="${t.imageCaption} ${i + 1}" width="1280" height="800" loading="lazy"></a></figure>`).join("")}</div><p class="capture-note">${t.captureNote} · <a href="${escape(galleryRelease.html_url)}">${escape(galleryRelease.tag_name)}</a></p>` : `<a class="text-link" href="${repo}/tree/main/launcher">${t.imagePending} ${arrow}</a>`}
      </div>
    </section>

    <section class="wrap section" id="performance">
      <h2>${t.title}</h2>
      <div class="performance-grid">
        <figure class="plot">
          <figcaption>${t.chartTitle}</figcaption>
          ${chart(t, lang)}
        </figure>
        <div>
          <dl class="metrics"><div><dt>${t.average}</dt><dd>${(27.43).toLocaleString(lang)}</dd></div><div><dt>${t.low}</dt><dd>${(9.8).toLocaleString(lang, {minimumFractionDigits: 2})}</dd></div><div><dt>${t.frames}</dt><dd>${(3781).toLocaleString(lang)}</dd></div></dl>
          <p class="conditions">${t.settings}<br>${t.scene}</p>
          <p class="muted">${t.chartCaption}</p>
          <p class="comparison">${lang === "tr" ? "Hotfix2 karşılaştırması: 30,02 ve 28,60 FPS. Doku azaltma iki sürümde de kapalıyken 31,22 ve 32,25 FPS. Ölçümler genel bir hız artışı göstermiyor." : "Hotfix2 comparison: 30.02 vs 28.60 FPS. With automatic texture thinning off on both builds: 31.22 vs 32.25 FPS. These tests show no consistent speedup."}</p>
          <a class="text-link" href="${docs}/BENCHMARKS.md">${t.method} ${arrow}</a>
        </div>
      </div>
    </section>

    <section class="wrap history section" id="releases">
      <h2>${t.history}</h2>
      ${releases.slice(0, 8).map(release => `<div class="release-row">
        <span><strong>${escape(release.tag_name)}</strong> <span class="release-type">${release.prerelease ? t.published : t.release}</span></span>
        <time datetime="${escape(release.published_at)}">${new Intl.DateTimeFormat(lang, {dateStyle: "medium", timeZone: "UTC"}).format(new Date(release.published_at))}</time>
        <a class="text-link" href="${escape(release.html_url)}">${t.notes} ${arrow}</a>
      </div>`).join("")}
      <a class="text-link all-releases" href="${repo}/releases">${t.releases} ${arrow}</a>
    </section>
  </main>
  <footer><div class="wrap footer">
    <a class="brand" href="#main">${logo}</a><p>${t.footer}</p>
    <div><a href="${repo}">${t.source} ${arrow}</a><a href="${docs}/LICENSE">GPL-3.0-or-later</a></div>
  </div></footer>
</body>
</html>
`;
}

await mkdir(resolve(out, "en"), {recursive: true});
await cp(new URL("./assets", import.meta.url), resolve(out, "assets"), {recursive: true});
await writeFile(resolve(out, stylesheet), css);
await writeFile(resolve(out, "index.html"), page("tr"));
await writeFile(resolve(out, "en/index.html"), page("en"));
