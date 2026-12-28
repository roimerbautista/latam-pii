//! Enlace de latam-pii para JavaScript (WebAssembly). Las posiciones se entregan
//! en unidades UTF-16, como las usa JavaScript (`texto.slice(start, end)`).

use latam_pii as core;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

fn utf16_offsets(text: &str, byte_start: usize, byte_end: usize) -> (usize, usize) {
    let start = text[..byte_start].encode_utf16().count();
    let end = start + text[byte_start..byte_end].encode_utf16().count();
    (start, end)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct JsFinding {
    kind: &'static str,
    country: &'static str,
    start: usize,
    end: usize,
    text: String,
    normalized: String,
    confidence: f32,
    checksum_valid: bool,
    has_context: bool,
}

fn to_js_finding(text: &str, f: &core::Finding) -> JsFinding {
    let (start, end) = utf16_offsets(text, f.start, f.end);
    JsFinding {
        kind: f.kind.code(),
        country: f.kind.country().code(),
        start,
        end,
        text: f.text.clone(),
        normalized: f.normalized.clone(),
        confidence: f.confidence,
        checksum_valid: f.checksum_valid,
        has_context: f.has_context,
    }
}

fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsError> {
    value
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(|e| JsError::new(&e.to_string()))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Options {
    countries: Option<Vec<String>>,
    kinds: Option<Vec<String>>,
    min_confidence: Option<f32>,
}

/// Detector configurable. Créalo una vez y reutilízalo.
#[wasm_bindgen]
pub struct Detector {
    inner: core::Detector,
}

#[wasm_bindgen]
impl Detector {
    /// `new Detector({ countries: ["PE"], kinds: ["PE_RUC"], minConfidence: 0.5 })`;
    /// todas las opciones son opcionales.
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(
            unchecked_optional_param_type = "{ countries?: string[]; kinds?: string[]; minConfidence?: number }"
        )]
        options: JsValue,
    ) -> Result<Detector, JsError> {
        let opts: Options = if options.is_undefined() || options.is_null() {
            Options::default()
        } else {
            // Se pasa por serde_json para que una opción desconocida dé error.
            let raw: serde_json::Value = serde_wasm_bindgen::from_value(options)
                .map_err(|e| JsError::new(&format!("opciones inválidas: {e}")))?;
            serde_json::from_value(raw)
                .map_err(|e| JsError::new(&format!("opciones inválidas: {e}")))?
        };
        let mut b = core::Detector::builder();
        if let Some(m) = opts.min_confidence {
            b = b.min_confidence(m);
        }
        if let Some(list) = opts.countries {
            let mut out = Vec::new();
            for c in list {
                out.push(
                    core::Country::from_code(&c)
                        .ok_or_else(|| JsError::new(&format!("país no soportado: {c}")))?,
                );
            }
            b = b.countries(out);
        }
        if let Some(list) = opts.kinds {
            let mut out = Vec::new();
            for k in list {
                out.push(
                    core::IdKind::from_code(&k)
                        .ok_or_else(|| JsError::new(&format!("tipo no soportado: {k}")))?,
                );
            }
            b = b.kinds(out);
        }
        Ok(Detector { inner: b.build() })
    }

    /// Busca documentos y devuelve un arreglo de objetos.
    pub fn detect(&self, text: &str) -> Result<JsValue, JsError> {
        let found: Vec<JsFinding> = self
            .inner
            .detect(text)
            .iter()
            .map(|f| to_js_finding(text, f))
            .collect();
        to_js(&found)
    }

    /// Oculta los documentos. `style`: "placeholder" (por defecto, reversible), "label" o "mask".
    pub fn redact(&self, text: &str, style: Option<String>) -> Result<Redaction, JsError> {
        let style = match style.as_deref().unwrap_or("placeholder") {
            "placeholder" => core::Style::Placeholder,
            "label" => core::Style::Label,
            "mask" => core::Style::Mask,
            other => {
                return Err(JsError::new(&format!(
                    "estilo desconocido: {other} (usa placeholder, label o mask)"
                )))
            }
        };
        let r = self.inner.redact_with(text, style);
        let findings: Vec<JsFinding> = r.findings.iter().map(|f| to_js_finding(text, f)).collect();
        Ok(Redaction {
            text: r.text,
            findings: to_js(&findings)?,
            vault: r.vault,
        })
    }

    /// Códigos de los tipos de documento que busca.
    pub fn kinds(&self) -> Vec<String> {
        self.inner
            .kinds()
            .iter()
            .map(|k| k.code().to_string())
            .collect()
    }
}

/// Resultado de ocultar un texto.
#[wasm_bindgen]
pub struct Redaction {
    text: String,
    findings: JsValue,
    vault: core::Vault,
}

#[wasm_bindgen]
impl Redaction {
    /// Texto con los documentos ocultos.
    #[wasm_bindgen(getter)]
    pub fn text(&self) -> String {
        self.text.clone()
    }

    /// Hallazgos, con posiciones del texto original.
    #[wasm_bindgen(getter)]
    pub fn findings(&self) -> JsValue {
        self.findings.clone()
    }

    /// Valores originales para restaurar. Contiene datos personales.
    #[wasm_bindgen(getter)]
    pub fn vault(&self) -> Vault {
        Vault {
            inner: self.vault.clone(),
        }
    }
}

/// Guarda los valores originales para restaurarlos. Contiene datos personales.
#[wasm_bindgen]
pub struct Vault {
    inner: core::Vault,
}

#[wasm_bindgen]
impl Vault {
    /// Pone los valores originales donde aparezcan sus marcadores.
    pub fn restore(&self, text: &str) -> String {
        self.inner.restore(text)
    }

    /// Marcadores del texto que este vault no conoce (por ejemplo, inventados por el modelo).
    #[wasm_bindgen(js_name = unknownPlaceholders)]
    pub fn unknown_placeholders(&self, text: &str) -> Vec<String> {
        self.inner.unknown_placeholders(text)
    }

    /// Serializa a una cadena JSON para guardarlo.
    #[wasm_bindgen(js_name = toJSONString)]
    pub fn to_json_string(&self) -> Result<String, JsError> {
        serde_json::to_string(&self.inner).map_err(|e| JsError::new(&e.to_string()))
    }

    /// Crea un vault desde la cadena de `toJSONString`.
    #[wasm_bindgen(js_name = fromJSONString)]
    pub fn from_json_string(data: &str) -> Result<Vault, JsError> {
        let inner = serde_json::from_str(data)
            .map_err(|e| JsError::new(&format!("vault inválido: {e}")))?;
        Ok(Vault { inner })
    }

    /// Cantidad de valores guardados.
    #[wasm_bindgen(getter)]
    pub fn size(&self) -> usize {
        self.inner.len()
    }
}

/// Comprueba si `value` es un número válido del tipo `kind` (por ejemplo "PE_RUC").
#[wasm_bindgen(js_name = isValid)]
pub fn is_valid(kind: &str, value: &str) -> Result<bool, JsError> {
    let kind = core::IdKind::from_code(kind)
        .ok_or_else(|| JsError::new(&format!("tipo no soportado: {kind}")))?;
    Ok(core::is_valid(kind, value))
}

/// Códigos de todos los países soportados.
#[wasm_bindgen]
pub fn countries() -> Vec<String> {
    core::Country::ALL
        .iter()
        .map(|c| c.code().to_string())
        .collect()
}
