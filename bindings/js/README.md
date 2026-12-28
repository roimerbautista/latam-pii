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

Con CommonJS: `const { Detector } = require("latam-pii");`. Funciona en Node 20 o superior y en navegadores con cualquier bundler, sin configurar nada: el WebAssembly va dentro del paquete.

Las posiciones (`start`, `end`) están en unidades UTF-16, así que `texto.slice(f.start, f.end)` devuelve el documento aunque haya tildes o emojis. `redact(texto, "label")` o `"mask"` ocultan sin marcador reversible. `vault.toJSONString()` y `Vault.fromJSONString()` guardan el vault: contiene datos personales.

## Compilar desde el código

```bash
cargo install wasm-pack   # o: npm install -g wasm-pack
cd bindings/js
npm ci
npm run build
npm test
```

Más detalles en el [README principal](https://github.com/roimerbautista/latam-pii).
