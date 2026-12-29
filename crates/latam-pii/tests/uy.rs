//! Pruebas de los documentos de Uruguay. Todos los números son inventados.

use latam_pii::{checksum, Country, Detector, IdKind};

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
        .countries([Country::UY])
        .build()
        .detect(text)
        .into_iter()
        .map(|f| (f.kind, f.text))
        .collect()
}

#[test]
fn rut_coincide_con_python_stdnum() {
    for (n, expected) in fixtures("uy_rut.csv") {
        assert_eq!(checksum::uy_rut(&n), expected, "RUT {n}");
    }
}

#[test]
fn rut_con_y_sin_formato() {
    for (t, expected) in [
        ("Factura para 21-123456-001-9 emitida", "21-123456-001-9"),
        ("Empresa 211234560019 registrada", "211234560019"),
        ("RUT 12 345678 001 2", "12 345678 001 2"),
        ("RUT 12345678001-2", "12345678001-2"),
    ] {
        assert_eq!(kinds(t), vec![(IdKind::UyRut, expected.into())], "{t}");
    }
}

#[test]
fn rut_invalido_no_se_detecta() {
    // Dígito verificador incorrecto sin contexto propio
    assert!(kinds("Factura 21-123456-001-8").is_empty());
    assert!(kinds("Factura 211234560018").is_empty());
    // Departamento fuera de 01..22
    assert!(kinds("RUT 23-123456-001-0").is_empty());
    // Secuencia 000000
    assert!(kinds("RUT 21-000000-001-0").is_empty());
    // Bloque distinto de 001
    assert!(kinds("RUT 21-123456-002-9").is_empty());
}

#[test]
fn rut_pegado_a_otros_digitos_no_se_detecta() {
    assert!(kinds("Código 9211234560019").is_empty());
    assert!(kinds("Código 2112345600190").is_empty());
}

#[test]
fn cedula_con_formato_se_detecta_sin_contexto() {
    for (t, expected) in [
        ("Titular 1.234.567-2", "1.234.567-2"),
        ("Titular 1234567-2", "1234567-2"),
        ("Titular 987.654-9", "987.654-9"),
        ("Titular 987654-9", "987654-9"),
        ("Titular 2.345.678-3", "2.345.678-3"),
    ] {
        assert_eq!(kinds(t), vec![(IdKind::UyCi, expected.into())], "{t}");
    }
}

#[test]
fn cedula_sin_guion_necesita_contexto() {
    assert!(kinds("Pedido 12345672").is_empty());
    assert!(kinds("Pedido 9876549").is_empty());
    assert_eq!(
        kinds("C.I. 12345672"),
        vec![(IdKind::UyCi, "12345672".into())]
    );
    assert_eq!(
        kinds("Cédula de identidad 9876549"),
        vec![(IdKind::UyCi, "9876549".into())]
    );
}

#[test]
fn cedula_invalida_o_pegada_no_se_detecta() {
    // Dígito verificador incorrecto sin contexto propio
    assert!(kinds("Titular 1.234.567-3").is_empty());
    assert!(kinds("Titular 987.654-0").is_empty());
    // Empieza con cero
    assert!(kinds("C.I. 09876549").is_empty());
    // Pegada a otros dígitos
    assert!(kinds("C.I. 912345672").is_empty());
    assert!(kinds("C.I. 123456729").is_empty());
    assert!(kinds("Titular 91.234.567-2").is_empty());
}

#[test]
fn ocultar_y_restaurar_ida_y_vuelta() {
    let original = "Empresa RUT 21-123456-001-9, titular C.I. 1.234.567-2 y socio 987.654-9.";
    let r = Detector::builder()
        .countries([Country::UY])
        .build()
        .redact(original);
    assert_eq!(
        r.text,
        "Empresa RUT [UY_RUT_1], titular C.I. [UY_CI_1] y socio [UY_CI_2]."
    );
    assert_eq!(r.vault.restore(&r.text), original);
}

#[test]
fn digito_incorrecto_se_oculta_solo_con_su_palabra_clave() {
    let d = Detector::builder().countries([Country::UY]).build();
    let rut = d.detect("RUT 21-123456-001-8");
    assert_eq!(rut.len(), 1);
    assert_eq!(rut[0].kind, IdKind::UyRut);
    assert!(!rut[0].checksum_valid);

    let ci = d.detect("C.I. 1.234.567-3");
    assert_eq!(ci.len(), 1);
    assert_eq!(ci[0].kind, IdKind::UyCi);
    assert!(!ci[0].checksum_valid);
}

#[test]
fn detector_por_defecto_reconoce_uruguay() {
    let d = Detector::new();
    let f = d.detect("Proveedor 21-123456-001-9, representante C.I. 1.234.567-2.");
    let found: Vec<_> = f.into_iter().map(|x| (x.kind, x.text)).collect();
    assert_eq!(
        found,
        vec![
            (IdKind::UyRut, "21-123456-001-9".into()),
            (IdKind::UyCi, "1.234.567-2".into()),
        ]
    );
}

#[test]
fn cedula_no_se_oculta_con_una_palabra_generica() {
    assert!(checksum::uy_ci("9876549"));
    assert!(kinds("documento 9876549").is_empty());
    let d = Detector::builder().countries([Country::UY]).build();
    assert_eq!(d.redact("documento 9876549").text, "documento 9876549");

    for texto in [
        "Documento de identidad 9876549",
        "Nro. de documento 9876549",
        "C.I. 9876549",
    ] {
        assert_eq!(
            kinds(texto),
            vec![(IdKind::UyCi, "9876549".into())],
            "{texto}"
        );
    }
}
