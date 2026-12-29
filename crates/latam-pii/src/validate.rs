//! Validar un número suelto, por ejemplo en un formulario.
//! Validate a single number, for example in a form.

use std::sync::OnceLock;

use crate::countries::{recognizers_for, Recognizer};
use crate::kind::{Country, IdKind};
use crate::text;

fn all_recognizers() -> &'static [Recognizer] {
    static ALL: OnceLock<Vec<Recognizer>> = OnceLock::new();
    ALL.get_or_init(|| {
        Country::ALL
            .iter()
            .flat_map(|c| recognizers_for(*c))
            .collect()
    })
}

impl IdKind {
    /// El documento tiene dígito verificador. El DNI de Perú lo tiene solo si
    /// se escribe con su carácter final (`12345678-1`).
    /// Whether the document carries a check digit.
    pub fn has_check_digit(self) -> bool {
        !matches!(
            self,
            IdKind::PeDni
                | IdKind::PeCe
                | IdKind::ArDni
                | IdKind::CoCc
                | IdKind::CoRadicado
                | IdKind::VeCi
        )
    }
}

/// Comprueba si `value` es un número válido del tipo indicado: el formato debe
/// coincidir por completo y, si el documento tiene dígito verificador, este debe
/// ser correcto. Acepta los separadores habituales (puntos, guiones, barras).
///
/// Checks whether `value` is a valid number of the given kind.
///
/// ```
/// use latam_pii::{is_valid, IdKind};
///
/// assert!(is_valid(IdKind::PeRuc, "20123456786"));
/// assert!(!is_valid(IdKind::PeRuc, "20123456787"));
/// assert!(is_valid(IdKind::BrCpf, "123.456.789-09"));
/// // Sin dígito verificador solo se revisa el formato.
/// assert!(is_valid(IdKind::PeDni, "12345678"));
/// assert!(is_valid(IdKind::PeDni, "12345678-1"));
/// assert!(!is_valid(IdKind::PeDni, "12345678-7"));
/// ```
pub fn is_valid(kind: IdKind, value: &str) -> bool {
    let value = value.trim();
    all_recognizers()
        .iter()
        .filter(|r| r.kind == kind)
        .any(|r| {
            let whole = r
                .pattern
                .find(value)
                .is_some_and(|m| m.start() == 0 && m.end() == value.len());
            if !whole {
                return false;
            }
            let normalized = text::compact(value);
            match (r.check)(value, &normalized) {
                None => false,
                Some(c) if c.checksum => true,
                Some(_) => {
                    // Sin verificador correcto: vale solo si el documento no lo
                    // exige y no se escribió uno (DNI de Perú con carácter final).
                    !kind.has_check_digit() && !(kind == IdKind::PeDni && normalized.len() == 9)
                }
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valida_cada_pais() {
        for (kind, ok, bad) in [
            (IdKind::PeRuc, "20123456786", "20123456787"),
            (IdKind::BrCnpj, "12.ABC.345/01DE-35", "12.ABC.345/01DE-36"),
            (IdKind::MxCurp, "PEGJ800101HDFRRN03", "PEGJ800101HDFRRN04"),
            (IdKind::MxRfc, "PEGJ800101AB6", "PEGJ800101AB7"),
            (IdKind::CoNit, "900.123.456-8", "900.123.456-7"),
            (
                IdKind::CoRadicado,
                "11001-31-03-001-2099-00123-00",
                "12001-31-03-001-2099-00123-00",
            ),
            (IdKind::ArCuit, "27-12345678-0", "27-12345678-1"),
            (IdKind::ClRut, "12.345.678-5", "12.345.678-6"),
            (IdKind::EcCi, "1712345675", "1712345676"),
            (IdKind::UyRut, "21-123456-001-9", "21-123456-001-8"),
            (IdKind::UyCi, "1.234.567-2", "1.234.567-3"),
            (IdKind::VeRif, "J-12345678-4", "J-12345678-5"),
        ] {
            assert!(is_valid(kind, ok), "{kind} {ok}");
            assert!(!is_valid(kind, bad), "{kind} {bad}");
        }
    }

    #[test]
    fn el_formato_debe_coincidir_entero() {
        assert!(!is_valid(IdKind::PeRuc, "RUC 20123456786"));
        assert!(!is_valid(IdKind::PeRuc, "201234567860"));
        assert!(is_valid(IdKind::PeRuc, "  20123456786 "));
        assert!(!is_valid(IdKind::PeDni, "1234567"));
    }

    #[test]
    fn no_confunde_tipos() {
        assert!(!is_valid(IdKind::PeRuc, "123.456.789-09"));
        assert!(!is_valid(IdKind::ClRut, "PEGJ800101HDFRRN03"));
    }
}
