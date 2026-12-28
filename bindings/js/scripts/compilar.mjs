// Compila el paquete de npm en `dist/`: un archivo para `import` y otro para
// `require()`, los dos con el WebAssembly incluido. Necesita wasm-pack.
import { execSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

process.chdir(fileURLToPath(new URL("..", import.meta.url)));

execSync("wasm-pack build --release --target web --out-dir pkg-web --out-name latam_pii", {
  stdio: "inherit",
});

rmSync("dist", { recursive: true, force: true });
mkdirSync("dist");
for (const [format, outfile] of [
  ["esm", "dist/latam_pii.js"],
  ["cjs", "dist/latam_pii.cjs"],
]) {
  await build({
    entryPoints: ["scripts/entrada.mjs"],
    bundle: true,
    format,
    outfile,
    platform: "neutral",
    target: "es2022",
    loader: { ".wasm": "binary" },
    logOverride: { "empty-import-meta": "silent" },
  });
  // El código de wasm-bindgen que busca el .wasm aparte no se usa y debe quedar fuera:
  // los bundlers lo seguirían y fallarían.
  if (readFileSync(outfile, "utf8").includes("new URL(")) {
    throw new Error(`${outfile} todavía busca el .wasm como archivo aparte`);
  }
}

// Los tipos son los de wasm-pack, sin las funciones de carga, que aquí no se exportan.
const tipos = readFileSync("pkg-web/latam_pii.d.ts", "utf8");
const corte = tipos.indexOf("export type InitInput");
if (corte < 0) throw new Error("no encuentro dónde cortar los tipos de wasm-pack");
for (const archivo of ["dist/latam_pii.d.ts", "dist/latam_pii.d.cts"]) {
  writeFileSync(archivo, `${tipos.slice(0, corte).trimEnd()}\n`);
}
