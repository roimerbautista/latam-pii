# latam-pii

**Español** · [English](#english)

Librería en Rust que detecta y oculta documentos de identidad latinoamericanos en un texto **antes de enviarlo a un modelo de IA**, y que después restaura los valores en la respuesta del modelo.

```text
Entrada:   Hola, soy Ana (DNI 12345678) y facturo al RUC 20123456786.
Al modelo: Hola, soy Ana (DNI [PE_DNI_1]) y facturo al RUC [PE_RUC_1].
```

> **Estado:** versión 0.2.0. Cubre **Perú**, **Brasil**, **México**, **Colombia**, **Argentina**, **Chile**, **Ecuador**, **Venezuela** y **Uruguay**.

## Por qué

Las herramientas abiertas más usadas para ocultar datos personales (como Microsoft Presidio) traen reconocedores para EE. UU., Europa y Asia, pero no para los documentos de Perú, México, Chile, Colombia, Argentina o Brasil. Esta librería llena ese hueco con reglas públicas y dígitos verificadores, sin modelos pesados, en un núcleo rápido que se usa desde Rust, Python, JavaScript o la consola.

## Documentos soportados

| Código | Documento | Cómo se valida |
|---|---|---|
| `PE_RUC` | RUC de Perú (prefijos 10, 15, 17 y 20) | Dígito verificador. Se detecta sin contexto. |
| `PE_DNI` | DNI de Perú (8 dígitos, con o sin carácter verificador) | Necesita una palabra clave cerca («DNI», «documento de identidad»…). Si trae el carácter verificador (`12345678-1` o `12345678-E`), también se comprueba. |
| `PE_CE` | Carné de extranjería de Perú (8 a 12 caracteres, puede tener letras) | Necesita una palabra clave cerca («CE», «carné de extranjería», «CPP», «PTP»…). No tiene un dígito verificador estándar. |
| `BR_CPF` | CPF de Brasil | Dos dígitos verificadores. Se detecta sin contexto. |
| `BR_CNPJ` | CNPJ de Brasil, también el alfanumérico que se emite desde julio de 2026 | Dos dígitos verificadores. El alfanumérico sin puntos ni barra necesita contexto («CNPJ»). |
| `MX_CURP` | CURP de México | Fecha, sexo, entidad y dígito verificador. Se detecta sin contexto. |
| `MX_RFC` | RFC de México con homoclave (personas y empresas) | Fecha y dígito verificador. Si el verificador no cuadra (pasa con RFC antiguos), igual se oculta si hay «RFC» antes, con menos confianza. |
| `CO_NIT` | NIT de Colombia | Dígito de verificación de la DIAN. Con guion se detecta sin contexto; sin guion necesita «NIT» cerca. |
| `CO_CC` | Cédula de ciudadanía de Colombia | Necesita una palabra clave cerca («cédula», «C.C.»). |
| `CO_RADICADO` | Radicado de un proceso judicial de Colombia (código único del proceso, 23 dígitos) | Sin dígito verificador: se revisan el departamento, el año y el consecutivo. Completo, con dos guiones o más y sin espacios (`11001-31-03-001-2099-00123-00` o `11001-3103-001-2099-00123-00`) se detecta sin contexto; de otra forma, o sin los dos últimos dígitos, necesita una palabra como «radicado», «proceso», «expediente», «tutela» o «CUI» cerca. |
| `AR_CUIT` | CUIT / CUIL de Argentina | Dígito verificador. Se detecta sin contexto. |
| `AR_DNI` | DNI de Argentina | Necesita una palabra clave cerca («DNI»). |
| `CL_RUT` | RUT / RUN de Chile | Dígito verificador (0-9 o K). Con guion se detecta sin contexto; sin guion necesita «RUT» o «RUN» cerca. |
| `EC_CI` | Cédula de identidad de Ecuador | Provincia, tercer dígito y verificador. Sin guion necesita «cédula» o «C.I.» cerca. |
| `EC_RUC` | RUC de Ecuador (persona natural, sociedad o entidad pública) | Verificador según el tipo. Se detecta sin contexto. |
| `VE_RIF` | RIF de Venezuela (V, E, J, P o G) | Dígito verificador. Se detecta sin contexto. |
| `VE_CI` | Cédula de identidad de Venezuela | Escrita como `V-12.345.678` se detecta sola; si no, necesita «cédula» o «C.I.» cerca. |
| `UY_RUT` | RUT de Uruguay (12 dígitos) | Prefijo de departamento, bloque `001` y dígito verificador. Se detecta sin contexto. |
| `UY_CI` | Cédula de identidad de Uruguay | Dígito verificador (6 o 7 dígitos de cuerpo). Con guion se detecta sin contexto; sin guion necesita «cédula» o «C.I.» cerca. |

El radicado no es un documento de identidad, pero con él cualquiera puede consultar en línea las partes de un proceso judicial, así que también se oculta.

¿Falta tu país? Revisa [CONTRIBUTING.md](CONTRIBUTING.md): agregar uno es una contribución pequeña y bienvenida.

Un mismo número puede ser válido en dos países (por ejemplo, `20123456786` es RUC peruano y CUIT argentino). Gana el que tenga su palabra clave cerca; si ninguno la tiene, gana el país que va primero en `countries(...)`. Por defecto el orden es Perú, México, Colombia, Argentina, Chile, Ecuador, Venezuela, Brasil y Uruguay; si tus textos son de un solo país, elige solo ese.

## Cómo se usa

### Desde Rust

```bash
cargo add latam-pii
```

```rust
use latam_pii::Detector;

let detector = Detector::new();
let r = detector.redact("Cliente con DNI 12345678, RUC 20123456786.");
assert_eq!(r.text, "Cliente con DNI [PE_DNI_1], RUC [PE_RUC_1].");

// Envías r.text al modelo. Con su respuesta, restauras los valores:
let respuesta = "Registré el RUC [PE_RUC_1].";
assert_eq!(r.vault.restore(respuesta), "Registré el RUC 20123456786.");

// Si el modelo cambia el formato del marcador, igual se restaura:
assert_eq!(r.vault.restore("RUC [pe_ruc_1]"), "RUC 20123456786");
// Y puedes saber qué marcadores no tienen valor (por ejemplo, inventados):
assert_eq!(r.vault.unknown_placeholders("[PE_DNI_9]"), vec!["[PE_DNI_9]"]);
```

Otras opciones:

```rust
use latam_pii::{Country, Detector, IdKind, Style};

// Solo ciertos países o documentos, y una confianza mínima.
let d = Detector::builder()
    .countries([Country::PE])
    .kinds([IdKind::PeRuc, IdKind::PeDni])
    .min_confidence(0.6)
    .build();

// Solo detectar, con posiciones y confianza.
for f in d.detect("RUC 20123456786") {
    println!("{} {} {:.2}", f.kind, f.text, f.confidence);
}

// Validar un número suelto, por ejemplo en un formulario.
assert!(latam_pii::is_valid(IdKind::PeRuc, "20123456786"));

// Otros estilos (no reversibles): [PE_RUC] o ***********
let etiqueta = d.redact_with("RUC 20123456786", Style::Label).text;
let mascara = d.redact_with("RUC 20123456786", Style::Mask).text;
```

El `vault` guarda los valores originales: contiene datos personales, así que guárdalo solo donde guardarías el texto original, y no lo envíes al modelo.

### Desde Python

```bash
pip install latam-pii
```

```python
import latam_pii

r = latam_pii.Detector(countries=["PE"]).redact("Mi DNI es 12345678")
print(r.text)                                  # Mi DNI es [PE_DNI_1]
print(r.vault.restore("DNI [PE_DNI_1] listo"))  # DNI 12345678 listo
```

En Python las posiciones (`start`, `end`) están en caracteres. Si ya usas Microsoft Presidio, `latam_pii.presidio.LatamPiiRecognizer` suma estos documentos a tu analizador. Más en [bindings/python](bindings/python/README.md).

### Desde JavaScript (WebAssembly)

```bash
npm install latam-pii
```

```js
import { Detector } from "latam-pii";

const r = new Detector({ countries: ["PE"] }).redact("Mi DNI es 12345678");
console.log(r.text);                                  // Mi DNI es [PE_DNI_1]
console.log(r.vault.restore("DNI [PE_DNI_1] listo"));  // DNI 12345678 listo
```

Funciona con `import` y con `require()` en Node 20 o superior, y en navegadores con cualquier bundler. En JavaScript las posiciones están en unidades UTF-16. Más detalles y cómo compilarlo, en [bindings/js](bindings/js/README.md).

### Desde la consola

```bash
cargo install latam-pii-cli

latam-pii detect archivo.txt
latam-pii redact archivo.txt --vault-out vault.json > oculto.txt
latam-pii restore respuesta.txt --vault vault.json
latam-pii kinds
latam-pii --help
```

También lee de la entrada estándar: `echo "DNI 12345678" | latam-pii redact`.

### Probarlo desde el código fuente

```bash
git clone https://github.com/roimerbautista/latam-pii
cd latam-pii
cargo test --workspace
cargo run -p latam-pii-cli -- redact <<< "Mi DNI es 12345678"
```

## Cómo decide

1. Cada documento tiene un patrón (por ejemplo, 11 dígitos que empiezan en 10, 15, 17 o 20 para el RUC).
2. Si el documento tiene dígito verificador, se comprueba. Los algoritmos se contrastan con [python-stdnum](https://github.com/arthurdejong/python-stdnum), una implementación independiente (ver `scripts/gen_fixtures.py`).
3. Si no lo tiene (como el DNI de 8 dígitos), solo se acepta con una palabra clave cerca, para no confundirlo con un pedido, un monto o un teléfono.
4. La confianza parte en 0,5 y sube con el dígito verificador (+0,3), el contexto (+0,15) y el formato oficial (+0,05). Si dos hallazgos se cruzan, gana el de mayor confianza.

Un dígito verificador mal escrito no deja pasar el documento: si su propia palabra clave va antes del número («RUC 20123456785», «CPF 123.456.789-00»), se oculta igual, con menos confianza y `checksum_valid` en falso. Las palabras genéricas como «documento» no alcanzan para esto. `is_valid` sigue diciendo que el número no es válido.

Sobre las palabras clave:

- Se buscan hasta 48 caracteres antes del número y 24 después. No cuentan si en medio hay otro número largo: en «DNI 12345678 y pedido 87654321» solo se oculta el primero. Una hora o una fecha en medio (como en un chat) no las corta.
- Además de las de cada documento, sirven «documento», «identificación» e «identidad», pero solo justo antes del número (`Nro. de documento: 12345678`): en «el documento factura F0012345» no cuentan. No valen para el carné de extranjería, las cédulas de Colombia y Uruguay ni el DNI argentino, que aceptan números demasiado comunes, ni para el radicado judicial, que no es un documento de identidad. A esas dos cédulas y al DNI argentino sí les sirve una frase inequívoca justo antes: «documento de identidad» o «nro. de documento», con un poco menos de confianza (+0,10).
- Dos números separados por una coma o una barra (`20123456786,20512345671`, como en un CSV) se revisan por separado. Si la coma parece decimal o de miles (`12345678,50`), se toma como una cantidad y no se oculta.
- Las siglas cortas y ambiguas («CC», «CI», «CE», «RUN», «CDI») solo cuentan en mayúsculas, o con mayúscula inicial y dos puntos justo antes del número (`Run: 123456785`): «150 cc» o «run the job» no son contexto.
- También vale la palabra pegada al número (`DNI:12345678`, `RUC20123456786`).
- Los números escritos con espacios (`50 690 972`, como en un dictado o una foto) se aceptan si hay una palabra clave cerca y no son un trozo de otro número más largo: en `+51 987 654 321` o en una tarjeta `4111 1111 1111 1111` no se busca un DNI.

### Cómo se mide

`crates/latam-pii/tests/corpus/` tiene textos realistas y ficticios (correos, chats, formularios, dictados por voz, OCR y textos sin documentos) con cada número marcado. El test cuenta, por tipo de texto, los números que quedaron visibles y lo que se ocultó de más; los dos deben ser cero. Para ver la tabla:

```bash
cargo run -p latam-pii --example corpus
```

Límites conocidos:

- Un número mal escrito, partido en varias líneas o escrito con dígitos de ancho completo (`１２３４５６７８`) puede pasar sin detectarse.
- Un número cualquiera puede coincidir por azar con un dígito verificador válido.
- Los documentos sin dígito verificador dependen de que haya una palabra clave cerca.

Revisa los resultados si los usas para algo crítico.

## Contribuir

Cada país nuevo es una contribución pequeña y clara. Lee [CONTRIBUTING.md](CONTRIBUTING.md) para ver cómo agregar uno. Todos los números de ejemplos y pruebas deben ser inventados: nunca uses documentos de personas o empresas reales.

## Licencia

[Apache-2.0](LICENSE).

---

## English

Rust library that detects and redacts Latin American ID numbers in text **before it is sent to an AI model**, and restores the original values in the model's answer.

```text
Input:     Hola, soy Ana (DNI 12345678) y facturo al RUC 20123456786.
To model:  Hola, soy Ana (DNI [PE_DNI_1]) y facturo al RUC [PE_RUC_1].
```

> **Status:** version 0.2.0. It covers **Peru**, **Brazil**, **Mexico**, **Colombia**, **Argentina**, **Chile**, **Ecuador**, **Venezuela** and **Uruguay**.

### Why

The most used open source PII tools (such as Microsoft Presidio) ship recognizers for the US, Europe and Asia, but none for the IDs of Peru, Mexico, Chile, Colombia, Argentina or Brazil. This library fills that gap with public rules and check digits, without heavy models, in a fast core usable from Rust, Python, JavaScript or the command line.

### Supported documents

| Code | Document | Validation |
|---|---|---|
| `PE_RUC` | Peru RUC (tax ID, prefixes 10, 15, 17, 20) | Check digit. Detected without context. |
| `PE_DNI` | Peru DNI (national ID, 8 digits, optional check character) | Requires a nearby keyword ("DNI", "documento de identidad"…). The check character is verified when present. |
| `PE_CE` | Peru foreigner ID card (carné de extranjería) | Requires a nearby keyword. |
| `BR_CPF` | Brazil CPF | Two check digits. Detected without context. |
| `BR_CNPJ` | Brazil CNPJ, including the alphanumeric format issued since July 2026 | Two check digits. Unformatted alphanumeric values require context. |
| `MX_CURP` | Mexico CURP | Date, sex, state and check digit. Detected without context. |
| `MX_RFC` | Mexico RFC with homoclave | Date and check digit; a wrong check digit (seen in old RFCs) lowers confidence but is still redacted. |
| `CO_NIT` | Colombia NIT | DIAN check digit. With a dash it needs no context; without one it needs "NIT" nearby. |
| `CO_CC` | Colombia citizen ID (cédula) | Requires a nearby keyword. |
| `CO_RADICADO` | Colombia court case number (radicado, 23 digits) | No check digit: department, year and sequence are checked. Complete, with two or more dashes and no spaces, it needs no context; otherwise it needs a nearby keyword ("radicado", "proceso"…). |
| `AR_CUIT` | Argentina CUIT / CUIL | Check digit. Detected without context. |
| `AR_DNI` | Argentina DNI | Requires a nearby keyword. |
| `CL_RUT` | Chile RUT / RUN | Check digit (0-9 or K). With a dash it needs no context; without one it needs "RUT" or "RUN" nearby. |
| `EC_CI` | Ecuador citizen ID (cédula) | Province, third digit and check digit. Without a dash it needs a nearby keyword. |
| `EC_RUC` | Ecuador RUC (individual, company or public entity) | Check digit by type. Detected without context. |
| `VE_RIF` | Venezuela RIF (V, E, J, P or G) | Check digit. Detected without context. |
| `VE_CI` | Venezuela citizen ID | Written as `V-12.345.678` it needs no context; otherwise it needs a nearby keyword. |
| `UY_RUT` | Uruguay RUT (12-digit tax ID) | Department prefix, `001` block and check digit. Detected without context. |
| `UY_CI` | Uruguay citizen ID (cédula) | Check digit (6- or 7-digit body). With a dash it needs no context; without one it needs a nearby keyword. |

The court case number is not an ID document, but anyone can look up the parties of a case online with it, so it is redacted too.

The same number can be valid in two countries (`20123456786` is both a Peruvian RUC and an Argentine CUIT). The one with its keyword nearby wins; otherwise the first country passed to `countries(...)` wins. If your texts come from one country, select only that one.

### Usage

```bash
cargo add latam-pii
```

```rust
use latam_pii::Detector;

let detector = Detector::new();
let r = detector.redact("Cliente con DNI 12345678, RUC 20123456786.");
assert_eq!(r.text, "Cliente con DNI [PE_DNI_1], RUC [PE_RUC_1].");
assert_eq!(r.vault.restore("RUC [PE_RUC_1]"), "RUC 20123456786");
```

JavaScript: `npm install latam-pii`, a WebAssembly package for Node 20+ (`import` or `require()`) and browsers (see [its README](bindings/js/README.md)); offsets are UTF-16 based.

Python: `pip install latam-pii` (see [its README](bindings/python/README.md)); offsets are character based. `latam_pii.presidio.LatamPiiRecognizer` plugs these documents into a Microsoft Presidio analyzer.

Command line: `cargo install latam-pii-cli`, then `latam-pii --help`.

The `vault` holds the original values, so it contains personal data: keep it wherever you would keep the original text and never send it to the model.

### How it decides

Each document has a pattern; check digits are verified when the document has one (cross-checked against python-stdnum); documents without a check digit are only accepted next to a keyword. Confidence starts at 0.5 and rises with a valid check digit (+0.3), context (+0.15) and official formatting (+0.05). Overlapping matches keep the most confident one. A number with a wrong check digit is still hidden when its own keyword comes right before it ("RUC 20123456785"), with lower confidence. Keywords count up to 48 characters before and 24 after the number, unless another long number sits in between; short ambiguous acronyms (CC, CI, CE, RUN, CDI) only count in uppercase; numbers written with spaces need a keyword. A realistic fictional corpus in `crates/latam-pii/tests/corpus/` measures leaks and false positives per text type (`cargo run -p latam-pii --example corpus`).

### Contributing

Each new country is a small, self-contained contribution: see [CONTRIBUTING.md](CONTRIBUTING.md). All numbers in examples and tests must be made up; never use real people's or companies' documents.

### License

[Apache-2.0](LICENSE).
