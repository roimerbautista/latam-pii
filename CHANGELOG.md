# Cambios / Changelog

## [Sin publicar]

## [0.2.0] - 2026-12-29

### Agregado
- Colombia: radicado de un proceso judicial (`CO_RADICADO`), el código único de 23 dígitos del Acuerdo 201 de 1997. No tiene dígito verificador: se revisan el departamento, el año y el consecutivo. Completo, con dos guiones o más y sin espacios se detecta sin contexto; de otra forma, o sin los dos últimos dígitos, necesita una palabra como «radicado», «proceso», «expediente», «tutela» o «CUI» cerca.
- Uruguay: RUT (`UY_RUT`) y cédula de identidad (`UY_CI`). Gracias a [@MalcolmChen97](https://github.com/MalcolmChen97).

### Corregido
- Dos documentos separados por una coma sin espacio, como en un CSV (`20123456786,20512345671`), o por una barra quedaban visibles, en todos los países. Las cantidades con coma decimal o de miles siguen sin ocultarse.
- En un enlace, un documento seguido de `&` (`?dni=12345678&x=1`) quedaba visible.

### Cambiado
- La guía para contribuir está corregida, hay un código de conducta y la CI comprueba que el proyecto compile con Rust 1.74.

## [0.1.1] - 2026-12-28

### Corregido
- El paquete de npm fallaba en Node 20 y en versiones de Node 22, y `require()` no funcionaba. Ahora funciona con `import` y `require()` en Node 20 o superior, y en bundlers sin configuración, con el WebAssembly incluido.
- Tipos de TypeScript: las opciones de `new Detector()` son opcionales y tienen tipo.
- Los README de crates.io y PyPI explican la instalación con `pip install latam-pii` y `npm install latam-pii`, y la consola ya tiene su README en crates.io.

## [0.1.0] - 2026-12-28

### Agregado
- Núcleo de detección con validación de dígito verificador, palabras de contexto y confianza.
- Ocultar con marcadores reversibles (`[PE_DNI_1]`), etiqueta o máscara, y restaurar la respuesta del modelo.
- Documentos: Perú (RUC, DNI, carné de extranjería), Brasil (CPF, CNPJ también alfanumérico), México (CURP, RFC), Colombia (NIT, cédula), Argentina (CUIT/CUIL, DNI), Chile (RUT/RUN), Ecuador (cédula, RUC) y Venezuela (RIF, cédula).
- `is_valid(tipo, valor)` para validar un número suelto (también en Python y JavaScript).
- Comando de consola `latam-pii` (detect, redact, restore, kinds).
- Paquete de Python (PyO3) y de JavaScript (WebAssembly).
- Reconocedor para Microsoft Presidio (`latam_pii.presidio.LatamPiiRecognizer`).
- `restore` acepta marcadores en minúsculas o con espacios (`[ pe_dni_1 ]`), y `unknown_placeholders` lista los que no tienen valor; la consola avisa de ellos.
- Corpus de prueba realista y ficticio que mide fugas y falsos positivos por tipo de texto (`cargo run -p latam-pii --example corpus`).

### Corregido (revisión de diciembre de 2026)
- Un número que fallaba la validación ya no tapaba a uno válido que empezaba en la misma posición.
- Números con espacios y palabra clave pegada al número (`DNI:12345678`). Un número con espacios no se toma de dentro de un teléfono o una tarjeta.
- Un documento con espacios se oculta aunque lo siga otro número, si su palabra clave está justo antes (`DNI 45 678 912 987 654 321`).
- «Documento de identidad» y «nro. de documento» justo antes del número sirven de contexto para la cédula colombiana y el DNI argentino.
- `Nº` con el ordinal «º» ya no impide detectar el número (`DNI Nº12345678`, `Documento Nº 12345678`).
- Palabras genéricas («documento», «identificación») sirven de contexto, solo justo antes del número y no para el carné de extranjería, la cédula colombiana ni el DNI argentino.
- Una palabra clave ya no alcanza a otro número que está más lejos, y las siglas ambiguas solo cuentan en mayúsculas.
- RUC peruano con guiones (`20-12345678-6`).
- Un RUT chileno no puede empezar con cero.
- Un documento con el dígito verificador mal escrito (RUC, CPF, CNPJ, CUIT, RUT, NIT, cédula y RUC de Ecuador, RIF, CURP y RFC) se oculta si su propia palabra clave va antes del número; sin ella se descarta, como antes.
