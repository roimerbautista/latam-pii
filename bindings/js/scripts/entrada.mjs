// Punto de entrada del paquete: carga el WebAssembly incluido en el propio
// archivo, así funciona igual en Node, navegadores y bundlers sin configurar nada.
import { initSync } from "../pkg-web/latam_pii.js";
import wasm from "../pkg-web/latam_pii_bg.wasm";

initSync({ module: wasm });

export { Detector, Redaction, Vault, countries, isValid } from "../pkg-web/latam_pii.js";
