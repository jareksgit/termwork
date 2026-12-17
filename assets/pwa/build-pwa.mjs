import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import { copyFile, mkdir, mkdtemp, readdir, readFile, rename, rm, writeFile } from "node:fs/promises";
import { join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const target = join(root, "target");
const output = join(target, "termwork-pwa");
const cargoTarget = join(output, "build");
const source = fileURLToPath(new URL("./", import.meta.url));
const registrationMarker = "<!-- termwork-pwa-registration -->";
const releaseMarker = "__TERMWORK_RELEASE__";
const basePath = (process.env.TERMWORK_BASE_PATH ?? "").replace(/\/$/, "");
if (!/^(\/[\w.-]+)*$/.test(basePath) || basePath.split("/").some(part => part === "." || part === "..")) {
    throw new Error("TERMWORK_BASE_PATH must be a URL path such as /termwork.");
}
const args = process.argv.slice(2);
if (args.some(arg => arg !== "--offline")) {
    throw new Error("Usage: node assets/pwa/build-pwa.mjs [--offline]");
}

await mkdir(target, { recursive: true });
const staging = await mkdtemp(join(target, ".termwork-pwa-"));
try {
    // Dioxus 0.7 keeps previous hashed assets in its build folder.
    await rm(join(cargoTarget, "dx", "termwork", "release", "web", "public"), {
        recursive: true,
        force: true,
    });
    const baseArgs = basePath ? ["--base-path", basePath.slice(1)] : [];
    const build = spawnSync("dx", [
        "bundle", "--platform", "web", "--release", "--locked", "--out-dir", staging, ...baseArgs, ...args,
    ], { cwd: root, env: { ...process.env, CARGO_TARGET_DIR: cargoTarget }, stdio: "inherit" });
    if (build.error) throw build.error;
    if (build.status !== 0) throw new Error(`Dioxus bundle failed (${build.status ?? build.signal}).`);

    const publicDir = join(staging, "public");
    const indexPath = join(publicDir, "index.html");
    const index = await readFile(indexPath, "utf8");
    if (!index.includes(registrationMarker)) {
        throw new Error("Missing PWA registration marker in the Dioxus index.html.");
    }
    const html = index
        .replace(/href="\/(assets\/favicon\.ico|manifest\.webmanifest|icons\/apple-touch-icon\.png)"/g,
            (_, path) => `href="${basePath}/${path}"`)
        .replace(registrationMarker, `<script src="${basePath}/register-pwa.js" data-release="${releaseMarker}" defer></script>`);
    await writeFile(indexPath, html);
    await copyFile(join(source, "register.js"), join(publicDir, "register-pwa.js"));

    if (basePath) {
        const manifestPath = join(publicDir, "manifest.webmanifest");
        const manifest = JSON.parse(await readFile(manifestPath, "utf8"));
        const startUrl = basePath + "/";
        manifest.id = startUrl;
        manifest.start_url = startUrl;
        manifest.scope = startUrl;
        await writeFile(manifestPath, JSON.stringify(manifest, null, 2) + "\n");
    }

    const files = await readdir(publicDir, { recursive: true, withFileTypes: true });
    const paths = files
        .filter(file => file.isFile())
        .map(file => relative(publicDir, join(file.parentPath, file.name)))
        .sort();
    const precache = await Promise.all(paths.map(async path => {
        const bytes = await readFile(join(publicDir, path));
        const integrity = "sha256-" + createHash("sha256").update(bytes).digest("base64");
        const url = path.split(sep).map(encodeURIComponent).join("/");
        return [url, integrity];
    }));

    const worker = await readFile(join(source, "service-worker.js"), "utf8");
    // Hash the unversioned release first, then include its ID in the HTML and
    // recalculate the HTML integrity so the browser verifies the actual bytes.
    const version = createHash("sha256").update(JSON.stringify(precache)).update(worker).digest("hex").slice(0, 20);
    const versionedHtml = html.replace(releaseMarker, version);
    await writeFile(indexPath, versionedHtml);
    const indexEntry = precache.find(([path]) => path === "index.html");
    indexEntry[1] = "sha256-" + createHash("sha256").update(versionedHtml).digest("base64");
    const entries = JSON.stringify(precache);
    await writeFile(join(publicDir, "sw.js"),
        `const version = ${JSON.stringify(version)};\nconst precache = ${entries};\n\n${worker}`);

    await mkdir(output, { recursive: true });
    const deployment = join(output, "public");
    await rm(deployment, { recursive: true, force: true });
    await rename(publicDir, deployment);
    console.log(`Termwork PWA ${version}: ${deployment}`);
} finally {
    await rm(staging, { recursive: true, force: true });
}
