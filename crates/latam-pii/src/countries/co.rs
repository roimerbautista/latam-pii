//! Colombia: NIT, cédula de ciudadanía y radicado de proceso judicial.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const NIT_CONTEXT: &[&str] = &["nit", "n.i.t", "numero de identificacion tributaria"];
const CC_CONTEXT: &[&str] = &["cedula", "cedula de ciudadania", "c.c", "CC"];
const RADICADO_CONTEXT: &[&str] = &[
    "radicado",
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
];
/// Los campos del radicado, con un espacio o un guion (corto o largo) opcional entre ellos.
const RADICADO_PATTERN: &str = concat!(
    r"[0-9]{2}(?: ?[-–—] ?| )?[0-9]{3}", // municipio: departamento y resto
    r"(?: ?[-–—] ?| )?[0-9]{2}",         // corporación
    r"(?: ?[-–—] ?| )?[0-9]{2}",         // especialidad
    r"(?: ?[-–—] ?| )?[0-9]{3}",         // despacho
    r"(?: ?[-–—] ?| )?[0-9]{4}",         // año
    r"(?: ?[-–—] ?| )?[0-9]{5}",         // consecutivo
    r"(?:(?: ?[-–—] ?| )?[0-9]{2})?",    // recursos
);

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
            RADICADO_PATTERN,
            RADICADO_CONTEXT,
            |raw, c| {
                let complete = checksum::co_radicado_shape(c);
                if !complete && !(c.len() == 21 && checksum::co_radicado_shape(&format!("{c}00"))) {
                    return None;
                }
                let dashes = raw.chars().filter(|c| matches!(c, '-' | '–' | '—')).count();
                let formatted = complete && dashes >= 2 && !raw.contains(' ');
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
