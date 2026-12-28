// `import` y `require()` deben cargar el paquete y dar lo mismo.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import * as esm from "latam-pii";

const cjs = createRequire(import.meta.url)("latam-pii");

test("import y require exportan lo mismo", () => {
  const nombres = ["Detector", "Redaction", "Vault", "countries", "isValid"];
  assert.deepEqual(Object.keys(esm).sort(), nombres);
  assert.deepEqual(Object.keys(cjs).sort(), nombres);
});

test("import y require dan el mismo resultado", () => {
  const texto = "DNI Nº12345678 y RUC 20123456786";
  for (const api of [esm, cjs]) {
    const r = new api.Detector().redact(texto);
    assert.equal(r.text, "DNI Nº[PE_DNI_1] y RUC [PE_RUC_1]");
    assert.equal(r.vault.restore(r.text), texto);
  }
});
