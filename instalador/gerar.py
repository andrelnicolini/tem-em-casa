"""Gera o instalador do Windows.

Uso, na pasta do projeto e depois de `cargo build --release`:
    python instalador/gerar.py <pasta do WiX 3.14> <tem-em-casa.exe> <saida.msi>
"""
import json
import re
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

ALVO = "x86_64-pc-windows-msvc"


def rodar(*args):
    return subprocess.run(args, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def rtf(texto):
    corpo = "".join(
        "\\" + c if c in "\\{}" else "\\par\n" if c == "\n" else c if ord(c) < 128 else f"\\u{ord(c)}?" for c in texto
    )
    return "{\\rtf1\\ansi\\deff0{\\fonttbl{\\f0 Segoe UI;}}\\fs20 " + corpo + "}"


def ico(png):
    largura, altura = struct.unpack(">II", png[16:24])
    return struct.pack("<HHHBBBBHHII", 0, 1, 1, largura % 256, altura % 256, 0, 0, 1, 24, len(png), 22) + png


def terceiros(pacotes):
    """Licenças de tudo o que entra no programa, sem repetir textos iguais."""
    usados = set(re.findall(r"^(\S+) v(\S+)", rodar("cargo", "tree", "-e", "normal", "--target", ALVO, "--prefix", "none"), re.M))
    textos, sem_arquivo = {}, []
    for p in sorted(pacotes, key=lambda p: p["name"]):
        if (p["name"], p["version"]) not in usados or p["name"] == "tem-em-casa":
            continue
        nome = f'{p["name"]} {p["version"]} ({p["license"]})'
        pasta = Path(p["manifest_path"]).parent
        arquivos = [a for a in pasta.rglob("*") if a.is_file() and re.match(r"(licen[cs]e|copying|notice|copyright|unlicense)", a.name, re.I)
                    and a.suffix.lower() not in {".rs", ".toml", ".json"}]
        # Do Slint, usamos a licença gratuita, e não a GPL nem a paga.
        arquivos = [a for a in arquivos if "Slint-Software" not in a.name]
        for a in arquivos:
            texto = a.read_text(encoding="utf-8", errors="replace").strip()
            textos.setdefault(" ".join(texto.split()), (texto, []))[1].append(nome)
        if not arquivos:
            sem_arquivo.append(f'{nome} {p["repository"] or ""}')
    partes = ["O Tem em Casa usa os componentes abaixo. Cada um segue a própria licença."]
    partes += ["\n".join(sorted(set(nomes))) + "\n\n" + texto for texto, nomes in textos.values()]
    partes.append("Componentes que não trazem o texto da licença no pacote:\n\n" + "\n".join(sem_arquivo))
    return f"\n\n{'=' * 78}\n\n".join(partes)


def main():
    wix, programa, destino = (Path(a).resolve() for a in sys.argv[1:4])
    pacotes = json.loads(rodar("cargo", "metadata", "--format-version", "1", "--filter-platform", ALVO))["packages"]
    app = next(p for p in pacotes if p["name"] == "tem-em-casa")
    with tempfile.TemporaryDirectory() as pasta:
        saida = Path(pasta)
        # Com BOM, o Bloco de Notas antigo também mostra os acentos.
        (saida / "terceiros.txt").write_text(terceiros(pacotes), encoding="utf-8-sig")
        (saida / "licenca.rtf").write_text(rtf(Path("LICENSE").read_text(encoding="utf-8")), encoding="ascii")
        (saida / "icone.ico").write_bytes(ico(Path("ui/icone.png").read_bytes()))
        variaveis = {"Versao": app["version"], "Site": app["repository"], "Programa": programa, "Saida": saida}
        for comando in (
            [wix / "candle.exe", "-nologo", "-arch", "x64", *(f"-d{k}={v}" for k, v in variaveis.items()),
             "-out", saida / "app.wixobj", "instalador/tem-em-casa.wxs"],
            # ICE91 só lembra que a instalação é por usuário, o que é de propósito.
            [wix / "light.exe", "-nologo", "-ext", "WixUIExtension", "-ext", "WixUtilExtension", "-cultures:pt-BR",
             "-sice:ICE91", "-spdb", "-out", destino, saida / "app.wixobj"],
        ):
            if subprocess.run([str(c) for c in comando]).returncode:
                sys.exit("O WiX não conseguiu gerar o instalador.")
    print(destino, destino.stat().st_size)


main()
