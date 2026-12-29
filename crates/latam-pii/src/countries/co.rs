//! Colombia: NIT, cédula de ciudadanía y radicado de proceso judicial.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const NIT_CONTEXT: &[&str] = &["nit", "n.i.t", "numero de identificacion tributaria"];
const CC_CONTEXT: &[&str] = &["cedula", "cedula de ciudadania", "c.c", "CC"];
const RADICADO_CONTEXT: &[&str] = &["radicado", "radicacion", "rad", "proceso", "expediente"];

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
        // Radicado de un proceso judicial: 23 dígitos en grupos fijos (municipio,
        // corporación, especialidad, despacho, año, consecutivo y recursos). Se
        // escribe seguido (`11001310300120990012300`), con espacios
        // (`11 001 31 03 001 2099 00123 00`) o con guiones
        // (`11001-31-03-001-2099-00123-00`). No tiene dígito verificador: con
        // guiones la forma basta, porque nada más se escribe así; seguido o con
        // espacios exige contexto.
        Recognizer::new(
            IdKind::CoRadicado,
            r"[0-9]{23}|[0-9]{2}[- ]?[0-9]{3}[- ][0-9]{2}[- ][0-9]{2}[- ][0-9]{3}[- ][0-9]{4}[- ][0-9]{5}[- ][0-9]{2}|[0-9]{12}[- ][0-9]{4}[- ][0-9]{5}[- ][0-9]{2}",
            RADICADO_CONTEXT,
            |raw, c| {
                let formatted = raw.contains('-') && !raw.contains(' ');
                checksum::co_radicado_shape(c).then_some(Check {
                    checksum: false,
                    formatted,
                    needs_context: !formatted,
                    own_context: false,
                })
            },
        ),
    ]
}
