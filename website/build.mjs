import bay from "./bay.mjs";
import { build } from "esbuild";
import { fileURLToPath } from "node:url";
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
const latest = releases.find(release => !release.prerelease && asset(release, standaloneFile))
  ?? releases.find(release => asset(release, standaloneFile) || asset(release, overlayFile));
const standalone = asset(latest, standaloneFile);
const packageAsset = standalone || asset(latest, overlayFile);
const download = packageAsset?.browser_download_url;
const checksum = asset(latest, /^SHA256SUMS\.txt$/)?.browser_download_url;
const tourRelease = releases.find(release => asset(release, /^launcher-tour\.gif$/));
const launcherTour = asset(tourRelease, /^launcher-tour\.gif$/)?.browser_download_url;
const tourPoster = asset(tourRelease, /^launcher-tour-poster\.png$/)?.browser_download_url;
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
const anchors = ["home", "compatibility", "installation", "performance", "media", "releases"];
const down = '<svg aria-hidden="true" viewBox="0 0 24 24"><path d="M12 3v12m-5-5 5 5 5-5M4 17v4h16v-4"/></svg>';
const arrow = '<span aria-hidden="true">↗</span>';

function chart(t, lang) {
  return `<svg class="chart" viewBox="0 0 550 229" role="img" aria-labelledby="chart-title">
    <title id="chart-title">${t.chartLabel}</title>
    <defs><linearGradient id="chart-fill" x2="0" y2="1"><stop stop-color="#c8afff" stop-opacity=".37"/><stop offset="1" stop-color="#c8afff" stop-opacity=".02"/></linearGradient></defs>
    <text x="5" y="13">FPS</text>
    ${[0, 10, 20, 30, 40].map(value => `<path d="M42 ${axisY(value)}H518" stroke="#393540"/><text x="30" y="${axisY(value) + 4}" text-anchor="end">${value}</text>`).join("")}
    <polygon points="42,194 ${line} 518,194" fill="url(#chart-fill)"/>
    <polyline points="${line}" stroke="#c8afff" stroke-width="3" stroke-linejoin="round" fill="none"/>
    ${points.map(([x, y], i) => `<circle cx="${x}" cy="${y.toFixed(2)}" r="3" fill="#c8afff"><title>${i + 1} · ${fps[i].toLocaleString(lang, { maximumFractionDigits: 2 })} FPS</title></circle>`).join("")}
    <text x="42" y="218">1</text><text x="280" y="218" text-anchor="middle">${t.window}</text><text x="518" y="218" text-anchor="end">${fps.length}</text>
  </svg>`;
}

const symbols = [
  "M3 10L12 3l9 7v11h-6v-7H9v7H3z",
  "M2 4h20v13H2zM8 21h8m-4-4v4",
  "M4 4h6l2 2h8v14h-7l-1 1-1-1H4zM12 6v15",
  "M2 12h5l3-8 4 16 3-8h5",
  "M2 5h20v14H2zM10 9l5 3-5 3z",
  "M3 11a9 9 0 1 1 2 7M3 4v7h6m3-4v6l4 2"
];
function icon(path) {
  return `<svg aria-hidden="true" viewBox="0 0 24 24"><path d="${path}"/></svg>`;
}

function page(lang, root) {
  const t = copy[lang];
  const tr = lang === "tr";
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
  <meta name="theme-color" content="#0c0a10">
  <meta name="description" content="${t.description}">
  <title>Larp-Purple · Windows x64</title>
  <link rel="icon" href="${root}assets/mark.svg" type="image/svg+xml">
  <link rel="alternate" hreflang="tr" href="${root}tr/">
  <link rel="alternate" hreflang="en" href="${root}">
  <link rel="stylesheet" href="${root}${stylesheet}">
  <script type="module" src="${root}console.js"></script>
</head>
<body>
  <a class="skip" href="#main">${t.skip}</a>
  <header class="masthead">
    <div class="bar">

      <a class="brand" href="#home">${logo}</a>
      <div class="tools">
        <a href="${repo}">GitHub ${arrow}</a>
        <div class="translations">
          <a href="${root}" hreflang="en" lang="en" ${tr ? "" : 'aria-current="page"'}>EN</a>
          <a href="${root}tr/" hreflang="tr" lang="tr" ${tr ? 'aria-current="page"' : ""}>TR</a>
        </div>
      </div>
    </div>
  </header>
  <main id="main">
    <section id="home" tabindex="0" class="hero" aria-labelledby="title">
      <div class="wrap product">
        <div class="hero-content">
          <div class="label">${icon("M3 4h18v13H3zM8 21h8m-4-4v4")} ${t.platform}
            ${latest ? `<a href="${escape(latest.html_url)}">${escape(latest.tag_name)}${latest.prerelease ? " · " + releaseStatus : ""}</a>` : ""}
          </div>
          <h1 id="title">Larp-Purple</h1>
          <p class="hero-description">${t.description}</p>
          <div class="hero-actions">
            <a class="button" data-download href="${escape(packageLink)}"><md-ripple></md-ripple>${download ? down + t.download : t.releases}</a>
            <a class="secondary" href="#installation"><md-ripple></md-ripple>${t.setupLink}</a>
          </div>
          <div class="package-details">
            ${latest ? packageKind + (packageSize ? " · " + packageSize : "") : t.gameFiles} ${checksumLink}
            ${latest && !standalone ? `<p>${t.overlayNote}</p>` : ""}
          </div>
        </div>
      </div>
    </section>
    <nav class="wrap nav" aria-label="${tr ? "Bölümler" : "Sections"}">
      ${anchors.map((id, i) => `<a href="#${id}"><md-ripple></md-ripple>${icon(symbols[i])}${id === "home" ? (tr ? "Ana sayfa" : "Home") : id === "media" ? (tr ? "Medya" : "Media") : t.nav[id === "releases" ? 3 : i - 1]}</a>`).join("")}
    </nav>

    <section id="compatibility" tabindex="0" class="wrap section">
        <h2>${t.requirements}</h2>
        <dl class="specs">${t.specs.map(([name, description]) => `<div><dt>${name}</dt><dd>${description}</dd></div>`).join("")}</dl>
        <a class="text-link" href="${docs}/COMPATIBILITY.md">${t.compatibility} ${arrow}</a>
      </section>
    <section id="installation" tabindex="0" class="wrap section">
        <h2>${t.install}</h2>
        <ol class="steps">${steps.map(([title, detail]) => `<li><strong>${title}</strong><p>${detail}</p></li>`).join("")}</ol>
        ${standalone ? `<a class="text-link" href="${redist}">${t.redist} ${arrow}</a>` : `<a class="text-link" href="${docs}/docs/releases.md#older-releases">${t.fullGuide} ${arrow}</a>`}
        ${standalone ? `<a class="text-link" href="${docs}/docs/releases.md">${t.fullSetup} ${arrow}</a>` : ""}

    <section class="showcase" id="launcher">
      <div class="wrap section">
        <div class="show-heading"><h2>${t.launcher}</h2><p class="muted">${t.launchDescription}</p></div>
        ${launcherImages.length ? `<div class="gallery">${launcherImages.map((image, i) => `<figure><a class="capture-link" href="${escape(image.browser_download_url)}"><img class="capture" src="${escape(image.browser_download_url)}" alt="${t.imageCaption} ${i + 1}" width="1280" height="800" loading="lazy"></a></figure>`).join("")}</div><p class="capture-note">${t.captureNote} · <a href="${escape(galleryRelease.html_url)}">${escape(galleryRelease.tag_name)}</a></p>` : `<a class="text-link" href="${repo}/tree/main/launcher">${t.imagePending} ${arrow}</a>`}
      </div>
    </section>

    </section>

    <section class="wrap section" tabindex="0" id="performance">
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
          <p class="comparison">${tr ? "<strong>2× Frame Generation ile 66,4 FPS tahmini zirve.</strong> RTX 4060, 1080p, Series X, DLSS Balanced ve hazır önbellek. Açılış sahnesindeki 31 saniyelik örnekte ortalama 24,8 gerçek FPS, üretilen karelerle tahmini 49,6 FPS." : "<strong>Estimated 66.4 FPS peak with 2× Frame Generation.</strong> RTX 4060, 1080p, Series X, DLSS Balanced and a warm cache. The 31-second opening sample averaged 24.8 rendered FPS and an estimated 49.6 FPS including generated frames."}</p>
          <a class="text-link" href="${docs}/BENCHMARKS.md">${t.method} ${arrow}</a>
        </div>
      </div>
    </section>

    <section class="wrap section" tabindex="0" id="media">
      <h2>${tr ? "Medya" : "Media"}</h2>
      ${launcherTour && tourPoster ? `<div class="media-layout launcher-tour">
        <a class="tour-preview" data-tour href="${escape(launcherTour)}">
          <img src="${escape(tourPoster)}" width="1120" height="700" loading="lazy" alt="">
          <span class="button">${icon("M8 5l12 7-12 7z")} ${tr ? "Arayüz turunu izle" : "Play launcher tour"}</span>
        </a>
        <div class="media-copy">
          <h3>${tr ? "Larp-Purple Launcher" : "Larp-Purple Launcher"}</h3>
          <p class="muted">${tr ? "Grafik ve HDR ayarları, kayıt yedekleri ve tanılama araçları tek arayüzde. Buradaki tur, Windows’ta çalışan v0.7.1 arayüzünden alındı." : "Graphics and HDR controls, save backups and diagnostics in one place. This tour uses frames captured from the v0.7.1 Windows launcher."}</p>
          <a class="text-link" href="${escape(launcherTour)}">${tr ? "GIF’i aç" : "Open GIF"} ${arrow}</a>
        </div>
      </div>` : ""}
      <div class="media-layout">
        <div class="trailer" data-trailer>
          <strong aria-hidden="true">Larp-Purple</strong>
          <div class="transport">
            <button type="button" class="button" data-trailer-play data-play="${tr ? "Oynat" : "Play"}" data-pause="${tr ? "Duraklat" : "Pause"}" hidden>
              <md-ripple></md-ripple>${icon("M8 5l12 7-12 7z")} <span>${tr ? "Tanıtımı başlat" : "Start intro"}</span>
            </button>
            <input type="range" min="0" max="1000" value="0" aria-label="${tr ? "Zaman çizelgesi" : "Timeline"}" hidden>
          </div>
        </div>
        <div class="media-copy">
          <h3>${tr ? "Larp-Purple · 3B tanıtım" : "Larp-Purple · 3D intro"}</h3>
          <p class="muted">${tr ? "Gün batımında Larp-Purple logosunun şekillenişini izleyin. Dokuz saniyelik animasyonu zaman çizelgesiyle kontrol edin." : "Watch the Larp-Purple mark come together at sunset. Drag the timeline to explore the nine-second animation."}</p>
          <p role="status" data-fallback hidden>${tr ? "3B görünüm açılamadı. Arayüz turunu GIF olarak izleyebilirsiniz." : "3D view unavailable. Try the launcher GIF instead."}</p>
          <a class="text-link" href="#performance">${tr ? "Larp-Purple ölçümleri" : "Larp-Purple benchmarks"} <span aria-hidden="true">→</span></a>
        </div>
      </div>
    </section>

    <section class="wrap history section" tabindex="0" id="releases">
      <h2>${t.history}</h2>
      ${releases.slice(0, 8).map(release => `<div class="release-row">
        <span><strong>${escape(release.tag_name)}</strong> <span class="release-type">${release.prerelease ? t.published : t.release}</span></span>
        <time datetime="${escape(release.published_at)}">${new Intl.DateTimeFormat(lang, {dateStyle: "medium", timeZone: "UTC"}).format(new Date(release.published_at))}</time>
        <a class="text-link" href="${escape(release.html_url)}">${t.notes} ${arrow}</a>
      </div>`).join("")}
      <md-outlined-button class="all-releases" href="${repo}/releases">${t.releases} ${arrow}</md-outlined-button>
      <noscript><a href="${repo}/releases">${t.releases}</a></noscript>
    <footer><div class="footer">
    <a class="brand" href="#home">${logo}</a><p>${t.footer}</p>
    <div><a href="${repo}">${t.source} ${arrow}</a><a href="${docs}/LICENSE">GPL-3.0-or-later</a></div>
    </div></footer>
    </section>
  </main>
</body>
</html>
`;
}

await mkdir(resolve(out, "en"), {recursive: true});
await cp(new URL("./assets", import.meta.url), resolve(out, "assets"), {recursive: true});
await writeFile(resolve(out, "assets/bay.svg"), bay());
await writeFile(resolve(out, stylesheet), css);
await mkdir(resolve(out, "tr"), {recursive: true});
await build({
  entryPoints: [fileURLToPath(new URL("./console.mjs", import.meta.url))],
  outdir: out, splitting: true, bundle: true, minify: true, format: "esm",
  legalComments: "linked"
});
await cp(new URL("./node_modules/three/LICENSE", import.meta.url), resolve(out, "three-license.txt"));
const font = new URL("./node_modules/@fontsource-variable/manrope/", import.meta.url);
for (const subset of ["latin", "latin-ext"]) {
  await cp(new URL(`files/manrope-${subset}-wght-normal.woff2`, font), resolve(out, `${subset}.woff2`));
}
await cp(new URL("LICENSE", font), resolve(out, "manrope-license.txt"));
await writeFile(resolve(out, "index.html"), page("en", "./"));
await writeFile(resolve(out, "en/index.html"), page("en", "../"));
await writeFile(resolve(out, "tr/index.html"), page("tr", "../"));
