import { readFile, access } from "node:fs/promises";
import { dirname, resolve, basename, relative } from "node:path";
import { execFileSync } from "node:child_process";

const root = process.cwd();
const documents = ["PROJECT.md", "README.md", "ROADMAP.md", "SCHEDULE.md", "MVP_RELEASE.md", ".tasks/plan.md"];
const missingLinks = [];
let checkedLinks = 0;
for (const file of documents) {
  const text = await readFile(file, "utf8");
  for (const match of text.matchAll(/\[[^\]\n]+\]\(([^)\n]+)\)/g)) {
    const target = match[1].replace(/^<|>$/g, "");
    if (/^(?:[a-z]+:|#)/i.test(target)) continue;
    const path = decodeURIComponent(target.split("#")[0]);
    checkedLinks++;
    try { await access(resolve(dirname(resolve(file)), path)); }
    catch { missingLinks.push({ file, target }); }
  }
}
const changed = [...new Set([
  ...execFileSync("git", ["diff", "--name-only"], { encoding: "utf8" }).trim().split("\n"),
  ...execFileSync("git", ["ls-files", "--others", "--exclude-standard"], { encoding: "utf8" }).trim().split("\n"),
])].filter(file => /^(?:apps\/desktop|crates|packages|scripts)\//.test(file) && /\.(?:rs|ts|tsx|mjs)$/.test(file));
const missingIndices = [];
for (const file of changed) {
  let directory = dirname(resolve(file));
  let indexed = false;
  const candidates = [resolve(directory, "source.md"), resolve(directory, "../src/source.md")];
  while (directory.startsWith(root) && directory !== root) {
    candidates.push(resolve(directory, "source.md"));
    directory = dirname(directory);
  }
  for (const candidate of new Set(candidates)) {
    try {
      const index = await readFile(candidate, "utf8");
      if (index.includes(basename(file))) { indexed = true; break; }
      for (const token of index.matchAll(/`([^`\n]+\.(?:rs|ts|tsx|mjs))`/g)) {
        if (!token[1].includes("*")) continue;
        const escaped = token[1].split("*").map(part => part.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("[^/]*");
        if (new RegExp("^" + escaped + "$").test(relative(dirname(candidate), resolve(file)))) indexed = true;
      }
      if (indexed) break;
    } catch (error) { if (error.code !== "ENOENT") throw error; }
  }
  if (!indexed) missingIndices.push(file);
}
console.log(JSON.stringify({ checkedLinks, missingLinks, changedSources: changed.length, missingIndices }, null, 2));
if (missingLinks.length || missingIndices.length) process.exitCode = 1;
