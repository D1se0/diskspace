#!/usr/bin/env bash
# Ejecuta aquí los pasos de un trabajo de GitHub Actions, leídos de su propio archivo,
# sobre una copia limpia de lo que se va a subir. Sirve para no descubrir los fallos en GitHub.
# Uso: scripts/ensayar-ci.sh <flujo> <trabajo> [etiqueta]     p. ej.: ci calidad · web construir · publicar comprobar v0.1.0
# Con PASOS='expresión' solo ejecuta los que encajen.
# Los pasos `uses:` no se ejecutan. Incluye los cambios sin confirmar; los archivos nuevos, tras `git add`.
set -euo pipefail
raiz="$(cd "$(dirname "$0")/.." && pwd)"; flujo="$raiz/.github/workflows/$1.yml"
[ -f "$flujo" ] || { echo "No existe $flujo" >&2; exit 2; }
docker image inspect diskspace-build >/dev/null 2>&1 || docker build -t diskspace-build "$raiz/docker"
docker build -q -t diskspace-ensayo -f "$raiz/docker/Dockerfile.ensayo" "$raiz/docker" >/dev/null
# La misma ruta dentro y fuera: los pasos lanzan sus propios contenedores.
# Los temporales, en /tmp como en GitHub: Diskspace protege /var.
e="$(mktemp -d /var/tmp/ensayo.XXXXXX)"; t="$(mktemp -d /tmp/ensayo.XXXXXX)"; chmod 1777 "$t"
trap 'docker run --rm -v "$e:/e" -v "$t:/t" diskspace-ensayo find /e /t -mindepth 1 -delete; rmdir "$e" "$t"' EXIT
git clone -q "$raiz" "$e/diskspace"
git -C "$raiz" diff --binary HEAD | (cd "$e/diskspace" && git apply --allow-empty --index -)
git -C "$e/diskspace" -c user.name=ensayo -c user.email=ensayo@localhost commit -q --allow-empty -m ensayo
cat > "$e/pasos.py" <<'P'
import os, re, subprocess, sys, time, yaml
flujo, trabajo, etiqueta = sys.argv[1:4]
d = yaml.safe_load(open(flujo)); t = d["jobs"][trabajo]
env = {**os.environ, "GITHUB_REF_NAME": etiqueta, "GITHUB_REPOSITORY": "D1se0/diskspace", "RUNNER_TEMP": os.environ["TMPDIR"]}
limpia = lambda s: re.sub(r"\$\{\{.*?\}\}", "", str(s))
env |= {k: limpia(v) for k, v in {**d.get("env", {}), **t.get("env", {})}.items()}
base = t.get("defaults", {}).get("run", {}).get("working-directory", ".")
mal = 0
for p in t["steps"]:
    if "run" not in p or "runner.os" in str(p.get("if", "")): continue
    if not re.search(os.environ.get("PASOS", ""), p.get("name", "") + p["run"]): continue
    n = p.get("name") or p["run"].splitlines()[0]; i = time.time()
    r = subprocess.run(["bash", "-e", "-o", "pipefail", "-c", p["run"]], cwd=p.get("working-directory", base), env=env | {k: limpia(v) for k, v in p.get("env", {}).items()}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    print(f'{"bien " if r.returncode == 0 else "FALLA"} {time.time()-i:4.0f} s  {n}', flush=True)
    if r.returncode: mal += 1; print("\n".join("      " + l for l in ([x for x in r.stdout.splitlines()[:-40] if re.search('FALLA|error|FAILED', x)] + r.stdout.splitlines()[-40:])), flush=True)
sys.exit(bool(mal))
P
docker run --rm -v "$e:$e" -v "$t:$t" -v "$flujo:/flujo.yml:ro" -v /var/run/docker.sock:/var/run/docker.sock \
  -e TMPDIR="$t" -e CARGO_BUILD_JOBS="${TAREAS:-4}" -e CARGO_INCREMENTAL=0 -e PASOS="${PASOS:-}" -w "$e/diskspace" diskspace-ensayo bash -c \
  'chown -R runner "$1"; # Como en GitHub: `target/` dentro del proyecto, con ruta relativa.
  unset CARGO_TARGET_DIR XWIN_CACHE_DIR; export HOME=/home/runner USER=runner
  exec setpriv --reuid 1001 --regid 1001 --groups "1001,$(stat -c %g /var/run/docker.sock)" python3 "$1/pasos.py" /flujo.yml "$2" "$3"' _ "$e" "$2" "${3:-}"
