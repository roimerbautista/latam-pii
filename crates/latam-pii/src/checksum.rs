//! Algoritmos de dígito verificador de cada documento.
//!
//! Cada función recibe el número ya compactado (sin puntos, guiones ni espacios,
//! en mayúsculas). Los algoritmos se contrastaron con `python-stdnum` 2.2.

fn digits(s: &str) -> Option<Vec<u32>> {
    s.chars().map(|c| c.to_digit(10)).collect()
}

fn all_same(s: &str) -> bool {
    let mut it = s.chars();
    match it.next() {
        Some(first) => it.all(|c| c == first),
        None => true,
    }
}

fn weighted(values: &[u32], weights: &[u32]) -> u32 {
    values.iter().zip(weights).map(|(v, w)| v * w).sum()
}

/// RUC de Perú (11 dígitos, prefijo 10, 15, 17 o 20).
pub fn pe_ruc(n: &str) -> bool {
    if n.len() != 11 || !matches!(&n[..2], "10" | "15" | "17" | "20") {
        return false;
    }
    let Some(d) = digits(n) else { return false };
    let s = weighted(&d[..10], &[5, 4, 3, 2, 7, 6, 5, 4, 3, 2]);
    (11 - s % 11) % 10 == d[10]
}

/// Dígitos verificadores posibles del DNI peruano (CUI): uno numérico y una letra.
pub fn pe_dni_check_chars(body: &str) -> Option<(char, char)> {
    if body.len() != 8 {
        return None;
    }
    let d = digits(body)?;
    let c = (weighted(&d, &[3, 2, 7, 6, 5, 4, 3, 2]) % 11) as usize;
    let num = b"65432110987"[c] as char;
    let letter = b"KJIHGFEDCBA"[c] as char;
    Some((num, letter))
}

/// CPF de Brasil (11 dígitos).
pub fn br_cpf(n: &str) -> bool {
    if n.len() != 11 || all_same(n) {
        return false;
    }
    let Some(d) = digits(n) else { return false };
    let d1 = (11 - weighted(&d[..9], &[10, 9, 8, 7, 6, 5, 4, 3, 2]) % 11) % 11 % 10;
    let d2 = (11 - (weighted(&d[..9], &[11, 10, 9, 8, 7, 6, 5, 4, 3]) + 2 * d1) % 11) % 11 % 10;
    d[9] == d1 && d[10] == d2
}

/// CNPJ de Brasil (14 caracteres). Acepta el formato alfanumérico, donde cada
/// carácter vale su código ASCII menos 48; los dos últimos siguen siendo dígitos.
pub fn br_cnpj(n: &str) -> bool {
    if n.len() != 14 || all_same(n) {
        return false;
    }
    let bytes = n.as_bytes();
    if !bytes[..12]
        .iter()
        .all(|b| b.is_ascii_digit() || b.is_ascii_uppercase())
        || !bytes[12..].iter().all(u8::is_ascii_digit)
    {
        return false;
    }
    let mut values: Vec<u32> = bytes[..12].iter().map(|b| u32::from(*b) - 48).collect();
    let w1 = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let d1 = (11 - weighted(&values, &w1) % 11) % 11 % 10;
    values.push(d1);
    let w2 = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let d2 = (11 - weighted(&values, &w2) % 11) % 11 % 10;
    u32::from(bytes[12] - b'0') == d1 && u32::from(bytes[13] - b'0') == d2
}

const CURP_ALPHABET: &str = "0123456789ABCDEFGHIJKLMN&OPQRSTUVWXYZ";
const RFC_ALPHABET: &str = "0123456789ABCDEFGHIJKLMN&OPQRSTUVWXYZ Ñ";

fn index_in(alphabet: &str, c: char) -> Option<u32> {
    alphabet.chars().position(|a| a == c).map(|p| p as u32)
}

/// Dígito verificador (posición 18) de la CURP de México.
pub fn mx_curp_check(n: &str) -> bool {
    let chars: Vec<char> = n.chars().collect();
    if chars.len() != 18 {
        return false;
    }
    let mut sum = 0;
    for (i, c) in chars[..17].iter().enumerate() {
        let Some(v) = index_in(CURP_ALPHABET, *c) else {
            return false;
        };
        sum += v * (18 - i as u32);
    }
    let expected = (10 - sum % 10) % 10;
    chars[17].to_digit(10) == Some(expected)
}

/// Homoclave y dígito verificador (últimos 3 caracteres) del RFC de México.
pub fn mx_rfc_check(n: &str) -> bool {
    let chars: Vec<char> = n.chars().collect();
    if chars.len() != 12 && chars.len() != 13 {
        return false;
    }
    // Homoclave: [1-9A-V][1-9A-Z], y el verificador es un dígito o una A.
    let h = &chars[chars.len() - 3..];
    let first_ok = matches!(h[0], '1'..='9' | 'A'..='V');
    let second_ok = matches!(h[1], '1'..='9' | 'A'..='Z');
    let last_ok = h[2].is_ascii_digit() || h[2] == 'A';
    if !(first_ok && second_ok && last_ok) {
        return false;
    }
    let body = &chars[..chars.len() - 1];
    // Se rellena a 12 caracteres con espacios a la izquierda (personas morales).
    let padded: Vec<char> = std::iter::repeat(' ')
        .take(12 - body.len())
        .chain(body.iter().copied())
        .collect();
    let mut sum = 0;
    for (i, c) in padded.iter().enumerate() {
        let Some(v) = index_in(RFC_ALPHABET, *c) else {
            return false;
        };
        sum += v * (13 - i as u32);
    }
    let idx = ((11 - sum % 11) % 11) as usize;
    RFC_ALPHABET.chars().nth(idx) == chars.last().copied()
}

/// Fecha AAMMDD válida (con el siglo indicado).
pub fn valid_yymmdd(s: &str, century: u32) -> bool {
    let Some(d) = digits(s) else { return false };
    if d.len() != 6 {
        return false;
    }
    let year = century + d[0] * 10 + d[1];
    let month = d[2] * 10 + d[3];
    let day = d[4] * 10 + d[5];
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let max = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=max).contains(&day)
}

/// NIT de Colombia: cuerpo más dígito de verificación de la DIAN.
pub fn co_nit(n: &str) -> bool {
    if n.len() < 2 || n.len() > 16 {
        return false;
    }
    let (body, dv) = n.split_at(n.len() - 1);
    let Some(d) = digits(body) else { return false };
    let weights = [3, 7, 13, 17, 19, 23, 29, 37, 41, 43, 47, 53, 59, 67, 71];
    let s: u32 = d
        .iter()
        .rev()
        .zip(weights.iter())
        .map(|(v, w)| v * w)
        .sum::<u32>()
        % 11;
    let expected = if s > 1 { 11 - s } else { s };
    dv.chars().next().and_then(|c| c.to_digit(10)) == Some(expected)
}

/// Códigos DANE (DIVIPOLA) de los 32 departamentos de Colombia y de Bogotá D. C.
const CO_DEPARTAMENTOS: [u32; 33] = [
    5, 8, 11, 13, 15, 17, 18, 19, 20, 23, 25, 27, 41, 44, 47, 50, 52, 54, 63, 66, 68, 70, 73, 76,
    81, 85, 86, 88, 91, 94, 95, 97, 99,
];

/// Número de radicación de un proceso judicial de Colombia (código único del
/// proceso, 23 dígitos). No tiene dígito verificador: solo se revisa la forma.
///
/// Estructura según el Acuerdo 201 de 1997 del Consejo Superior de la
/// Judicatura (artículos 1 y 4), con el consecutivo de radicación ampliado a
/// 5 dígitos en 2002: municipio (5, código DANE), corporación (2), sala o
/// especialidad (2), despacho (3), año (4), consecutivo de radicación (5) y
/// consecutivo de recursos (2). Se comprueba que el municipio empiece con el
/// código de un departamento, que el año esté entre 1900 y 2099 y que el
/// consecutivo de radicación no sea cero (empieza en 1 cada año).
///
/// Fuente: Circular PCSJC19-7 de 2019 del Consejo Superior de la Judicatura,
/// sobre el cumplimiento del código único de radicación:
/// <https://portalhistorico.ramajudicial.gov.co/documents/2210871/0/Circular-PCSJC19-7-Cumplimiento-del-C%C3%B3digo-%C3%9Anico-de-Radicaci%C3%B3n.pdf/36ff0668-5465-4660-a6fb-41500bc2784c>
pub fn co_radicado_shape(n: &str) -> bool {
    let Some(d) = digits(n) else { return false };
    if d.len() != 23 {
        return false;
    }
    let departamento = d[0] * 10 + d[1];
    let year = d[12..16].iter().fold(0, |acc, v| acc * 10 + v);
    CO_DEPARTAMENTOS.contains(&departamento)
        && (1900..=2099).contains(&year)
        && d[16..21].iter().any(|v| *v != 0)
}

/// CUIT/CUIL de Argentina (11 dígitos).
pub fn ar_cuit(n: &str) -> bool {
    if n.len() != 11
        || !matches!(
            &n[..2],
            "20" | "23" | "24" | "27" | "30" | "33" | "34" | "50" | "51" | "55"
        )
    {
        return false;
    }
    let Some(d) = digits(n) else { return false };
    let s = weighted(&d[..10], &[5, 4, 3, 2, 7, 6, 5, 4, 3, 2]) % 11;
    // 11 - s: 11 -> 0, 10 -> 9 (criterio de python-stdnum).
    let expected = match 11 - s {
        11 => 0,
        10 => 9,
        x => x,
    };
    expected == d[10]
}

/// RUT/RUN de Chile: cuerpo numérico más dígito verificador (0-9 o K).
pub fn cl_rut(n: &str) -> bool {
    if n.len() < 2 || n.len() > 9 {
        return false;
    }
    let (body, dv) = n.split_at(n.len() - 1);
    let Some(d) = digits(body) else { return false };
    let s: u32 = d
        .iter()
        .rev()
        .enumerate()
        .map(|(i, v)| v * (2 + (i as u32 % 6)))
        .sum();
    let expected = match 11 - s % 11 {
        11 => '0',
        10 => 'K',
        x => char::from_digit(x, 10).unwrap_or('?'),
    };
    dv.starts_with(expected)
}

fn ec_province_ok(d: &[u32]) -> bool {
    let p = d[0] * 10 + d[1];
    (1..=24).contains(&p) || p == 30 || p == 50
}

/// Cédula de Ecuador con provincia y tercer dígito posibles, sin mirar el
/// verificador. Sirve para aceptar un verificador mal escrito sin aceptar un
/// celular (09 seguido de 7, 8 o 9).
pub fn ec_ci_shape(n: &str) -> bool {
    n.len() == 10 && digits(n).is_some_and(|d| ec_province_ok(&d) && d[2] <= 6)
}

/// RUC de Ecuador con provincia y tipo posibles, sin mirar el verificador.
pub fn ec_ruc_shape(n: &str) -> bool {
    n.len() == 13 && digits(n).is_some_and(|d| ec_province_ok(&d) && (d[2] <= 6 || d[2] == 9))
}

/// Cédula de identidad de Ecuador (10 dígitos): provincia, tercer dígito y
/// verificador módulo 10.
pub fn ec_ci(n: &str) -> bool {
    if n.len() != 10 {
        return false;
    }
    let Some(d) = digits(n) else { return false };
    if !ec_province_ok(&d) || d[2] > 6 {
        return false;
    }
    let sum: u32 = d
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = if i % 2 == 0 { v * 2 } else { *v };
            if x > 9 {
                x - 9
            } else {
                x
            }
        })
        .sum();
    sum % 10 == 0
}

/// RUC de Ecuador (13 dígitos): persona natural, entidad pública o sociedad.
pub fn ec_ruc(n: &str) -> bool {
    if n.len() != 13 {
        return false;
    }
    let Some(d) = digits(n) else { return false };
    if !ec_province_ok(&d) {
        return false;
    }
    let natural = || &n[10..] != "000" && ec_ci(&n[..10]);
    let public = || &n[9..] != "0000" && weighted(&d[..9], &[3, 2, 7, 6, 5, 4, 3, 2, 1]) % 11 == 0;
    let juridical =
        || &n[10..] != "000" && weighted(&d[..10], &[4, 3, 2, 7, 6, 5, 4, 3, 2, 1]) % 11 == 0;
    match d[2] {
        0..=5 => natural(),
        6 => public() || natural(),
        9 => public() || juridical(),
        _ => false,
    }
}

/// RIF de Venezuela: letra de tipo (V, E, J, P, G), 8 dígitos y verificador.
pub fn ve_rif(n: &str) -> bool {
    if n.len() != 10 {
        return false;
    }
    let base = match n.as_bytes()[0] {
        b'V' => 4,
        b'E' => 8,
        b'J' => 12,
        b'P' => 16,
        b'G' => 20,
        _ => return false,
    };
    let Some(d) = digits(&n[1..]) else {
        return false;
    };
    let c = (base + weighted(&d[..8], &[3, 2, 7, 6, 5, 4, 3, 2])) % 11;
    let expected = match c {
        0 | 1 => 0,
        x => 11 - x,
    };
    d[8] == expected
}

/// Comprueba la estructura del RUT de Uruguay (12 dígitos, departamento 01..22,
/// secuencia distinta de 000000 y bloque 001), sin revisar el dígito verificador.
pub(crate) fn uy_rut_shape(n: &str) -> bool {
    if n.len() != 12 {
        return false;
    }
    let Some(d) = digits(n) else { return false };
    let dept = d[0] * 10 + d[1];
    (1..=22).contains(&dept) && &n[2..8] != "000000" && &n[8..11] == "001"
}

/// RUT de Uruguay (12 dígitos).
/// Fuente: `python-stdnum` 2.2 (`stdnum.uy.rut`), basado en AGESIC / DGI.
pub fn uy_rut(n: &str) -> bool {
    if !uy_rut_shape(n) {
        return false;
    }
    let Some(d) = digits(n) else { return false };
    let rem = (11 - weighted(&d[..11], &[4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]) % 11) % 11;
    rem == d[11]
}

/// Cédula de identidad de Uruguay (6 o 7 dígitos de cuerpo más 1 dígito verificador).
/// Si el cuerpo tiene 6 dígitos se antepone un 0.
/// Fuente: <https://identificacioncivil.com/calculadora-digito-verificador-cedula-identidad/>.
pub fn uy_ci(n: &str) -> bool {
    if (n.len() != 7 && n.len() != 8) || all_same(n) {
        return false;
    }
    let Some(d) = digits(n) else { return false };
    let (body, check) = if d.len() == 7 {
        ([0, d[0], d[1], d[2], d[3], d[4], d[5]], d[6])
    } else {
        ([d[0], d[1], d[2], d[3], d[4], d[5], d[6]], d[7])
    };
    if body.iter().all(|&x| x == 0) {
        return false;
    }
    let sum = weighted(&body, &[2, 9, 8, 7, 6, 3, 4]);
    (10 - sum % 10) % 10 == check
}
