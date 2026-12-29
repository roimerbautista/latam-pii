"""Pruebas del paquete de Python. Todos los números son inventados."""

import pytest

import latam_pii


def test_ocultar_y_restaurar():
    original = "Cliente con DNI 12345678, RUC 20123456786."
    r = latam_pii.Detector().redact(original)
    assert r.text == "Cliente con DNI [PE_DNI_1], RUC [PE_RUC_1]."
    assert r.vault.restore(r.text) == original
    assert len(r.vault) == 2


def test_posiciones_en_caracteres_con_tildes():
    texto = "Señor Núñez, su DNI es 12345678."
    f = latam_pii.detect(texto)[0]
    assert texto[f.start : f.end] == "12345678"
    assert f.kind == "PE_DNI"
    assert f.country == "PE"


def test_filtros_y_confianza():
    d = latam_pii.Detector(countries=["pe"], kinds=["PE_RUC"])
    assert d.kinds() == ["PE_RUC"]
    assert [f.kind for f in d.detect("DNI 12345678 y RUC 20123456786")] == ["PE_RUC"]
    estricto = latam_pii.Detector(min_confidence=0.9)
    assert estricto.detect("DNI 12345678") == []


def test_estilos():
    assert latam_pii.redact("RUC 20123456786", style="label").text == "RUC [PE_RUC]"
    assert latam_pii.redact("RUC 20123456786", style="mask").text == "RUC ***********"
    with pytest.raises(ValueError):
        latam_pii.redact("x", style="otro")


def test_vault_json_ida_y_vuelta():
    r = latam_pii.redact("CPF 123.456.789-09")
    v = latam_pii.Vault.from_json(r.vault.to_json())
    assert v.restore("[BR_CPF_1]") == "123.456.789-09"
    assert "123" not in repr(v)


def test_errores_claros():
    with pytest.raises(ValueError, match="país no soportado"):
        latam_pii.Detector(countries=["XX"])
    with pytest.raises(ValueError, match="vault inválido"):
        latam_pii.Vault.from_json("{")


def test_to_dict():
    d = latam_pii.detect("RUC 20123456786")[0].to_dict()
    assert d["kind"] == "PE_RUC" and d["checksum_valid"] is True


def test_paises():
    assert set(latam_pii.countries()) == {"PE", "MX", "CO", "AR", "CL", "EC", "VE", "BR", "UY"}


def test_ejemplos_de_la_documentacion():
    import doctest

    assert doctest.testmod(latam_pii).failed == 0


def test_validar_un_numero():
    assert latam_pii.is_valid("PE_RUC", "20123456786")
    assert not latam_pii.is_valid("pe_ruc", "20123456787")
    assert latam_pii.is_valid("BR_CPF", "123.456.789-09")
    with pytest.raises(ValueError, match="tipo no soportado"):
        latam_pii.is_valid("XX", "1")


def test_restaurar_tolerante_y_desconocidos():
    r = latam_pii.redact("DNI 12345678")
    assert r.vault.restore("[ pe_dni_1 ]") == "12345678"
    assert r.vault.unknown_placeholders("[PE_DNI_1] [PE_DNI_5]") == ["[PE_DNI_5]"]
