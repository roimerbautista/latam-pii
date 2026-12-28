# latam-pii para JavaScript

Detecta y oculta documentos de identidad latinoamericanos (DNI, RUC, CPF, CNPJ, CURP, RFC, NIT, CUIT, RUT…) antes de enviar texto a un modelo de IA. Es el mismo núcleo en Rust, compilado a WebAssembly.

```bash
npm install latam-pii
```

```js
import { Detector } from "latam-pii";

const detector = new Detector({ countries: ["PE"] }); // opciones: countries, kinds, minConfidence
const r = detector.redact("Cliente con DNI 12345678, RUC 20123456786.");
console.log(r.text); // Cliente con DNI [PE_DNI_1], RUC [PE_RUC_1].

const respuesta = "Registré el RUC [PE_RUC_1]."; // lo que devuelve el modelo
console.log(r.vault.restore(respuesta)); // Registré el RUC 20123456786.
```

Las posiciones (`start`, `end`) están en unidades UTF-16, así que `texto.slice(f.start, f.end)` devuelve el documento aunque haya tildes o emojis. `redact(texto, "label")` o `"mask"` ocultan sin marcador reversible. `vault.toJSONString()` y `Vault.fromJSONString()` guardan el vault: contiene datos personales.

## Compilar desde el código

```bash
cargo install wasm-pack   # o: npm install -g wasm-pack
cd bindings/js
wasm-pack build --target nodejs --out-dir pkg-node --out-name latam_pii
node --test test/latam_pii.test.mjs
```

Para navegador o bundlers usa `--target web` o `--target bundler`.

Más detalles en el [README principal](https://github.com/roimerbautista/latam-pii).
