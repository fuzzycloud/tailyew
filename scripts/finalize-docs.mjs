// Verify Trunk's local assets and keep generated HTML clean for review.
import { readFile, writeFile, access } from "node:fs/promises";
import { resolve } from "node:path";

const directory = resolve("docs");
const html = await readFile(resolve(directory, "index.html"), "utf8");
const assets = [...html.matchAll(/["']\.\/([^"']+)["']/g)].map(match => match[1]);
if (!assets.some(asset => asset.endsWith(".wasm"))) {
  throw new Error("Documentation build is missing its WebAssembly asset");
}
await Promise.all(assets.map(asset => access(resolve(directory, asset))));
await writeFile(resolve(directory, "index.html"), html.split("\n").map(line => line.trimEnd()).join("\n"));
await writeFile(resolve(directory, ".nojekyll"), "");
await writeFile(resolve(directory, "third-party-notices.txt"), await readFile("THIRD_PARTY_NOTICES.md", "utf8"));
const colophon = await readFile(resolve(directory, "colophon/index.html"), "utf8");
for (const url of ["https://fuzzycloud.in/", "https://kunjan.in/"]) {
  if (!html.includes(`href="${url}"`) || !colophon.includes(`href="${url}"`)) {
    throw new Error(`Missing static maintainer attribution: ${url}`);
  }
}
for (const document of [html, colophon]) {
  for (const match of document.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)) JSON.parse(match[1]);
}
await access(resolve(directory, "sitemap.xml"));
console.log(`Verified ${new Set(assets).size} documentation assets.`);
