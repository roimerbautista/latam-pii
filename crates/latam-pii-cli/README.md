# latam-pii-cli

Comando de consola de [latam-pii](https://crates.io/crates/latam-pii): detecta y oculta documentos de identidad latinoamericanos (DNI, RUC, CUIT, RUT, CPF, CNPJ, CURP, RFC, NIT…) en archivos de texto antes de enviarlos a un modelo de IA, y restaura los valores en la respuesta.

```bash
cargo install latam-pii-cli

latam-pii detect archivo.txt
latam-pii redact archivo.txt --vault-out vault.json > oculto.txt
latam-pii restore respuesta.txt --vault vault.json
latam-pii kinds
latam-pii --help
```

También lee de la entrada estándar: `echo "DNI 12345678" | latam-pii redact` escribe `DNI [PE_DNI_1]`.

`vault.json` guarda los valores originales: contiene datos personales, así que trátalo como el texto original y no lo envíes al modelo.

Más detalles en el [README principal](https://github.com/roimerbautista/latam-pii).

**English:** command line tool for [latam-pii](https://crates.io/crates/latam-pii). It detects and redacts Latin American ID numbers in text files before they are sent to an AI model, and restores the original values in the answer. Keep `vault.json` private: it holds the original values.
