"""Calculadora de balance de Tom Nook (propia, con la fórmula de empuje conocida de Smash Ultimate).

Lee los golpes directamente de los scripts de Rust (`acmd/*.rs`), así que la tabla siempre coincide con el
código. Para cada golpe calcula el empuje y el porcentaje del rival al que lo saca de la pantalla
(sin DI, sin rabia, rival de peso 100) desde el centro de Final Destination y desde el borde.

Uso:  python -I balance.py <carpeta src/tomnook> [json_salida]
Es una estimación para comparar golpes entre sí, no una medición del juego.
"""
import json
import math
import re
import sys

SRC = sys.argv[1] if len(sys.argv) > 1 and __name__ == "__main__" else ""
OUT = sys.argv[2] if len(sys.argv) > 2 and __name__ == "__main__" else None

# ---- física ----------------------------------------------------------------------------------------
BLAST_X = 224.0      # Final Destination: lados
BLAST_TOP = 192.0    # arriba (medido desde el piso)
LEDGE_X = 68.0       # un poco adentro del borde del escenario
GRAV = 0.095         # gravedad típica del rival
FALL_MAX = 1.6


def knockback(p, dmg, kbg, bkb, fkb=0, weight=100.0):
    """Empuje de la fórmula conocida (con daño ya sumado: p es el porcentaje DESPUÉS del golpe)."""
    if fkb > 0:
        return float(fkb)
    return ((p / 10.0 + p * dmg / 20.0) * (200.0 / (weight + 100.0)) * 1.4 + 18.0) * (kbg / 100.0) + bkb


def launch_angle(angle, kb):
    if angle == 361:
        return 0.0 if kb < 32 else 38.0
    return float(angle)


def exits(kb, angle, x0):
    """¿Sale de la pantalla antes de que el empuje se acabe? Devuelve 'x', 'arriba' o None."""
    if kb <= 0:
        return None
    th = math.radians(launch_angle(angle, kb))
    spd = kb * 0.03
    x, y, vyc = x0, 0.0, 0.0
    sx = 1.0
    while spd > 0:
        vx = spd * math.cos(th) * sx
        vy = spd * math.sin(th)
        vyc = max(vyc - GRAV, -FALL_MAX)
        x += vx
        y += vy + vyc
        if abs(x) > BLAST_X:
            return "x"
        if y > BLAST_TOP:
            return "arriba"
        if y < -140.0:
            return "abajo"
        spd -= 0.051
    return None


def ko_percent(dmg, angle, kbg, bkb, fkb=0, x0=0.0):
    """Primer porcentaje (de 0 a 400) en que el golpe saca al rival de la pantalla; None si no llega."""
    for p in range(0, 401):
        kb = knockback(p + dmg, dmg, kbg, bkb, fkb)
        if exits(kb, angle, x0):
            return p
    return None


# ---- lectura del código ----------------------------------------------------------------------------
NUM = r"(-?\d+(?:\.\d+)?)"
HIT = re.compile(
    r"Hit::new\(\s*(\d+),\s*\"(\w+)\",\s*" + NUM + r",\s*(\d+),\s*(\d+),\s*(\d+),\s*" + NUM + r",([^)]*)\)([^;]*);"
)


def load(path):
    return open(f"{SRC}/{path}", encoding="utf-8").read()


def hits_of(text):
    """Cada golpe con números literales, con el nombre de la función y el último frame visto antes."""
    out = []
    for m in re.finditer(r'unsafe extern "C" fn (tomnook_\w+)\(', text):
        out.append((m.start(), m.group(1)))
    out.append((len(text), None))
    res = []
    for (s, name), (e, _) in zip(out, out[1:]):
        body = text[s:e]
        for h in HIT.finditer(body):
            before = body[: h.start()]
            fr = re.findall(r"frame\(a\.lua_state_agent,\s*(\d+(?:\.\d+)?)\)", before)
            chain = h.group(9)
            fkb = re.search(r"\.fkb\((\d+)\)", chain)
            res.append(
                dict(
                    fn=name,
                    id=int(h.group(1)),
                    bone=h.group(2),
                    dmg=float(h.group(3)),
                    angle=int(h.group(4)),
                    kbg=int(h.group(5)),
                    bkb=int(h.group(6)),
                    size=float(h.group(7)),
                    frame=float(fr[-1]) if fr else None,
                    fkb=int(fkb.group(1)) if fkb else 0,
                )
            )
    return res


def consts_throws(text):
    d = {}
    for m in re.finditer(r"const (\w+): Throw = Throw \{ dmg: " + NUM + r", angle: (\d+), kbg: (\d+), bkb: (\d+) \};", text):
        d[m.group(1)] = dict(dmg=float(m.group(2)), angle=int(m.group(3)), kbg=int(m.group(4)), bkb=int(m.group(5)))
    for m in re.finditer(r"const (\w+): f32 = " + NUM + r";", text):
        d[m.group(1)] = float(m.group(2))
    return d


def main():
    rows = []
    for f in ("ground.rs", "smashes.rs", "aerials.rs", "grabs.rs", "specials.rs"):
        for h in hits_of(load(f"acmd/{f}")):
            h["file"] = f
            rows.append(h)
    th = consts_throws(load("acmd/grabs.rs"))
    sp = consts_throws(load("acmd/specials.rs"))
    print("lanzamientos:", {k: v for k, v in th.items() if isinstance(v, dict)})
    print("constantes de specials:", sp)

    def line(name, dmg, angle, kbg, bkb, fkb=0, frame=None):
        c = ko_percent(dmg, angle, kbg, bkb, fkb, 0.0)
        e = ko_percent(dmg, angle, kbg, bkb, fkb, LEDGE_X)
        kb0 = knockback(dmg, dmg, kbg, bkb, fkb)
        kb100 = knockback(100 + dmg, dmg, kbg, bkb, fkb)
        return dict(name=name, dmg=dmg, angle=angle, kbg=kbg, bkb=bkb, fkb=fkb, frame=frame,
                    kb0=round(kb0, 1), kb100=round(kb100, 1), ko_center=c, ko_ledge=e)

    table = []
    for h in rows:
        table.append(line(f"{h['fn']}#{h['id']}", h["dmg"], h["angle"], h["kbg"], h["bkb"], h["fkb"], h["frame"]))
    for k, t in th.items():
        if isinstance(t, dict):
            table.append(line(f"throw:{k}", t["dmg"], t["angle"], t["kbg"], t["bkb"]))
    table.append(line("especial lateral aire: golpe abajo", sp.get("SLAM_DMG", 9.0), 270, 70, 45))
    print(f"{'golpe':34} {'dmg':>5} {'ang':>4} {'kbg':>4} {'bkb':>4} {'fkb':>4} {'f':>5} {'kb0':>6} {'kb100':>6} {'KO centro':>10} {'KO borde':>9}")
    for t in table:
        print(f"{t['name']:34} {t['dmg']:5.1f} {t['angle']:4d} {t['kbg']:4d} {t['bkb']:4d} {t['fkb']:4d} {str(t['frame']):>5} {t['kb0']:6.1f} {t['kb100']:6.1f} {str(t['ko_center']):>10} {str(t['ko_ledge']):>9}")
    if OUT:
        json.dump(table, open(OUT, "w"), indent=1)


if __name__ == "__main__":
    main()
