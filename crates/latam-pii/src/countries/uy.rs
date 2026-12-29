//! Uruguay: RUT y cédula de identidad.

use super::{Check, Recognizer};
use crate::checksum;
use crate::kind::IdKind;

const RUT_CONTEXT: &[&str] = &["rut", "r.u.t", "registro unico tributario"];
const CI_CONTEXT: &[&str] = &["cedula", "cedula de identidad", "c.i", "CI"];

pub(super) fn recognizers() -> Vec<Recognizer> {
    vec![
        Recognizer::new(
            IdKind::UyRut,
            r"[0-9]{2}[- ][0-9]{6}[- ][0-9]{3}[- ][0-9]|[0-9]{11}-[0-9]|[0-9]{12}",
            RUT_CONTEXT,
            |raw, c| {
                if !checksum::uy_rut_shape(c) {
                    return None;
                }
                let formatted = raw.contains('-');
                Some(
                    Check {
                        checksum: true,
                        formatted,
                        needs_context: false,
                        own_context: false,
                    }
                    .or_typo(checksum::uy_rut(c)),
                )
            },
        ),
        Recognizer::new(
            IdKind::UyCi,
            r"[0-9][. ][0-9]{3}[. ][0-9]{3}\s?-\s?[0-9]|[0-9]{3}[. ][0-9]{3}\s?-\s?[0-9]|[0-9]{6,7}-[0-9]|[0-9]{7,8}",
            CI_CONTEXT,
            |raw, c| {
                // Una cédula uruguaya no empieza con cero (las de 6 dígitos se
                // escriben sin el cero inicial, p. ej. 987.654-9).
                if c.starts_with('0') {
                    return None;
                }
                let ok = checksum::uy_ci(c);
                // Sin guion, un número de 7 u 8 dígitos pasa la cuenta 1 de cada 10
                // veces por azar: en ese caso se pide contexto.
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
    ]
}
