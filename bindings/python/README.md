# latam-pii para Python

Detecta y oculta documentos de identidad latinoamericanos (DNI, RUC, CPF, CNPJ, CURP, RFC, NIT, CUIT, RUT…) antes de enviar texto a un modelo de IA. El núcleo está escrito en Rust.

```bash
pip install latam-pii
```

```python
import latam_pii

r = latam_pii.Detector().redact("Cliente con DNI 12345678, RUC 20123456786.")
print(r.text)  # Cliente con DNI [PE_DNI_1], RUC [PE_RUC_1].

respuesta = "Registré el RUC [PE_RUC_1]."  # lo que devuelve el modelo
print(r.vault.restore(respuesta))  # Registré el RUC 20123456786.
```

Las posiciones de `Finding.start` y `Finding.end` están en caracteres, así que `texto[f.start:f.end]` devuelve el documento.

`Detector(countries=["PE"], kinds=["PE_RUC"], min_confidence=0.6)` limita la búsqueda; `redact(texto, style="label")` o `style="mask"` ocultan sin marcador reversible. `vault.to_json()` y `Vault.from_json()` guardan el vault: contiene datos personales.

## Con Microsoft Presidio

Si ya usas [Presidio](https://github.com/microsoft/presidio), suma los documentos latinoamericanos a tu analizador:

```python
from presidio_analyzer import AnalyzerEngine
from latam_pii.presidio import LatamPiiRecognizer

analyzer = AnalyzerEngine(supported_languages=["es"])  # con tu motor de NLP en español
analyzer.registry.add_recognizer(LatamPiiRecognizer(countries=["PE"]))
resultados = analyzer.analyze("Mi DNI es 12345678", language="es")
```

Las entidades se llaman `PE_DNI`, `BR_CPF`, `MX_CURP`, etc. Instálalo con el extra `presidio` (`pip install "latam-pii[presidio]"`).

## Compilar desde el código

```bash
pip install maturin
cd bindings/python
maturin develop
pytest
```

Más detalles en el [README principal](https://github.com/roimerbautista/latam-pii).
