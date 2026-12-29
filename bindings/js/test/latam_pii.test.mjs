// Pruebas del paquete de JavaScript. Todos los números son inventados.
// Compila primero: npm ci && npm run build
import { test } from "node:test";
import assert from "node:assert/strict";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const { Detector, Vault, countries, isValid } = require("latam-pii");

test("oculta y restaura", () => {
  const original = "Cliente con DNI 12345678, RUC 20123456786.";
  const r = new Detector().redact(original);
  assert.equal(r.text, "Cliente con DNI [PE_DNI_1], RUC [PE_RUC_1].");
  assert.equal(r.vault.restore(r.text), original);
  assert.equal(r.vault.size, 2);
});

test("posiciones en UTF-16 con tildes y emojis", () => {
  const texto = "Señor Núñez 👋, su DNI es 12345678.";
  const [f] = new Detector().detect(texto);
  assert.equal(texto.slice(f.start, f.end), "12345678");
  assert.equal(f.kind, "PE_DNI");
  assert.equal(f.country, "PE");
  assert.equal(f.checksumValid, false);
  assert.equal(f.hasContext, true);
});

test("opciones", () => {
  const d = new Detector({ countries: ["pe"], kinds: ["PE_RUC"] });
  assert.deepEqual(d.kinds(), ["PE_RUC"]);
  assert.deepEqual(
    d.detect("DNI 12345678 y RUC 20123456786").map((f) => f.kind),
    ["PE_RUC"],
  );
  assert.equal(new Detector({ minConfidence: 0.9 }).detect("DNI 12345678").length, 0);
});

test("estilos", () => {
  const d = new Detector();
  assert.equal(d.redact("RUC 20123456786", "label").text, "RUC [PE_RUC]");
  assert.equal(d.redact("RUC 20123456786", "mask").text, "RUC ***********");
  assert.throws(() => d.redact("x", "otro"), /estilo desconocido/);
});

test("vault en JSON", () => {
  const r = new Detector().redact("CPF 123.456.789-09");
  const v = Vault.fromJSONString(r.vault.toJSONString());
  assert.equal(v.restore("[BR_CPF_1]"), "123.456.789-09");
  assert.throws(() => Vault.fromJSONString("{"), /vault inválido/);
});

test("errores claros", () => {
  assert.throws(() => new Detector({ countries: ["XX"] }), /país no soportado/);
  assert.throws(() => new Detector({ pais: ["PE"] }), /opciones inválidas/);
});

test("países", () => {
  assert.deepEqual(new Set(countries()), new Set(["PE", "MX", "CO", "AR", "CL", "EC", "VE", "BR", "UY"]));
});

test("validar un número", () => {
  assert.equal(isValid("PE_RUC", "20123456786"), true);
  assert.equal(isValid("pe_ruc", "20123456787"), false);
  assert.equal(isValid("BR_CPF", "123.456.789-09"), true);
  assert.throws(() => isValid("XX", "1"), /tipo no soportado/);
});

test("restaurar tolerante y marcadores desconocidos", () => {
  const r = new Detector().redact("DNI 12345678");
  assert.equal(r.vault.restore("[ pe_dni_1 ]"), "12345678");
  assert.deepEqual(r.vault.unknownPlaceholders("[PE_DNI_1] [PE_DNI_5]"), ["[PE_DNI_5]"]);
});
