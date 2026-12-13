// Keep the catalog's public prop tables aligned with the actual Rust structs.
// Run after editing component props. --check validates without rewriting files.
import { readFile, writeFile, readdir } from "node:fs/promises";

const path = "demo_components/src/catalog_data.rs";
const original = await readFile(path, "utf8");
const cssFiles = (await readdir("node_modules/daisyui/components")).filter(name => name.endsWith(".css"));
const cssSource = (await Promise.all(cssFiles.map(name => readFile(`node_modules/daisyui/components/${name}`, "utf8")))).join("\n");
const cssClasses = new Set([...cssSource.matchAll(/\.([a-z][a-z0-9-]+)/g)].map(match => match[1]));
let changed = false;
const parts = original.split("ComponentDoc {");
const stringValues = text => [...text.matchAll(/"(?:[^"\\]|\\.)*"/g)].map(match => JSON.parse(match[0]));
const parseProps = body => [...body.matchAll(/((?:\s*#\[[^\n]*\]\s*)*)pub\s+(\w+):\s*([^,\n]+),/g)].map(([, attributes, field, type]) => {
  const defaultValue = attributes.includes("prop_or_default") ? "Default" : /prop_or\((.*)\)/.exec(attributes)?.[1] ?? "Required";
  return [field, type.trim(), defaultValue];
});
const formatRows = rows => rows.map(row => `(${row.map(value => JSON.stringify(value)).join(", ")})`).join(", ");
for (let i = 1; i < parts.length; i++) {
  let entry = parts[i];
  const slug = /slug:\s*"([^"]+)"/.exec(entry)?.[1];
  const name = /name:\s*"([^"]+)"/.exec(entry)?.[1];
  const module = /module:\s*"([^"]+)"/.exec(entry)?.[1];
  if (!slug || !name || !module) throw new Error("Invalid catalog entry");
  const sourceModule = slug === "validator" ? "text_input" : module;
  const propsName = slug === "validator" ? "TextInput" : name;
  const source = await readFile(`daisyui/src/${sourceModule}.rs`, "utf8");
  const structs = [...source.matchAll(/pub struct (\w+Props)\s*\{([\s\S]*?)\n\}/g)].map(([, name, body]) => [name, parseProps(body)]);
  const main = structs.find(([name]) => name === `${propsName}Props`);
  const existing = /props:\s*&\[([\s\S]*?)\],\s*part_props:/.exec(entry);
  if (!existing) throw new Error(`Missing prop table: ${slug}`);
  if (main && JSON.stringify(main[1].flat()) !== JSON.stringify(stringValues(existing[1]))) {
    entry = entry.replace(existing[0], `props: &[${formatRows(main[1])}],\n        part_props:`);
  } else if (!main) {
    entry = entry.replace("Vec<ComponentVariant>", `Vec<${name}Variant>`);
  }
  const extra = structs.filter(([name]) => name !== `${propsName}Props`);
  const extraSection = /part_props:\s*&\[([\s\S]*?)\],\s*variants:/.exec(entry);
  if (!extraSection) throw new Error(`Missing part prop section: ${slug}`);
  const flattened = extra.flatMap(([name, rows]) => [name, ...rows.flat()]);
  if (JSON.stringify(flattened) !== JSON.stringify(stringValues(extraSection[1]))) {
    entry = entry.replace(extraSection[0], `part_props: &[${extra.map(([name, rows]) => `(${JSON.stringify(name)}, &[${formatRows(rows)}])`).join(", ")}],\n        variants:`);
  }
  const elements = [...new Set([...source.matchAll(/(?:function_component\(|styled_component!\()\s*(\w+)/g)].map(match => match[1]))];
  const elementSection = /parts:\s*&\[([^\]]*)\]/.exec(entry);
  if (!elementSection) throw new Error(`Missing elements: ${slug}`);
  if (JSON.stringify(elements) !== JSON.stringify(stringValues(elementSection[1]))) {
    entry = entry.replace(elementSection[0], `parts: &[${elements.map(name => JSON.stringify(name)).join(", ")}]`);
  }
  const variantSection = /variants:\s*&\[([\s\S]*?)\],\s*\}/.exec(entry);
  if (!variantSection) throw new Error(`Missing variants: ${slug}`);
  const seen = new Set();
  const variants = [...source.matchAll(/(\w+)\s*=>\s*"([^"]+)"/g)].map(match => [match[1], match[2]]).filter(row => {
    const key = JSON.stringify(row);
    if (!row[1].split(" ").every(name => cssClasses.has(name)) || seen.has(key)) return false;
    seen.add(key); return true;
  });
  if (JSON.stringify(variants.flat()) !== JSON.stringify(stringValues(variantSection[1]))) {
    entry = entry.replace(variantSection[0], `variants: &[${variants.map(row => `(${row.map(value => JSON.stringify(value)).join(", ")})`).join(", ")}],\n    }`);
  }
  if (entry !== parts[i]) {
    if (process.argv.includes("--check")) throw new Error(`Stale prop table: ${slug}. Run npm run docs:sync-api, then cargo fmt --all.`);
    parts[i] = entry;
    changed = true;
  }
}
if (changed) await writeFile(path, parts.join("ComponentDoc {"));
console.log("Verified component prop references against Rust source.");
