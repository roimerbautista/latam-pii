//! Pruebas de los documentos de Colombia. Todos los números son inventados; los
//! radicados usan el año 2099 para que ninguno sea el de un proceso real.

use latam_pii::{checksum, is_valid, Country, Detector, IdKind};

fn fixtures(name: &str) -> Vec<(String, bool)> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path)
        .expect("falta el archivo de casos; corre scripts/gen_fixtures.py")
        .lines()
        .map(|l| {
            let (n, v) = l.split_once(',').unwrap();
            (n.to_string(), v == "1")
        })
        .collect()
}

fn kinds(text: &str) -> Vec<(IdKind, String)> {
    Detector::builder()
        .countries([Country::CO])
        .build()
        .detect(text)
        .into_iter()
        .map(|f| (f.kind, f.text))
        .collect()
}

#[test]
fn nit_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("co_nit.csv") {
        assert_eq!(checksum::co_nit(&n), expected, "NIT {n}");
    }
}

#[test]
fn nit_con_guion_se_detecta_sin_contexto() {
    assert_eq!(
        kinds("Proveedor 900.123.456-8 al día"),
        vec![(IdKind::CoNit, "900.123.456-8".into())]
    );
    assert_eq!(
        kinds("Proveedor 900123456-8"),
        vec![(IdKind::CoNit, "900123456-8".into())]
    );
}

#[test]
fn nit_sin_guion_necesita_contexto() {
    assert!(kinds("Pedido 9001234568").is_empty());
    assert_eq!(
        kinds("NIT 9001234568"),
        vec![(IdKind::CoNit, "9001234568".into())]
    );
}

#[test]
fn nit_con_digito_incorrecto_no_se_detecta() {
    assert!(kinds("Proveedor 900.123.456-7").is_empty());
}

#[test]
fn cedula_con_contexto() {
    for t in [
        "Cédula de ciudadanía 1.023.456.789",
        "identificado con C.C. 80123456",
        "cedula 52.345.678",
    ] {
        let found = kinds(t);
        assert_eq!(found.len(), 1, "{t}");
        assert_eq!(found[0].0, IdKind::CoCc, "{t}");
    }
}

#[test]
fn cedula_sin_contexto_no_se_detecta() {
    assert!(kinds("Factura 1.023.456.789").is_empty());
}

#[test]
fn ocultar_y_restaurar_ida_y_vuelta() {
    let original = "Contrato entre 900.123.456-8 y la persona con cédula 80123456.";
    let r = Detector::new().redact(original);
    assert_eq!(
        r.text,
        "Contrato entre [CO_NIT_1] y la persona con cédula [CO_CC_1]."
    );
    assert_eq!(r.vault.restore(&r.text), original);
}

#[test]
fn radicado_forma_segun_el_acuerdo_201() {
    assert!(checksum::co_radicado_shape("11001310300120990012300"));
    // Tribunales: el despacho va en 000 (Circular PCSJC19-7).
    assert!(checksum::co_radicado_shape("25000234100020990004401"));
    // Departamento que no existe (12), año fuera de rango y consecutivo cero.
    assert!(!checksum::co_radicado_shape("12001310300120990012300"));
    assert!(!checksum::co_radicado_shape("11001310300118990012300"));
    assert!(!checksum::co_radicado_shape("11001310300121000012300"));
    assert!(!checksum::co_radicado_shape("11001310300120990000000"));
    // Largo distinto de 23.
    assert!(!checksum::co_radicado_shape("1100131030012099001230"));
    assert!(!checksum::co_radicado_shape("110013103001209900123000"));
}

#[test]
fn radicado_con_guiones_se_detecta_sin_contexto() {
    for t in [
        "Ver 11001-31-03-001-2099-00123-00 en el portal",
        "Ver 11-001-31-03-001-2099-00123-00 en el portal",
        "Ver 110013103001-2099-00123-00 en el portal",
        "Tutela 25000-23-41-000-2099-00044-01(AC)",
        "Ver 11001-3103-001-2099-00123-00 en el portal",
        "Ver 1100131030012099-00123-00 en el portal",
        "Ver 11001–31–03–001–2099–00123–00 en el portal",
        "Ver 11001\u{2011}31\u{2011}03\u{2011}001\u{2011}2099\u{2011}00123\u{2011}00 en el portal",
    ] {
        let found = kinds(t);
        assert_eq!(found.len(), 1, "{t}");
        assert_eq!(found[0].0, IdKind::CoRadicado, "{t}");
    }
}

#[test]
fn radicado_seguido_o_con_espacios_necesita_contexto() {
    assert!(kinds("Referencia 11001310300120990012300").is_empty());
    assert!(kinds("Referencia 11 001 31 03 001 2099 00123 00").is_empty());
    assert!(kinds("Referencia 11001 - 31 - 03 - 001 - 2099 - 00123 - 00").is_empty());
    // No es un documento de identidad: las palabras genéricas no le sirven.
    assert!(kinds("Documento 11001310300120990012300").is_empty());
    assert!(kinds("Documento de identidad 11001310300120990012300").is_empty());
    for t in [
        "Radicado: 11001310300120990012300",
        "RADICACIÓN: 11 001 31 03 001 2099 00123 00",
        "Rad. 11001 31 03 001 2099 00123 00",
        "Proceso No. 11001310300120990012300",
        "expediente 11001310300120990012300",
        "Radicado 11001 3103 001 2099 00123 00",
        "Radicado 11001 - 31 - 03 - 001 - 2099 - 00123 - 00",
        "Exp. 11001 3103 001 2099 00123 00",
        "Tutela No. 11001310300120990012300",
        "Radicados 11001310300120990012300",
        "Procesos: 11001310300120990012300",
        "Radicaciones 11001310300120990012300",
        "Expedientes 11001310300120990012300",
        "Demanda 11001310300120990012300 ante el juzgado",
        "Radicado 11001\u{a0}31\u{a0}03\u{a0}001\u{a0}2099\u{a0}00123\u{a0}00",
    ] {
        let found = kinds(t);
        assert_eq!(found.len(), 1, "{t}");
        assert_eq!(found[0].0, IdKind::CoRadicado, "{t}");
    }
}

#[test]
fn radicado_sin_los_digitos_de_recursos_necesita_contexto() {
    assert!(kinds("Ver 11001-31-03-001-2099-00123 en el portal").is_empty());
    assert!(kinds("Referencia 110013103001209900123").is_empty());
    for (t, expected) in [
        (
            "Radicado 11001-31-03-001-2099-00123.",
            "11001-31-03-001-2099-00123",
        ),
        ("Proceso 110013103001209900123", "110013103001209900123"),
        ("CUI 110016000028209900123", "110016000028209900123"),
    ] {
        assert_eq!(kinds(t), vec![(IdKind::CoRadicado, expected.into())], "{t}");
    }
}

#[test]
fn radicado_no_se_come_el_dia_ni_la_hora_que_sigue() {
    let d = Detector::new();
    for (t, expected) in [
        (
            "Radicado 11001-31-03-001-2099-00123 12 de mayo",
            "Radicado [CO_RADICADO_1] 12 de mayo",
        ),
        (
            "Radicado 11001-31-03-001-2099-00123 - 12 de mayo",
            "Radicado [CO_RADICADO_1] - 12 de mayo",
        ),
        (
            "Proceso 110013103001209900123 10:30 audiencia",
            "Proceso [CO_RADICADO_1] 10:30 audiencia",
        ),
        (
            "Radicado 11001 31 03 001 2099 00123 00 12 de mayo",
            "Radicado [CO_RADICADO_1] 12 de mayo",
        ),
    ] {
        assert_eq!(d.redact(t).text, expected, "{t}");
    }
}

#[test]
fn radicado_con_un_solo_guion_necesita_contexto() {
    assert!(kinds("Lote 110013103001209900123-00").is_empty());
    assert_eq!(kinds("Radicado 110013103001209900123-00").len(), 1);
}

#[test]
fn radicado_con_forma_invalida_no_se_detecta() {
    assert!(kinds("Radicado 12001-31-03-001-2099-00123-00").is_empty());
    assert!(kinds("Radicado 11001-31-03-001-1899-00123-00").is_empty());
    assert!(kinds("Radicado 11001-31-03-001-2099-00000-00").is_empty());
}

#[test]
fn radicado_pegado_a_otros_digitos_no_se_detecta() {
    assert!(kinds("Radicado 911001310300120990012300").is_empty());
    assert!(kinds("Radicado 110013103001209900123009").is_empty());
}

#[test]
fn radicado_no_se_parte_en_una_cedula() {
    // Con «cédula» cerca, los grupos del radicado no se toman como cédula.
    let t = "Demandante con cédula, radicado 11 001 31 03 001 2099 00123 00";
    assert_eq!(
        kinds(t),
        vec![(IdKind::CoRadicado, "11 001 31 03 001 2099 00123 00".into())]
    );
}

#[test]
fn radicado_valido_como_numero_suelto() {
    assert!(is_valid(
        IdKind::CoRadicado,
        "11001-31-03-001-2099-00123-00"
    ));
    assert!(is_valid(IdKind::CoRadicado, "11001310300120990012300"));
    assert!(is_valid(
        IdKind::CoRadicado,
        "11 001 31 03 001 2099 00123 00"
    ));
    assert!(!is_valid(
        IdKind::CoRadicado,
        "12001-31-03-001-2099-00123-00"
    ));
    assert!(!is_valid(IdKind::CoRadicado, "2099-00123"));
}

#[test]
fn radicado_ida_y_vuelta() {
    let original = "Me notificaron del proceso 11001-31-03-001-2099-00123-00, \
                    donde soy demandado con cédula 80123456.";
    let r = Detector::new().redact(original);
    assert_eq!(
        r.text,
        "Me notificaron del proceso [CO_RADICADO_1], \
         donde soy demandado con cédula [CO_CC_1]."
    );
    assert_eq!(r.vault.restore(&r.text), original);
}
