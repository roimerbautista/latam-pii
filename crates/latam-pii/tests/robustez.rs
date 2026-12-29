//! Casos difíciles: textos sin documentos, caracteres raros y entradas grandes.

use latam_pii::{Detector, IdKind, Style};

#[test]
fn texto_comun_sin_documentos_no_da_falsos_positivos() {
    let d = Detector::new();
    for t in [
        "Reunión el 28/12/2026 a las 09:30, sala 3.",
        "Llámame al +51 976 543 210 o al (01) 234-5678.",
        "Total: S/ 1.234.567,89 — USD 12,345.67",
        "Pedido #20261228 enviado; guía 0001-00012345.",
        "id=550e8400-e29b-41d4-a716-446655440000",
        "https://ejemplo.com/productos/12345678?ref=abc",
        "La versión 1.2.3 salió en 2026.",
        "Coordenadas -12.046374, -77.042793",
        "Tarjeta de prueba 4111 1111 1111 1111",
    ] {
        let found = d.detect(t);
        assert!(found.is_empty(), "{t}: {found:?}");
    }
}

#[test]
fn la_palabra_clave_no_alcanza_a_otros_numeros() {
    let d = Detector::new();
    let r = d.redact("DNI 12345678 y pedido 87654321 por S/ 45000000");
    assert_eq!(r.text, "DNI [PE_DNI_1] y pedido 87654321 por S/ 45000000");
    let r = d.redact("Cédula 80123456, factura 99887766");
    assert_eq!(r.text, "Cédula [CO_CC_1], factura 99887766");
}

#[test]
fn siglas_ambiguas_en_minusculas_no_son_contexto() {
    let d = Detector::new();
    for t in [
        "Moto de 150 cc, precio 12500000",
        "main.cpp version 20231201",
        "el ci del proyecto corre 12345678",
    ] {
        let found = d.detect(t);
        assert!(found.is_empty(), "{t}: {found:?}");
    }
    // «12345678-5» tiene el formato del RUT con guion y su dígito es válido, así
    // que se sigue ocultando (mejor de más que dejarlo pasar), pero «run» ya no
    // cuenta como contexto.
    let f = d.detect("run the job 12345678-5");
    assert_eq!(f.len(), 1);
    assert!(!f[0].has_context);
    // En mayúsculas siguen sirviendo.
    assert_eq!(d.detect("CC 80123456").len(), 1);
    assert_eq!(d.detect("CE 001234567").len(), 1);
    assert_eq!(d.detect("RUN 12345678-5").len(), 1);
}

#[test]
fn numeros_con_espacios_o_pegados_a_la_palabra_clave() {
    let d = Detector::new();
    for (t, kind, text) in [
        ("dni: 12 345 678", IdKind::PeDni, "12 345 678"),
        ("DNI 1234 5678", IdKind::PeDni, "1234 5678"),
        ("cpf 529 982 247 25", IdKind::BrCpf, "529 982 247 25"),
        ("RUC 20 1234 5678 6", IdKind::PeRuc, "20 1234 5678 6"),
        ("DNI12345678", IdKind::PeDni, "12345678"),
        ("mi ruc20123456786", IdKind::PeRuc, "20123456786"),
        ("cédula 80 123 456", IdKind::CoCc, "80 123 456"),
    ] {
        let f = d.detect(t);
        assert_eq!(f.len(), 1, "{t}: {f:?}");
        assert_eq!((f[0].kind, f[0].text.as_str()), (kind, text), "{t}");
    }
}

#[test]
fn con_espacios_y_sin_contexto_no_se_detecta() {
    let d = Detector::new();
    for t in [
        "llama al 529 982 247 25",
        "código 20 1234 5678 6",
        "ABC12345678",
    ] {
        assert!(d.detect(t).is_empty(), "{t}");
    }
}

#[test]
fn palabras_genericas_no_tapan_facturas_ni_expedientes() {
    let d = Detector::new();
    for t in [
        "Adjunto el documento factura F0012345",
        "ver doc INV20240001 en la carpeta",
        "Documento: expediente 2024123456",
        "documento 1234567",
    ] {
        assert!(d.detect(t).is_empty(), "{t}: {:?}", d.detect(t));
    }
}

#[test]
fn palabras_genericas_sirven_de_contexto() {
    let d = Detector::builder()
        .countries([latam_pii::Country::PE])
        .build();
    for t in [
        "Nro. de documento: 12345678",
        "Mi documento es 12345678",
        "N° de documento nro. 12345678",
        "número de identificación 12345678",
        "documento de identidad 12345678",
    ] {
        let f = d.detect(t);
        assert_eq!(f.len(), 1, "{t}: {f:?}");
        assert_eq!(f[0].kind, IdKind::PeDni, "{t}");
    }
    // «doc» no cuenta, y la palabra genérica solo vale justo antes del número.
    assert!(d.detect("docker run 12345678").is_empty());
    assert!(d.detect("ver doc 12345678").is_empty());
    assert!(d.detect("el documento pedido 12345678").is_empty());
}

#[test]
fn restaurar_tolera_minusculas_y_espacios_y_avisa_los_desconocidos() {
    let r = Detector::new().redact("DNI 12345678");
    let respuesta = "[pe_dni_1], [ PE_DNI_1 ], [PE_DNI_1] y [PE_DNI_2]";
    assert_eq!(
        r.vault.restore(respuesta),
        "12345678, 12345678, 12345678 y [PE_DNI_2]"
    );
    assert_eq!(r.vault.unknown_placeholders(respuesta), vec!["[PE_DNI_2]"]);
    assert!(r.vault.unknown_placeholders("[pe_dni_1]").is_empty());
}

#[test]
fn marcador_en_minusculas_en_el_texto_original_no_se_confunde() {
    let original = "Plantilla [pe_dni_1]; DNI real 12345678";
    let r = Detector::new().redact(original);
    assert_eq!(r.text, "Plantilla [pe_dni_1]; DNI real [PE_DNI_2]");
    assert_eq!(r.vault.restore(&r.text), original);
}

#[test]
fn texto_que_ya_trae_un_marcador_no_se_confunde_al_restaurar() {
    let original = "El cliente escribió [PE_DNI_1] en el formulario y su DNI es 12345678.";
    let r = Detector::new().redact(original);
    assert_eq!(
        r.text,
        "El cliente escribió [PE_DNI_1] en el formulario y su DNI es [PE_DNI_2]."
    );
    assert_eq!(r.vault.restore(&r.text), original);
}

#[test]
fn caracteres_raros_no_rompen_nada() {
    let d = Detector::new();
    let samples = [
        "",
        "DNI",
        "DNI ",
        "🙂DNI 12345678🙂",
        "ñ12345678ñ",
        "DNI\u{00a0}12345678",
        "DNI\t12345678\r\n",
        "RUC: 20123456786\u{200b}",
        "ＤＮＩ　１２３４５６７８",
        "[[[[]]]]",
        "CURP PEGJ800101HDFRRN0\u{212a}",
        "\u{212a}\u{212a}\u{212a}\u{212a}800101HDFRRN03",
    ];
    for s in samples {
        let r = d.redact(s);
        assert_eq!(r.vault.restore(&r.text), s, "{s:?}");
        for style in [Style::Label, Style::Mask] {
            let _ = d.redact_with(s, style);
        }
    }
}

#[test]
fn ida_y_vuelta_con_textos_aleatorios() {
    // Generador simple y determinista, sin dependencias.
    let mut seed: u64 = 20261228;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let pieces = [
        "DNI ",
        "RUC ",
        "CPF ",
        "CUIT ",
        "RUT ",
        "NIT ",
        "cédula ",
        "12345678",
        "20123456786",
        "123.456.789-09",
        "27-12345678-0",
        "12.345.678-5",
        "900.123.456-8",
        "PEGJ800101HDFRRN03",
        " ",
        ", ",
        ".",
        "-",
        "/",
        "ñ",
        "🙂",
        "\n",
        "0",
        "9",
        "K",
        "[PE_DNI_1]",
        "[",
    ];
    let d = Detector::new();
    for _ in 0..2000 {
        let len = (next() % 12) as usize;
        let text: String = (0..len)
            .map(|_| pieces[(next() % pieces.len() as u64) as usize])
            .collect();
        let r = d.redact(&text);
        assert_eq!(r.vault.restore(&r.text), text, "{text:?}");
        for f in &r.findings {
            assert!(text.is_char_boundary(f.start) && text.is_char_boundary(f.end));
            assert_eq!(&text[f.start..f.end], f.text);
        }
    }
}

#[test]
fn texto_grande_en_tiempo_razonable() {
    let linea = "Cliente Ana con DNI 12345678 pagó S/ 120,50 al RUC 20123456786 el 28/12/2026.\n";
    let texto = linea.repeat(10_000); // unos 800 KB
    let inicio = std::time::Instant::now();
    let r = Detector::new().redact(&texto);
    let tiempo = inicio.elapsed();
    assert_eq!(r.findings.len(), 20_000);
    assert_eq!(r.vault.len(), 2);
    // Límite holgado para que no falle en máquinas lentas de CI en modo debug.
    assert!(tiempo.as_secs() < 60, "tardó {tiempo:?}");
}

#[test]
fn numeros_con_espacios_no_cortan_telefonos_ni_tarjetas() {
    let d = Detector::new();
    assert_eq!(
        d.redact("Tel +51 987 654 321, DNI 45 678 912").text,
        "Tel +51 987 654 321, DNI [PE_DNI_1]"
    );
    assert!(d
        .detect("tarjeta 4111 1111 1111 1111 segun documento")
        .is_empty());
    // Un grupo corto al lado sí se permite.
    assert_eq!(
        d.redact("DNI 45 678 912 21 años").text,
        "DNI [PE_DNI_1] 21 años"
    );
}

#[test]
fn documento_con_espacios_seguido_de_otro_numero_se_oculta() {
    let d = Detector::new();
    for (t, esperado) in [
        ("DNI 45 678 912 987 654 321", "DNI [PE_DNI_1] 987 654 321"),
        ("DNI: 45 678 912 100 soles", "DNI: [PE_DNI_1] 100 soles"),
        (
            "DNI Nº 45 678 912 987 654 321",
            "DNI Nº [PE_DNI_1] 987 654 321",
        ),
        ("CPF 529 982 247 25 100 reais", "CPF [BR_CPF_1] 100 reais"),
    ] {
        assert_eq!(d.redact(t).text, esperado);
    }
}

#[test]
fn el_ordinal_no_cuenta_como_letra_pegada() {
    let d = Detector::new();
    for (t, esperado) in [
        ("DNI Nº12345678", "DNI Nº[PE_DNI_1]"),
        ("DNI Nº 12345678", "DNI Nº [PE_DNI_1]"),
        ("Documento Nº 12345678", "Documento Nº [PE_DNI_1]"),
        ("Documento Nº12345678", "Documento Nº[PE_DNI_1]"),
        ("RUC Nº20123456786", "RUC Nº[PE_RUC_1]"),
    ] {
        assert_eq!(d.redact(t).text, esperado);
    }
}

#[test]
fn frases_inequivocas_sirven_para_colombia_y_argentina() {
    use latam_pii::Country;
    let co = Detector::builder().countries([Country::CO]).build();
    let ar = Detector::builder().countries([Country::AR]).build();
    for (d, t, esperado) in [
        (
            &co,
            "Documento de identidad: 1234567890",
            "Documento de identidad: [CO_CC_1]",
        ),
        (
            &co,
            "Nº de documento: 80.123.456",
            "Nº de documento: [CO_CC_1]",
        ),
        (
            &ar,
            "Nro. de documento: 30123456",
            "Nro. de documento: [AR_DNI_1]",
        ),
        (
            &ar,
            "Nro. de documento: 30 123 456 100 pesos",
            "Nro. de documento: [AR_DNI_1] 100 pesos",
        ),
    ] {
        assert_eq!(d.redact(t).text, esperado);
    }
    // «documento» a secas no alcanza, ni la frase si hay otra palabra en medio.
    for t in [
        "Documento: 30.123.456",
        "documento 1234567890",
        "Nro. de documento factura 1234567890",
    ] {
        assert!(co.detect(t).is_empty(), "{t}");
        assert!(ar.detect(t).is_empty(), "{t}");
    }
    // Con todos los países, 8 dígitos siguen saliendo como DNI peruano.
    let r = Detector::new().redact("Documento de identidad: 12345678 y nada más");
    assert_eq!(r.text, "Documento de identidad: [PE_DNI_1] y nada más");
    let r = Detector::new().redact("Nro. de documento: 12345678");
    assert_eq!(r.text, "Nro. de documento: [PE_DNI_1]");
}

#[test]
fn numeros_separados_por_coma_barra_o_en_un_enlace() {
    let d = Detector::new();
    for (t, esperado) in [
        ("RUC 20123456786,20512345671", "RUC [PE_RUC_1],[PE_RUC_2]"),
        ("RUC 20123456786/20512345671", "RUC [PE_RUC_1]/[PE_RUC_2]"),
        ("1,20123456786,Ana,Lima", "1,[PE_RUC_1],Ana,Lima"),
        ("Ana,20123456786,25,Lima", "Ana,[PE_RUC_1],25,Lima"),
        (
            "Ana,123.456.789-09,529.982.247-25",
            "Ana,[BR_CPF_1],[BR_CPF_2]",
        ),
        (
            "https://x.pe/?dni=12345678&x=1",
            "https://x.pe/?dni=[PE_DNI_1]&x=1",
        ),
        (
            "https://x.pe/?a=1&ruc=20123456786&x=1",
            "https://x.pe/?a=1&ruc=[PE_RUC_1]&x=1",
        ),
        (
            "https://x.pe/ruc/20123456786/ver",
            "https://x.pe/ruc/[PE_RUC_1]/ver",
        ),
    ] {
        let r = d.redact(t);
        assert_eq!(r.text, esperado);
        assert_eq!(r.vault.restore(&r.text), t);
    }
    // Cantidades y coordenadas: la coma es parte del número.
    for t in [
        "Total del DNI: 12345678,50 soles",
        "Total S/ 20123456786,50",
        "cédula, ubicación -12,0463731",
        "Monto 1,234,567.89 y 80,123,456",
    ] {
        assert!(d.detect(t).is_empty(), "{t}");
    }
}
