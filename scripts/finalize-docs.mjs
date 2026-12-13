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
console.log(`Verified ${new Set(assets).size} documentation assets.`);
