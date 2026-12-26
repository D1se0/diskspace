#!/usr/bin/env python3
"""Comprueba que cada regla cita su fuente al pie de la letra.

No forma parte del CI normal: depende de webs ajenas. Ejecútalo antes de
publicar o al cambiar una regla. Sale con error si falta alguna cita.
"""
import concurrent.futures, html, pathlib, re, sys, tomllib, urllib.request

reglas = [r for f in sorted(pathlib.Path(__file__).parent.parent.glob("rules/*.toml"))
          for r in tomllib.loads(f.read_text()).get("rule", [])]

def bajar(url):
    try:
        p = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 link-check", "Accept-Language": "en"})
        t = urllib.request.urlopen(p, timeout=30).read().decode("utf8", "replace")
        return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", t))).lower()
    except OSError as e:
        return e

urls = sorted({r["source"] for r in reglas})
with concurrent.futures.ThreadPoolExecutor(10) as p:
    paginas = dict(zip(urls, p.map(bajar, urls)))
mal = 0
for r in reglas:
    t = paginas[r["source"]]
    if isinstance(t, str) and r["quote"].lower() in t:
        continue
    motivo = "la cita no aparece" if isinstance(t, str) else str(t)
    obligatoria = r.get("verified", True)
    mal += obligatoria
    print("ERROR" if obligatoria else "aviso", r["id"], motivo, r["source"])
print(f"{len(reglas)} reglas, {len(urls)} fuentes, {mal} sin confirmar")
sys.exit(1 if mal else 0)
