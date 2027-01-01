"""Junta as licenças das bibliotecas que entram no APK. Uso, na pasta do projeto: python android/licencas.py"""
import json
import re
import subprocess
from pathlib import Path

ALVO = "aarch64-linux-android"
DESTINO = Path("android/assets/licencas-de-terceiros.txt")


def rodar(*args):
    return subprocess.run(args, check=True, capture_output=True, text=True, encoding="utf-8").stdout


usados = set(re.findall(r"^(\S+) v(\S+)", rodar("cargo", "tree", "-e", "normal", "--target", ALVO, "--prefix", "none"), re.M))
pacotes = json.loads(rodar("cargo", "metadata", "--format-version", "1", "--filter-platform", ALVO))["packages"]
textos, sem_arquivo = {}, []
for p in sorted(pacotes, key=lambda p: p["name"]):
    if (p["name"], p["version"]) not in usados or p["name"] == "tem-em-casa":
        continue
    nome = f'{p["name"]} {p["version"]} ({p["license"]})'
    pasta = Path(p["manifest_path"]).parent
    arquivos = [a for a in sorted(pasta.rglob("*")) if a.is_file() and re.match(r"(licen[cs]e|copying|notice|copyright|unlicense)", a.name, re.I)
                and a.suffix.lower() not in {".rs", ".toml", ".json"}]
    # Do Slint, usamos a licença gratuita, e não a GPL nem a paga.
    arquivos = [a for a in arquivos if "Slint-Software" not in a.name]
    for a in arquivos:
        texto = a.read_text(encoding="utf-8", errors="replace").strip()
        textos.setdefault(" ".join(texto.split()), (texto, []))[1].append(nome)
    if not arquivos:
        sem_arquivo.append(f'{nome} {p["repository"] or ""}')
partes = ["O Tem em Casa usa os componentes abaixo. Cada um segue a própria licença."]
partes.append("Fonte Jost\n\n" + Path("ui/fontes/OFL.txt").read_text(encoding="utf-8").strip())
partes += ["\n".join(sorted(set(nomes))) + "\n\n" + texto for texto, nomes in textos.values()]
partes.append("Componentes que não trazem o texto da licença no pacote:\n\n" + "\n".join(sem_arquivo))
DESTINO.write_text(f"\n\n{'=' * 78}\n\n".join(partes) + "\n", encoding="utf-8", newline="\n")
