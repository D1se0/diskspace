#!/usr/bin/env python3
"""Reúne las licencias de todo lo que va dentro de Diskspace.
Uso: python3 -I scripts/licencias.py [--comprobar]"""
import json, pathlib, subprocess, sys

raiz = pathlib.Path(__file__).resolve().parent.parent
salida = raiz / "LICENCIAS-TERCEROS.txt"
PREFIJOS = ("licen", "copying", "notice", "unlicense", "copyright")

def textos(carpeta):
    v = []
    for d in (carpeta, *(x for x in (carpeta / "LICENSES", carpeta / "licenses") if x.is_dir())):
        for f in sorted(d.iterdir()):
            if f.is_file() and (d != carpeta or f.name.lower().startswith(PREFIJOS)) and f.stat().st_size < 200_000:
                v.append("\n".join(l.rstrip() for l in f.read_text("utf-8", "replace").replace("\r\n", "\n").strip().split("\n")))
    return v

m = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked"], cwd=raiz, check=True, capture_output=True).stdout)
paquetes = {p["id"]: p for p in m["packages"]}
nodos = {n["id"]: n for n in m["resolve"]["nodes"]}
# Solo lo que acaba en los programas: ni pruebas ni herramientas de compilación.
pendientes = [i for i, p in paquetes.items() if p["name"] in ("diskspace-desktop", "diskspace-cli")]
vistos = set(pendientes)
while pendientes:
    for d in nodos[pendientes.pop()]["deps"]:
        if d["pkg"] not in vistos and any(k["kind"] is None for k in d["dep_kinds"]):
            vistos.add(d["pkg"]); pendientes.append(d["pkg"])
lista = []
for i in vistos:
    p = paquetes[i]
    if p["source"]:
        lista.append((p["name"], p["version"], p["license"] or "ver el texto", ", ".join(p["authors"]), textos(pathlib.Path(p["manifest_path"]).parent)))
nm = raiz / "apps/desktop/node_modules"
for n in json.loads((raiz / "apps/desktop/package.json").read_text())["dependencies"]:
    p = json.loads((nm / n / "package.json").read_text())
    lista.append((p["name"], p["version"], p.get("license", "ver el texto"), "", textos(nm / n)))
lista.sort(key=lambda x: (x[0].lower(), x[1]))

porTexto = {}
sin = []
for n, v, l, a, t in lista:
    if not t: sin.append(f"{n} {v} — {l}" + (f" — {a}" if a else ""))
    for x in t: porTexto.setdefault(x, []).append(f"{n} {v}")
raya = "=" * 78
r = ["LICENCIAS DE TERCEROS", "", "Diskspace incluye este software y estas tipografías. Gracias a quienes los hacen.", ""]
r += [f"{n} {v} — {l}" for n, v, l, _, _ in lista]
if sin:
    r += ["", raya, "Publicados sin texto de licencia propio. Se usan según la licencia que declaran;", "los textos comunes de MIT y Apache-2.0 están más abajo.", raya, "", *sin]
for x, quien in sorted(porTexto.items(), key=lambda k: (-len(k[1]), k[1])):
    r += ["", raya, ", ".join(quien), raya, "", x]
nuevo = "\n".join(r) + "\n"
if "--comprobar" in sys.argv:
    if not salida.exists() or salida.read_text("utf-8") != nuevo:
        sys.exit("LICENCIAS-TERCEROS.txt no está al día: ejecuta scripts/licencias.py")
else:
    salida.write_text(nuevo, "utf-8")
print(f"{len(lista)} componentes, {len(sin)} sin texto propio, {len(nuevo) // 1000} kB")
