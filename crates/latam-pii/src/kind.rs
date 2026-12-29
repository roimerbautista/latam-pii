//! Países y tipos de documento soportados.
//! Supported countries and document kinds.

use std::fmt;

/// País de origen de un documento. / Country that issues a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Country {
    /// Argentina
    AR,
    /// Brasil / Brazil
    BR,
    /// Chile
    CL,
    /// Colombia
    CO,
    /// Ecuador
    EC,
    /// México / Mexico
    MX,
    /// Perú / Peru
    PE,
    /// Uruguay
    UY,
    /// Venezuela
    VE,
}

impl Country {
    /// Todos los países soportados, en orden de prioridad por defecto.
    /// All supported countries, in default priority order.
    pub const ALL: &'static [Country] = &[
        Country::PE,
        Country::MX,
        Country::CO,
        Country::AR,
        Country::CL,
        Country::EC,
        Country::VE,
        Country::BR,
        Country::UY,
    ];

    /// Código ISO 3166-1 alfa-2. / ISO 3166-1 alpha-2 code.
    pub fn code(self) -> &'static str {
        match self {
            Country::AR => "AR",
            Country::BR => "BR",
            Country::CL => "CL",
            Country::CO => "CO",
            Country::EC => "EC",
            Country::MX => "MX",
            Country::PE => "PE",
            Country::UY => "UY",
            Country::VE => "VE",
        }
    }

    /// Lee un código de país sin distinguir mayúsculas. / Parses a country code, case-insensitive.
    pub fn from_code(code: &str) -> Option<Country> {
        Country::ALL
            .iter()
            .copied()
            .find(|c| c.code().eq_ignore_ascii_case(code.trim()))
    }

    /// Tipos de documento de este país. / Document kinds of this country.
    pub fn kinds(self) -> &'static [IdKind] {
        match self {
            Country::AR => &[IdKind::ArCuit, IdKind::ArDni],
            Country::BR => &[IdKind::BrCnpj, IdKind::BrCpf],
            Country::CL => &[IdKind::ClRut],
            Country::CO => &[IdKind::CoNit, IdKind::CoCc, IdKind::CoRadicado],
            Country::EC => &[IdKind::EcRuc, IdKind::EcCi],
            Country::MX => &[IdKind::MxCurp, IdKind::MxRfc],
            Country::PE => &[IdKind::PeRuc, IdKind::PeDni, IdKind::PeCe],
            Country::UY => &[IdKind::UyRut, IdKind::UyCi],
            Country::VE => &[IdKind::VeRif, IdKind::VeCi],
        }
    }
}

impl fmt::Display for Country {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// Tipo de documento detectado. / Detected document kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum IdKind {
    /// Argentina: CUIT / CUIL (11 dígitos con dígito verificador).
    #[cfg_attr(feature = "serde", serde(rename = "AR_CUIT"))]
    ArCuit,
    /// Argentina: DNI (sin dígito verificador). Requiere contexto.
    #[cfg_attr(feature = "serde", serde(rename = "AR_DNI"))]
    ArDni,
    /// Brasil: CPF (11 dígitos con dos dígitos verificadores).
    #[cfg_attr(feature = "serde", serde(rename = "BR_CPF"))]
    BrCpf,
    /// Brasil: CNPJ (14 caracteres, numérico o alfanumérico).
    #[cfg_attr(feature = "serde", serde(rename = "BR_CNPJ"))]
    BrCnpj,
    /// Chile: RUT / RUN con dígito verificador (0-9 o K).
    #[cfg_attr(feature = "serde", serde(rename = "CL_RUT"))]
    ClRut,
    /// Colombia: NIT con dígito de verificación de la DIAN.
    #[cfg_attr(feature = "serde", serde(rename = "CO_NIT"))]
    CoNit,
    /// Colombia: cédula de ciudadanía (sin dígito verificador). Requiere contexto.
    #[cfg_attr(feature = "serde", serde(rename = "CO_CC"))]
    CoCc,
    /// Colombia: número de radicación de un proceso judicial (código único del
    /// proceso, 23 dígitos, sin dígito verificador). No es un documento de
    /// identidad, pero con él se consultan las partes del proceso.
    #[cfg_attr(feature = "serde", serde(rename = "CO_RADICADO"))]
    CoRadicado,
    /// Ecuador: cédula de identidad (10 dígitos con dígito verificador).
    #[cfg_attr(feature = "serde", serde(rename = "EC_CI"))]
    EcCi,
    /// Ecuador: RUC (13 dígitos).
    #[cfg_attr(feature = "serde", serde(rename = "EC_RUC"))]
    EcRuc,
    /// México: CURP (18 caracteres con dígito verificador).
    #[cfg_attr(feature = "serde", serde(rename = "MX_CURP"))]
    MxCurp,
    /// México: RFC con homoclave (12 caracteres para empresas, 13 para personas).
    #[cfg_attr(feature = "serde", serde(rename = "MX_RFC"))]
    MxRfc,
    /// Perú: DNI (8 dígitos, con o sin carácter verificador). Requiere contexto.
    #[cfg_attr(feature = "serde", serde(rename = "PE_DNI"))]
    PeDni,
    /// Perú: RUC (11 dígitos con dígito verificador).
    #[cfg_attr(feature = "serde", serde(rename = "PE_RUC"))]
    PeRuc,
    /// Perú: carné de extranjería. Requiere contexto.
    #[cfg_attr(feature = "serde", serde(rename = "PE_CE"))]
    PeCe,
    /// Uruguay: RUT (12 dígitos con dígito verificador).
    #[cfg_attr(feature = "serde", serde(rename = "UY_RUT"))]
    UyRut,
    /// Uruguay: cédula de identidad (7 u 8 dígitos con dígito verificador).
    #[cfg_attr(feature = "serde", serde(rename = "UY_CI"))]
    UyCi,
    /// Venezuela: RIF (letra V, E, J, P o G, 8 dígitos y dígito verificador).
    #[cfg_attr(feature = "serde", serde(rename = "VE_RIF"))]
    VeRif,
    /// Venezuela: cédula de identidad (V o E y hasta 8 dígitos, sin verificador).
    #[cfg_attr(feature = "serde", serde(rename = "VE_CI"))]
    VeCi,
}

impl IdKind {
    /// Código estable, por ejemplo `PE_RUC`. / Stable code, e.g. `PE_RUC`.
    pub fn code(self) -> &'static str {
        match self {
            IdKind::ArCuit => "AR_CUIT",
            IdKind::ArDni => "AR_DNI",
            IdKind::BrCpf => "BR_CPF",
            IdKind::BrCnpj => "BR_CNPJ",
            IdKind::ClRut => "CL_RUT",
            IdKind::CoNit => "CO_NIT",
            IdKind::CoCc => "CO_CC",
            IdKind::CoRadicado => "CO_RADICADO",
            IdKind::EcCi => "EC_CI",
            IdKind::EcRuc => "EC_RUC",
            IdKind::MxCurp => "MX_CURP",
            IdKind::MxRfc => "MX_RFC",
            IdKind::PeDni => "PE_DNI",
            IdKind::PeRuc => "PE_RUC",
            IdKind::PeCe => "PE_CE",
            IdKind::UyRut => "UY_RUT",
            IdKind::UyCi => "UY_CI",
            IdKind::VeRif => "VE_RIF",
            IdKind::VeCi => "VE_CI",
        }
    }

    /// Lee un código como `PE_RUC`, sin distinguir mayúsculas.
    /// Parses a code such as `PE_RUC`, case-insensitive.
    pub fn from_code(code: &str) -> Option<IdKind> {
        Country::ALL
            .iter()
            .flat_map(|c| c.kinds())
            .copied()
            .find(|k| k.code().eq_ignore_ascii_case(code.trim()))
    }

    /// País del documento. / Country of the document.
    pub fn country(self) -> Country {
        match self {
            IdKind::ArCuit | IdKind::ArDni => Country::AR,
            IdKind::BrCpf | IdKind::BrCnpj => Country::BR,
            IdKind::ClRut => Country::CL,
            IdKind::CoNit | IdKind::CoCc | IdKind::CoRadicado => Country::CO,
            IdKind::EcCi | IdKind::EcRuc => Country::EC,
            IdKind::MxCurp | IdKind::MxRfc => Country::MX,
            IdKind::PeDni | IdKind::PeRuc | IdKind::PeCe => Country::PE,
            IdKind::UyRut | IdKind::UyCi => Country::UY,
            IdKind::VeRif | IdKind::VeCi => Country::VE,
        }
    }

    /// Nombre legible en español. / Human readable name in Spanish.
    pub fn name_es(self) -> &'static str {
        match self {
            IdKind::ArCuit => "CUIT/CUIL (Argentina)",
            IdKind::ArDni => "DNI (Argentina)",
            IdKind::BrCpf => "CPF (Brasil)",
            IdKind::BrCnpj => "CNPJ (Brasil)",
            IdKind::ClRut => "RUT/RUN (Chile)",
            IdKind::CoNit => "NIT (Colombia)",
            IdKind::CoCc => "Cédula de ciudadanía (Colombia)",
            IdKind::CoRadicado => "Radicado de proceso judicial (Colombia)",
            IdKind::EcCi => "Cédula de identidad (Ecuador)",
            IdKind::EcRuc => "RUC (Ecuador)",
            IdKind::MxCurp => "CURP (México)",
            IdKind::MxRfc => "RFC (México)",
            IdKind::PeDni => "DNI (Perú)",
            IdKind::PeRuc => "RUC (Perú)",
            IdKind::PeCe => "Carné de extranjería (Perú)",
            IdKind::UyRut => "RUT (Uruguay)",
            IdKind::UyCi => "Cédula de identidad (Uruguay)",
            IdKind::VeRif => "RIF (Venezuela)",
            IdKind::VeCi => "Cédula de identidad (Venezuela)",
        }
    }
}

impl fmt::Display for IdKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_incluye_cada_pais_y_sus_tipos() {
        // Si agregas un país, súmalo aquí y en `Country::ALL`.
        for code in ["AR", "BR", "CL", "CO", "EC", "MX", "PE", "UY", "VE"] {
            let c =
                Country::from_code(code).unwrap_or_else(|| panic!("{code} falta en Country::ALL"));
            assert_eq!(c.code(), code);
            for k in c.kinds() {
                assert_eq!(k.country(), c, "{k}");
                assert!(k.code().starts_with(code), "{k}");
            }
        }
        assert_eq!(Country::ALL.len(), 9);
        assert_eq!(IdKind::from_code("pe_ruc"), Some(IdKind::PeRuc));
        assert_eq!(IdKind::from_code("XX_YY"), None);
    }
}
