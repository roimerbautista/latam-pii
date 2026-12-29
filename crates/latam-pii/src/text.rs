//! Utilidades de texto: normalización, límites de palabra y contexto.

/// Pasa a minúsculas y quita tildes comunes del español y portugués.
pub(crate) fn fold(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

/// Deja solo letras y dígitos, en mayúsculas.
pub(crate) fn compact(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric() || *c == '&')
        .flat_map(|c| c.to_uppercase())
        .collect()
}

/// Letra o dígito. Unicode cuenta «º» y «ª» como letras, pero en «Nº12345678»
/// son un signo: no forman parte del número ni de la palabra.
fn is_alnum(c: char) -> bool {
    c.is_alphanumeric() && !matches!(c, 'º' | 'ª')
}

fn is_word(c: char) -> bool {
    is_alnum(c) || c == '&'
}

/// Comprueba que el tramo `start..end` no esté pegado a otras letras o dígitos,
/// ni sea parte de un número más largo con separadores (por ejemplo `1.234.567.890`).
#[cfg(test)]
pub(crate) fn has_boundaries(text: &str, start: usize, end: usize) -> bool {
    boundary_before(text, start) && boundary_after(text, end)
}

/// No hay una letra o un dígito pegado justo antes de `start`.
pub(crate) fn boundary_before(text: &str, start: usize) -> bool {
    let mut before = text[..start].chars().rev();
    match before.next() {
        Some(c) if is_word(c) => false,
        Some('.' | '-') => !before.next().is_some_and(|d| d.is_ascii_digit()),
        Some(',') => !comma_joins_before(text, start),
        Some('/') => {
            !before.next().is_some_and(|d| d.is_ascii_digit()) || slash_separates(text, start - 1)
        }
        _ => true,
    }
}

/// No hay una letra o un dígito pegado justo después de `end`. Un `&` sí puede
/// seguir al número: en un enlace separa los parámetros (`?dni=12345678&x=1`).
pub(crate) fn boundary_after(text: &str, end: usize) -> bool {
    let mut after = text[end..].chars();
    match after.next() {
        Some(c) if is_alnum(c) => false,
        Some('.' | '-') => !after.next().is_some_and(|d| d.is_ascii_digit()),
        Some(',') => !comma_joins_after(text, end),
        Some('/') => {
            !after.next().is_some_and(|d| d.is_ascii_digit()) || slash_separates(text, end)
        }
        _ => true,
    }
}

/// Cuántos dígitos seguidos hay al final de `s`.
fn digits_at_end(s: &str) -> usize {
    s.bytes().rev().take_while(u8::is_ascii_digit).count()
}

/// Cuántos dígitos seguidos hay al principio de `s`.
fn digits_at_start(s: &str) -> usize {
    s.bytes().take_while(u8::is_ascii_digit).count()
}

/// `s` empieza con una coma pegada a otra cosa, como entre las columnas de un CSV.
fn starts_with_csv_comma(s: &str) -> bool {
    s.strip_prefix(',')
        .is_some_and(|rest| rest.chars().next().is_some_and(|c| !c.is_whitespace()))
}

/// La coma de antes de `start` es parte de un número (`1,234` o `-12,0463731`) y no
/// la que separa dos columnas (`1,20123456786,Ana`).
fn comma_joins_before(text: &str, start: usize) -> bool {
    let left = &text[..start - 1];
    let left_digits = digits_at_end(left);
    let right_digits = digits_at_start(&text[start..]);
    // Más de 8 decimales no se escriben a mano; más de 3 dígitos a la izquierda no
    // son miles.
    if !(1..=3).contains(&left_digits) || !(1..=8).contains(&right_digits) {
        return false;
    }
    let after = &text[start + right_digits..];
    if right_digits == 3 {
        return !after.starts_with(['.', '-']);
    }
    !left[..left.len() - left_digits].ends_with(',') && !starts_with_csv_comma(after)
}

/// La coma de `end` es parte de un número (`12345678,50` o `123,456`) y no la que
/// separa dos columnas (`20123456786,25,Lima`).
fn comma_joins_after(text: &str, end: usize) -> bool {
    let left = &text[..end];
    let left_digits = digits_at_end(left);
    let before = &left[..left.len() - left_digits];
    let rest = &text[end + 1..];
    let right_digits = digits_at_start(rest);
    // Tras un guion o una letra (`…-09`, `…-K`) termina un documento, no una cantidad.
    if left_digits == 0 || before.ends_with(|c: char| c == '-' || is_word(c)) {
        return false;
    }
    match right_digits {
        // Con otra coma antes de un número largo (`Ana,20123456786,25`) son columnas.
        1 | 2 => {
            !starts_with_csv_comma(&rest[right_digits..])
                && !(left_digits > 3 && before.ends_with(','))
        }
        3 => left_digits <= 3 && !before.ends_with('.'),
        _ => false,
    }
}

/// La barra de `at` separa dos números largos (`20123456786/20512345678`) y no une
/// dos partes de un código (`12.345.678/0001-95`, `123/2026`).
fn slash_separates(text: &str, at: usize) -> bool {
    digits_at_end(&text[..at]) >= 6 && digits_at_start(&text[at + 1..]) >= 6
}

/// Justo antes de `start` hay otro grupo de 3 dígitos o más separado por un
/// espacio, como pasa dentro de un teléfono o una tarjeta. Un grupo de 1 o 2
/// dígitos («21 años», «12/03») no cuenta.
pub(crate) fn spaced_group_before(text: &str, start: usize) -> bool {
    text[..start]
        .strip_suffix(' ')
        .is_some_and(|rest| rest.bytes().rev().take_while(u8::is_ascii_digit).count() >= 3)
}

/// Como [`spaced_group_before`], pero justo después de `end`.
pub(crate) fn spaced_group_after(text: &str, end: usize) -> bool {
    text[end..]
        .strip_prefix(' ')
        .is_some_and(|rest| rest.bytes().take_while(u8::is_ascii_digit).count() >= 3)
}

/// El número viene pegado a una de sus palabras clave, como en `DNI12345678`:
/// las letras justo antes de `start` forman exactamente una palabra clave.
pub(crate) fn glued_keyword(text: &str, start: usize, keywords: &[&str]) -> bool {
    let word: String = {
        let rev: Vec<char> = text[..start]
            .chars()
            .rev()
            .take_while(|c| c.is_alphabetic())
            .collect();
        rev.into_iter().rev().collect()
    };
    if word.is_empty() {
        return false;
    }
    // La palabra debe empezar en un límite (no ser el final de otra más larga).
    let word_start = start - word.len();
    if text[..word_start].chars().next_back().is_some_and(is_word) {
        return false;
    }
    let folded = fold(&word);
    keywords.iter().any(|k| {
        if k.bytes().any(|c| c.is_ascii_uppercase()) {
            word == *k
        } else {
            folded == *k
        }
    })
}

/// Tamaño de la ventana de contexto antes del número, en caracteres.
const BEFORE: usize = 48;
/// Tamaño de la ventana de contexto después del número, en caracteres.
const AFTER: usize = 24;

/// Busca alguna palabra clave cerca del tramo `start..end`.
/// Las palabras clave en minúsculas deben venir ya normalizadas con [`fold`];
/// las que tienen mayúsculas se comparan tal cual, distinguiendo mayúsculas.
///
/// La palabra clave solo cuenta para el número más cercano: si entre ella y el
/// tramo hay otro dígito, no se usa. Así en `DNI 12345678 y pedido 87654321`
/// el pedido no se toma como DNI.
pub(crate) fn has_context(text: &str, start: usize, end: usize, keywords: &[&str]) -> bool {
    if keywords.is_empty() {
        return false;
    }
    let before_raw: String = {
        let rev: Vec<char> = text[..start].chars().rev().take(BEFORE).collect();
        rev.into_iter().rev().collect()
    };
    let after_raw: String = text[end..].chars().take(AFTER).collect();
    let before = fold(&before_raw);
    let after = fold(&after_raw);
    keywords.iter().any(|k| {
        // Una sigla corta y ambigua (como «CC» o «RUN») se escribe en mayúsculas en
        // la lista y solo cuenta si aparece así en el texto: «150 cc» o «run the
        // job» no son contexto.
        let (b, a) = if k.bytes().any(|c| c.is_ascii_uppercase()) {
            (before_raw.as_str(), after_raw.as_str())
        } else {
            (before.as_str(), after.as_str())
        };
        let strict = k.bytes().any(|c| c.is_ascii_uppercase());
        word_positions(b, k).any(|(_, e)| !has_other_number(&b[e..]))
            || word_positions(a, k).any(|(s, _)| !has_other_number(&a[..s]))
            || (strict && title_with_colon(&before_raw, k))
    })
}

/// Como [`has_context`], pero la palabra clave tiene que estar antes del número.
/// La ventana de después empieza en el propio número, y sus dígitos cortan
/// cualquier palabra que venga detrás.
pub(crate) fn has_context_before(text: &str, start: usize, keywords: &[&str]) -> bool {
    has_context(text, start, start, keywords)
}

/// Una sigla en mayúsculas también vale escrita con mayúscula inicial si la
/// siguen dos puntos y justo después el número, como en un formulario:
/// «Run: 12345678-5». «Run the job» o «Cc: juan, total …» siguen sin contar.
fn title_with_colon(before: &str, sigla: &str) -> bool {
    let mut chars = sigla.chars();
    let title: String = chars
        .next()
        .into_iter()
        .chain(chars.flat_map(char::to_lowercase))
        .collect();
    let found = word_positions(before, &title).any(|(_, e)| before[e..].trim() == ":");
    found
}

/// Palabras de relleno que pueden ir entre la palabra genérica y el número:
/// «documento nro. 12345678», «mi documento de identidad es 12345678».
const FILLER: &[&str] = &[
    "de", "del", "es", "nro", "no", "n", "num", "numero", "mi", "su",
];

/// Signos que pueden ir entre la palabra clave y el número.
fn is_filler_sign(c: char) -> bool {
    c.is_whitespace() || ":.#°ºª-=()".contains(c)
}

/// Una de las palabras clave está justo antes de `start`, con solo signos o
/// palabras de relleno en medio: «DNI 45 678 912», «DNI Nº: 45 678 912».
pub(crate) fn keyword_right_before(text: &str, start: usize, keywords: &[&str]) -> bool {
    let raw: String = {
        let rev: Vec<char> = text[..start].chars().rev().take(BEFORE).collect();
        rev.into_iter().rev().collect()
    };
    let folded = fold(&raw);
    keywords.iter().any(|k| {
        let hay = if k.bytes().any(|c| c.is_ascii_uppercase()) {
            &raw
        } else {
            &folded
        };
        let found = word_positions(hay, k).any(|(_, e)| {
            let gap = fold(&hay[e..]);
            gap.chars().all(|c| is_alnum(c) || is_filler_sign(c))
                && gap
                    .split(|c: char| !is_alnum(c))
                    .all(|w| w.is_empty() || FILLER.contains(&w))
        });
        found
    })
}

/// Las palabras que hay antes de `start`, normalizadas y de la más cercana a la
/// más lejana. Vacío si entre la última y el número hay algo más que signos.
fn words_before(text: &str, start: usize) -> Vec<String> {
    let before: String = {
        let rev: Vec<char> = text[..start].chars().rev().take(BEFORE).collect();
        rev.into_iter().rev().collect()
    };
    let folded = fold(&before);
    let tail_ok = folded
        .chars()
        .rev()
        .take_while(|c| !is_alnum(*c))
        .all(is_filler_sign);
    if !tail_ok {
        return Vec::new();
    }
    folded
        .split(|c: char| !is_alnum(c))
        .filter(|w| !w.is_empty())
        .rev()
        .map(str::to_string)
        .collect()
}

/// Cuántas palabras de relleno se aceptan entre la palabra genérica y el número.
const MAX_FILLER: usize = 3;

/// Una palabra genérica («documento», «identidad»…) está justo antes de `start`,
/// con solo signos o palabras de relleno en medio. «documento factura F0012345»
/// no cuenta, porque «factura» está en medio.
pub(crate) fn generic_right_before(text: &str, start: usize) -> bool {
    generic_position(&words_before(text, start)).is_some()
}

/// Como [`generic_right_before`], pero exige una frase que solo se usa para el
/// documento de una persona: «documento de identidad» o «nro. de documento».
/// «documento 1234567» no cuenta.
pub(crate) fn generic_phrase_right_before(text: &str, start: usize) -> bool {
    let words = words_before(text, start);
    let Some(i) = generic_position(&words) else {
        return false;
    };
    let previous = words[i + 1..]
        .iter()
        .map(String::as_str)
        .find(|w| *w != "de");
    match words[i].as_str() {
        "documento" => previous.is_some_and(|w| matches!(w, "nro" | "no" | "n" | "num" | "numero")),
        _ => previous == Some("documento"),
    }
}

/// Posición de la palabra genérica más cercana, saltando el relleno.
fn generic_position(words: &[String]) -> Option<usize> {
    let i = words
        .iter()
        .take(MAX_FILLER + 1)
        .position(|w| !FILLER.contains(&w.as_str()))?;
    crate::countries::GENERIC_CONTEXT
        .contains(&words[i].as_str())
        .then_some(i)
}

/// Hay otro número largo (6 dígitos o más, contando separadores `.`, `-` o un
/// espacio entre grupos) entre la palabra clave y el candidato. Así la palabra
/// clave no alcanza a otro número, pero una hora («09:13»), un día o un
/// número de orden corto no la cortan.
fn has_other_number(s: &str) -> bool {
    let mut count = 0;
    let mut prev_digit = false;
    for c in s.chars() {
        if c.is_ascii_digit() {
            count += 1;
            if count >= 6 {
                return true;
            }
            prev_digit = true;
        } else if matches!(c, '.' | '-' | ' ') && prev_digit {
            prev_digit = false;
        } else {
            count = 0;
            prev_digit = false;
        }
    }
    false
}

/// Posiciones (inicio, fin) de `needle` como palabra completa dentro de `haystack`.
fn word_positions<'a>(
    haystack: &'a str,
    needle: &'a str,
) -> impl Iterator<Item = (usize, usize)> + 'a {
    let mut from = 0;
    std::iter::from_fn(move || {
        while let Some(pos) = haystack.get(from..)?.find(needle) {
            let s = from + pos;
            let e = s + needle.len();
            from = s + haystack[s..].chars().next().map_or(1, char::len_utf8);
            let ok_before = haystack[..s]
                .chars()
                .next_back()
                .map_or(true, |c| !c.is_alphanumeric());
            let ok_after = haystack[e..]
                .chars()
                .next()
                .map_or(true, |c| !c.is_alphanumeric());
            if ok_before && ok_after {
                return Some((s, e));
            }
        }
        None
    })
}

#[cfg(test)]
#[test]
fn sigla_con_mayuscula_inicial_y_dos_puntos() {
    let kw = ["RUN"];
    assert!(has_context("Run: 123456785", 5, 14, &kw));
    assert!(has_context("RUN 123456785", 4, 13, &kw));
    assert!(!has_context("Run the job 123456785", 12, 21, &kw));
    assert!(!has_context("run: 123456785", 5, 14, &kw));
    assert!(!has_context("Cc: juan, total 80123456", 16, 24, &["CC"]));
}

#[cfg(test)]
#[test]
fn coma_entre_columnas_o_dentro_de_un_numero() {
    // Límite de antes y de después del tramo entre corchetes.
    let at = |t: &str| {
        let (start, end) = (t.find('[').unwrap(), t.find(']').unwrap() - 1);
        let clean = t.replace(['[', ']'], "");
        (boundary_before(&clean, start), boundary_after(&clean, end))
    };
    for t in [
        "20123456786,[20123456786]",
        "[20123456786],20123456786",
        "1,[20123456786],Ana",
        "1,[20123456786]",
        "Ana,[80123456],25,Lima",
        "Ana,[20123456786],25",
        "[123.456.789-09],123.456.789-09",
        "1,[900.123.456-8],25",
        "[12.345.678-K],25",
        "7,[PEGJ800101HDFRRN03],45",
        "[20123456786]/20512345678",
        "clientes/[20123456786]/editar",
        "?dni=[12345678]&x=1",
    ] {
        assert_eq!(at(t), (true, true), "{t}");
    }
    for t in [
        "[12345678],50",
        "[123],456",
        "[12.345.678]/0001-95",
        "[12345678],5.",
    ] {
        assert!(!at(t).1, "{t}");
    }
    for t in ["1,[234]", "-12,[0463731]", "0,[12345678] m", "123/[2026]"] {
        assert!(!at(t).0, "{t}");
    }
}

#[cfg(test)]
#[test]
fn palabra_generica_justo_antes() {
    let at = |t: &str| generic_right_before(t, t.len());
    assert!(at("Nro. de documento: "));
    assert!(at("Mi documento es "));
    assert!(at("documento de identidad "));
    assert!(at("N° de documento nro. "));
    assert!(at("Documento Nº "));
    assert!(at("Documento Nº"));
    assert!(!at("Adjunto el documento factura "));
    assert!(!at("Documento: expediente "));
    assert!(!at("ver doc "));
    assert!(!at("documento, pedido "));
}

#[cfg(test)]
#[test]
fn frase_generica_justo_antes() {
    let at = |t: &str| generic_phrase_right_before(t, t.len());
    assert!(at("Documento de identidad: "));
    assert!(at("documento de identidad nro. "));
    assert!(at("Nro. de documento: "));
    assert!(at("N° de documento "));
    assert!(at("Nº documento: "));
    assert!(at("Número de documento de identidad es "));
    assert!(!at("documento "));
    assert!(!at("Documento: "));
    assert!(!at("Documento Nº "));
    assert!(!at("Nro. de documento factura "));
    assert!(!at("identidad "));
}

#[cfg(test)]
#[test]
fn palabra_propia_justo_antes() {
    let at = |t: &str| keyword_right_before(t, t.len(), &["dni", "CC"]);
    assert!(at("DNI "));
    assert!(at("mi dni es: "));
    assert!(at("DNI Nº "));
    assert!(at("CC No. "));
    assert!(!at("cc "));
    assert!(!at("DNI pendiente, tel "));
    assert!(!at("DNI, "));
    assert!(!at("DNI 987 "));
}

#[cfg(test)]
#[test]
fn numero_largo_entre_medio() {
    assert!(has_other_number(" 12345678 y "));
    assert!(has_other_number(" 12.345.678 y "));
    assert!(!has_other_number(
        " para la reserva?\n[09:13] Luis: dale, es "
    ));
    assert!(!has_other_number(" el 28/12/2026 es "));
}

#[cfg(test)]
fn contains_word(haystack: &str, needle: &str) -> bool {
    word_positions(haystack, needle).next().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_quita_tildes() {
        assert_eq!(fold("CÉDULA Ñandú"), "cedula nandu");
    }

    #[test]
    fn palabra_completa() {
        assert!(contains_word("mi dni es", "dni"));
        assert!(!contains_word("admnistrador", "dni"));
        assert!(contains_word("cpf:", "cpf"));
    }

    #[test]
    fn contexto_solo_para_el_numero_mas_cercano() {
        let t = "DNI 12345678 y pedido 87654321";
        assert!(has_context(t, 4, 12, &["dni"]));
        assert!(!has_context(t, 22, 30, &["dni"]));
        let t = "12345678 (DNI) y 87654321";
        assert!(has_context(t, 0, 8, &["dni"]));
    }

    #[test]
    fn siglas_en_mayusculas_distinguen_mayusculas() {
        assert!(has_context("CC 80123456", 3, 11, &["CC"]));
        assert!(!has_context("150 cc 80123456", 7, 15, &["CC"]));
    }

    #[test]
    fn palabra_clave_pegada() {
        assert!(glued_keyword("DNI12345678", 3, &["dni"]));
        assert!(glued_keyword("mi dni12345678", 6, &["dni"]));
        assert!(!glued_keyword("ADNI12345678", 4, &["dni"]));
        assert!(!glued_keyword("ABC12345678", 3, &["dni"]));
        assert!(!glued_keyword("cc12345678", 2, &["CC"]));
    }

    #[test]
    fn limites() {
        let t = "x 12345678 y";
        assert!(has_boundaries(t, 2, 10));
        let t = "112345678";
        assert!(!has_boundaries(t, 1, 9));
        let t = "1.12.345.678";
        assert!(!has_boundaries(t, 2, 12));
    }
}
