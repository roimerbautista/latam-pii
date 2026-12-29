//! Colombia: NIT, cédula de ciudadanía y radicado de proceso judicial.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const NIT_CONTEXT: &[&str] = &["nit", "n.i.t", "numero de identificacion tributaria"];
const CC_CONTEXT: &[&str] = &["cedula", "cedula de ciudadania", "c.c", "CC"];
const RADICADO_CONTEXT: &[&str] = &[
    "radicado",
    "radicada",
    "radicados",
    "radicacion",
    "radicaciones",
    "rad",
    "proceso",
    "procesos",
    "expediente",
    "expedientes",
    "exp",
    "tutela",
    "tutelas",
    "demanda",
    "juzgado",
    "cui",
    "noticia criminal",
];
/// Guiones que separan los campos del radicado: el normal, los que ponen Word y
/// los PDF (U+2010, U+2011, U+2212) y los largos.
const RADICADO_DASHES: &[char] = &['-', '\u{2010}', '\u{2011}', '–', '—', '\u{2212}'];

/// Los campos del radicado y cuántos dígitos tiene cada uno: departamento, resto
/// del municipio, corporación, especialidad, despacho, año y consecutivo. Entre
/// ellos puede haber un espacio o un guion. Los dos dígitos de recursos son opcionales.
fn radicado_pattern() -> String {
    let dashes: String = RADICADO_DASHES.iter().collect();
    let sep = format!(r"(?:[ \u{{A0}}]?[{dashes}][ \u{{A0}}]?|[ \u{{A0}}])?");
    let fields = [2, 3, 2, 2, 3, 4, 5].map(|n| format!("[0-9]{{{n}}}"));
    format!("{}(?:{sep}[0-9]{{2}})?", fields.join(&sep))
}

/// Los dos últimos dígitos vienen después de un espacio, pero el resto del radicado
/// no lleva espacios: en «…-2099-00123 12 de mayo», el 12 es el día.
fn radicado_tail_is_apart(raw: &str) -> bool {
    let head = raw[..raw.len() - 2].trim_end_matches(|c| !char::is_ascii_digit(&c));
    let gap = &raw[head.len()..];
    gap.contains(char::is_whitespace) && !head.contains(char::is_whitespace)
}

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![
        Recognizer::new(
            IdKind::CoNit,
            r"(?:[0-9]{1,3}[. ]?)?[0-9]{3}[. ]?[0-9]{3}\s?-\s?[0-9]|[0-9]{8,10}",
            NIT_CONTEXT,
            |raw, c| {
                let ok = checksum::co_nit(c);
                let formatted = raw.contains('-') && !raw.contains(' ');
                Some(
                    Check {
                        checksum: true,
                        formatted,
                        needs_context: !formatted,
                        own_context: false,
                    }
                    .or_typo(ok),
                )
            },
        ),
        // La cédula no tiene dígito verificador: exige contexto.
        Recognizer::new(
            IdKind::CoCc,
            r"[0-9]{1,3}(?:[. ][0-9]{3}){1,3}|[0-9]{6,10}",
            CC_CONTEXT,
            |raw, _| {
                Some(Check {
                    checksum: false,
                    formatted: raw.contains('.'),
                    needs_context: true,
                    own_context: false,
                })
            },
        ),
        // Radicado de un proceso judicial: 23 dígitos (municipio, corporación,
        // especialidad, despacho, año, consecutivo y recursos). Cada juzgado agrupa
        // los campos a su manera (`11001-31-03-001-2099-00123-00`,
        // `11001-3103-001-2099-00123-00`, `11001 3103 001 2099 00123 00`), así que el
        // separador entre campos es opcional. A veces se omiten los dos últimos
        // dígitos, los de recursos.
        //
        // No tiene dígito verificador: completo y con dos guiones o más la forma
        // basta, porque nada más se escribe así; de otra manera exige contexto.
        Recognizer::new(
            IdKind::CoRadicado,
            &radicado_pattern(),
            RADICADO_CONTEXT,
            |raw, c| {
                let complete = checksum::co_radicado_shape(c);
                if complete && radicado_tail_is_apart(raw) {
                    return None;
                }
                if !complete && !(c.len() == 21 && checksum::co_radicado_shape(&format!("{c}00"))) {
                    return None;
                }
                let dashes = raw.matches(RADICADO_DASHES).count();
                let formatted = complete && dashes >= 2 && !raw.contains(char::is_whitespace);
                Some(Check {
                    checksum: false,
                    formatted,
                    needs_context: !formatted,
                    own_context: false,
                })
            },
        ),
    ]
}
