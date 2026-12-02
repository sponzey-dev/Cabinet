import { copyFile, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";

import { build } from "esbuild";

const require = createRequire(import.meta.url);
const CSS_IMPORT_PATTERN = /^\s*@import\s+["']([^"']+)["'];\s*$/gm;

export async function buildDesktopAssets(root) {
  const publicDir = join(root, "apps", "desktop", "public");
  const distDir = join(root, "apps", "desktop", "dist");
  const indexHtml = join(distDir, "index.html");
  const stylesCss = join(distDir, "styles.css");
  const appBundle = join(distDir, "app.bundle.js");
  const cabinetStylesCss = join(publicDir, "styles.css");
  const crepeCommonCss = join(root, "node_modules", "@milkdown", "crepe", "lib", "theme", "common", "style.css");
  const crepeThemeCss = join(root, "node_modules", "@milkdown", "crepe", "lib", "theme", "crepe", "style.css");

  await rm(distDir, { recursive: true, force: true });
  await mkdir(distDir, { recursive: true });
  await copyFile(join(publicDir, "index.html"), indexHtml);
  const [crepeCommon, crepeTheme, cabinetStyles] = await Promise.all([
    bundleCssImports(crepeCommonCss),
    bundleCssImports(crepeThemeCss),
    readFile(cabinetStylesCss, "utf8"),
  ]);
  await writeFile(stylesCss, [
    "/* Bundled from @milkdown/crepe/theme/common/style.css. */",
    crepeCommon,
    "/* Bundled from @milkdown/crepe/theme/classic.css. */",
    crepeTheme,
    "/* Bundled from apps/desktop/public/styles.css. */",
    cabinetStyles,
  ].join("\n\n"));
  const buildResult = await build({
    absWorkingDir: root,
    entryPoints: ["apps/desktop/src/desktop_entry.ts"],
    outfile: appBundle,
    bundle: true,
    format: "iife",
    target: "es2022",
    logLevel: "silent",
    metafile: true,
  });

  const sourcePaths = Object.freeze([...new Set([
    "apps/desktop/public/index.html",
    "apps/desktop/public/styles.css",
    "apps/desktop/package.json",
    "package-lock.json",
    "scripts/desktop_asset_builder.mjs",
    ...Object.keys(buildResult.metafile.inputs)
      .map((path) => path.replaceAll("\\", "/"))
      .filter((path) => !path.startsWith("/") && !path.startsWith("../") && !path.includes("node_modules/")),
  ])].sort());

  return { distDir, indexHtml, stylesCss, appBundle, sourcePaths };
}

async function bundleCssImports(cssFilePath, seen = new Set()) {
  const normalizedPath = resolve(cssFilePath);
  if (seen.has(normalizedPath)) {
    return "";
  }
  seen.add(normalizedPath);

  const css = await readFile(normalizedPath, "utf8");
  const replacements = [];
  for (const match of css.matchAll(CSS_IMPORT_PATTERN)) {
    const [statement, specifier] = match;
    const importedPath = resolveCssImport(normalizedPath, specifier);
    replacements.push({
      statement,
      bundledCss: [
        `/* Begin ${specifier}. */`,
        await bundleCssImports(importedPath, seen),
        `/* End ${specifier}. */`,
      ].join("\n"),
    });
  }

  return replacements.reduce(
    (bundledCss, replacement) => bundledCss.replace(replacement.statement, replacement.bundledCss),
    css,
  );
}

function resolveCssImport(fromFilePath, specifier) {
  if (specifier.startsWith(".") || specifier.startsWith("/")) {
    return resolve(dirname(fromFilePath), specifier);
  }

  return require.resolve(specifier, { paths: [dirname(fromFilePath)] });
}
