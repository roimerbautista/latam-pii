"""Genera casos de prueba con python-stdnum, una implementación independiente.

Uso: python3 -m pip install python-stdnum==2.2 && python3 scripts/gen_fixtures.py

Cada línea del archivo de salida es `numero,esperado` (1 válido, 0 inválido).
Los números son aleatorios (semilla fija) y no corresponden a personas reales
conocidas; se usan solo para comparar el algoritmo de dígito verificador.
"""

import random
from pathlib import Path

from stdnum.ar import cuit
from stdnum.br import cnpj, cpf
from stdnum.cl import rut
from stdnum.co import nit
from stdnum.ec import ci as ec_ci_mod
from stdnum.ec import ruc as ec_ruc_mod
from stdnum.mx import curp, rfc
from stdnum.pe import cui, ruc
from stdnum.uy import rut as uy_rut_mod
from stdnum.ve import rif

OUT = Path(__file__).resolve().parent.parent / "crates/latam-pii/tests/fixtures"
rng = random.Random(20261228)


def digits(n):
    return "".join(rng.choice("0123456789") for _ in range(n))


def write(name, rows):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / name).write_text("".join(f"{n},{int(v)}\n" for n, v in rows))


def pe_ruc():
    rows = []
    for _ in range(500):
        n = rng.choice(["10", "15", "17", "20"]) + digits(9)
        rows.append((n, ruc.is_valid(n)))
        body = n[:10]
        good = body + ruc.calc_check_digit(body)
        rows.append((good, ruc.is_valid(good)))
    for _ in range(50):
        n = rng.choice(["11", "12", "30", "99"]) + digits(9)
        rows.append((n, ruc.is_valid(n)))
    write("pe_ruc.csv", rows)


def pe_dni():
    rows = []
    for _ in range(500):
        body = digits(8)
        num, letter = cui.calc_check_digits(body)
        rows.append((body + num, True))
        rows.append((body + letter, True))
        wrong = rng.choice([c for c in "0123456789ABCDEFGHIJK" if c not in (num, letter)])
        rows.append((body + wrong, cui.is_valid(body + wrong)))
    write("pe_dni.csv", rows)


def br_cpf():
    rows = []
    for _ in range(500):
        n = digits(11)
        rows.append((n, cpf.is_valid(n)))
        body = digits(9)
        rows.append((body + cpf._calc_check_digits(body), True))
    write("br_cpf.csv", rows)


def br_cnpj():
    rows = []
    alnum = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"
    for _ in range(500):
        n = digits(14)
        rows.append((n, cnpj.is_valid(n)))
        body = digits(12)
        rows.append((body + cnpj.calc_check_digits(body), True))
        # CNPJ alfanumérico (desde julio de 2026).
        body = "".join(rng.choice(alnum) for _ in range(12))
        good = body + cnpj.calc_check_digits(body)
        rows.append((good, cnpj.is_valid(good)))
        bad = good[:-1] + str((int(good[-1]) + 1) % 10)
        rows.append((bad, cnpj.is_valid(bad)))
    write("br_cnpj.csv", rows)


LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
CONSONANTS = "BCDFGHJKLMNPQRSTVWXYZ"
STATES = sorted(curp._valid_states)


def date6():
    return f"{rng.randint(0, 99):02d}{rng.randint(1, 12):02d}{rng.randint(1, 28):02d}"


def mx_curp():
    rows = []
    while len(rows) < 1000:
        start = "".join(rng.choice(LETTERS) for _ in range(4))
        if start in curp._name_blacklist:
            continue
        body = (
            start
            + date6()
            + rng.choice("HM")
            + rng.choice(STATES)
            + "".join(rng.choice(CONSONANTS) for _ in range(3))
            + rng.choice("0123456789ABCDEFGHIJ")
        )
        good = body + curp.calc_check_digit(body)
        bad = body + str((int(good[-1]) + rng.randint(1, 9)) % 10)
        rows.append((good, curp.is_valid(good)))
        rows.append((bad, curp.is_valid(bad)))
    write("mx_curp.csv", rows)


def mx_rfc():
    rows = []
    alnum = "123456789ABCDEFGHIJKLMNPQRSTUVWXYZ"
    while len(rows) < 1000:
        letters = rng.choice([3, 4])
        start = "".join(rng.choice(LETTERS) for _ in range(letters))
        if letters == 4 and start in rfc._name_blacklist:
            continue
        body = start + date6() + rng.choice(alnum) + rng.choice(alnum)
        good = body + rfc.calc_check_digit(body)
        if not good[-1].isalnum():
            continue
        bad_char = rng.choice([c for c in "0123456789A" if c != good[-1]])
        bad = body + bad_char
        rows.append((good, rfc.is_valid(good, validate_check_digits=True)))
        rows.append((bad, rfc.is_valid(bad, validate_check_digits=True)))
    write("mx_rfc.csv", rows)


def co_nit():
    rows = []
    for _ in range(500):
        body = digits(rng.choice([8, 9, 10]))
        good = body + nit.calc_check_digit(body)
        rows.append((good, nit.is_valid(good)))
        n = digits(len(good))
        rows.append((n, nit.is_valid(n)))
    write("co_nit.csv", rows)


def ar_cuit():
    rows = []
    prefixes = ["20", "23", "24", "27", "30", "33", "34", "50", "51", "55"]
    for _ in range(500):
        body = rng.choice(prefixes) + digits(8)
        good = body + cuit.calc_check_digit(body)
        rows.append((good, cuit.is_valid(good)))
        n = rng.choice(prefixes + ["11", "99"]) + digits(9)
        rows.append((n, cuit.is_valid(n)))
    write("ar_cuit.csv", rows)


def cl_rut():
    rows = []
    for _ in range(500):
        body = str(rng.randint(1_000_000, 29_999_999))
        good = body + rut.calc_check_digit(body)
        rows.append((good, rut.is_valid(good)))
        bad = body + rng.choice([c for c in "0123456789K" if c != good[-1]])
        rows.append((bad, rut.is_valid(bad)))
    write("cl_rut.csv", rows)


def _ec_complete(prefix, valid):
    """Busca el último dígito que hace válido el número (o None)."""
    for d in "0123456789":
        if valid(prefix + d):
            return prefix + d
    return None


def ec():
    ci_rows, ruc_rows = [], []
    while len(ci_rows) < 1000:
        prov = f"{rng.choice(list(range(1, 25)) + [30]):02d}"
        body = prov + str(rng.randint(0, 5)) + digits(6)
        good = _ec_complete(body, ec_ci_mod.is_valid)
        if not good:
            continue
        ci_rows.append((good, True))
        n = digits(10)
        ci_rows.append((n, ec_ci_mod.is_valid(n)))
        # RUC de persona natural, entidad pública y sociedad.
        natural = good + "001"
        ruc_rows.append((natural, ec_ruc_mod.is_valid(natural)))
        pub = _ec_complete(prov + "6" + digits(5), lambda x: ec_ruc_mod.is_valid(x + "0001"))
        if pub:
            ruc_rows.append((pub + "0001", ec_ruc_mod.is_valid(pub + "0001")))
        jur = _ec_complete(prov + "9" + digits(6), lambda x: ec_ruc_mod.is_valid(x + "001"))
        if jur:
            ruc_rows.append((jur + "001", ec_ruc_mod.is_valid(jur + "001")))
        n = digits(13)
        ruc_rows.append((n, ec_ruc_mod.is_valid(n)))
    write("ec_ci.csv", ci_rows)
    write("ec_ruc.csv", ruc_rows)


def ve_rif():
    rows = []
    for _ in range(500):
        body = rng.choice("VEJPG") + digits(8)
        good = body + rif.calc_check_digit(body + "0")
        rows.append((good, rif.is_valid(good)))
        n = rng.choice("VEJPGX") + digits(9)
        rows.append((n, rif.is_valid(n)))
    write("ve_rif.csv", rows)


def uy_rut():
    rows = []
    for _ in range(500):
        dept = f"{rng.randint(1, 22):02d}"
        seq = digits(6)
        if seq == "000000":
            seq = "000001"
        body = dept + seq + "001"
        check = uy_rut_mod.calc_check_digit(body)
        if len(check) == 1:
            good = body + check
            rows.append((good, uy_rut_mod.is_valid(good)))
            bad = body + rng.choice([c for c in "0123456789" if c != check])
            rows.append((bad, uy_rut_mod.is_valid(bad)))
        else:
            # Resto 10: ningún dígito hace válido este cuerpo.
            bad = body + digits(1)
            rows.append((bad, uy_rut_mod.is_valid(bad)))
    for _ in range(50):
        # Prefijo fuera de 01..22, secuencia 000000 o bloque distinto de 001.
        bad_dept = rng.choice(["00", "23", "99"]) + digits(6) + "001" + digits(1)
        rows.append((bad_dept, uy_rut_mod.is_valid(bad_dept)))
        bad_seq = f"{rng.randint(1, 22):02d}000000001" + digits(1)
        rows.append((bad_seq, uy_rut_mod.is_valid(bad_seq)))
        bad_blk = f"{rng.randint(1, 22):02d}" + digits(6) + rng.choice(["000", "002", "100"]) + digits(1)
        rows.append((bad_blk, uy_rut_mod.is_valid(bad_blk)))
    write("uy_rut.csv", rows)


if __name__ == "__main__":
    pe_ruc()
    pe_dni()
    br_cpf()
    br_cnpj()
    mx_curp()
    mx_rfc()
    co_nit()
    ar_cuit()
    cl_rut()
    ec()
    ve_rif()
    uy_rut()
