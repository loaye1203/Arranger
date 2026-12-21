"""Build a Windows release ZIP using public samples and notices from a verified earlier ZIP."""
import argparse
import io
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import tempfile
import zipfile

from agent_interface import INTERFACE_FILES, copy_interface, verify_interface


ROOT = Path(__file__).resolve().parents[1]
EXECUTABLES = ("arranger.exe", "arranger-headless.exe")
PUBLIC_FILES = {
    "LICENSE", "NOTICE", "README.md", "START-ARRANGER.cmd",
    "docs/skia-native-notices.json", "docs/third-party-windows.json",
    "samples/geometry.pdf", "samples/typography.pdf", "samples/vector-study.arranger",
}
LICENSE_PREFIX = "docs/third-party-licenses/"


def public_payload(template):
    with zipfile.ZipFile(template) as archive:
        payload = {}
        for entry in archive.infolist():
            path = PurePosixPath(entry.filename)
            if entry.is_dir() or not path.parts or path.parts[0] != "Arranger":
                continue
            name = path.relative_to("Arranger").as_posix()
            if name in PUBLIC_FILES or name.startswith(LICENSE_PREFIX):
                if ".." in path.parts or name in payload:
                    raise ValueError(f"Invalid or duplicate ZIP member: {entry.filename}")
                payload[name] = archive.read(entry)
    if PUBLIC_FILES - payload.keys() or not any(n.startswith(LICENSE_PREFIX) for n in payload):
        raise ValueError("Template lacks the public Windows launcher, samples or license files")
    return payload


def build(template, runtime, output):
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    version = re.search(r'^version = "([0-9.]+)"$', cargo, re.M).group(1)
    output = output / f"Arranger-v{version}-windows-x64.zip"
    if output.exists():
        raise FileExistsError(output)
    payload = public_payload(template)
    payload["LICENSE"] = (ROOT / "LICENSE").read_bytes()
    payload["NOTICE"] = (ROOT / "NOTICE").read_bytes()
    manifest = "docs/third-party-windows.json"
    payload[manifest] = (ROOT / manifest).read_bytes()
    for package in json.loads(payload[manifest])["packages"]:
        for path in package["files"]:
            name = "docs/" + path
            payload[name] = (ROOT / name).read_bytes()
    with tempfile.TemporaryDirectory() as temporary:
        stage = Path(temporary)
        copy_interface(ROOT / "docs", stage)
        binaries = [runtime / name for name in EXECUTABLES]
        verify_interface(stage, *binaries)
        for binary in binaries:
            info = subprocess.check_output([str(binary), "--version"], text=True, timeout=30)
            if info.strip() != f"Arranger {version}":
                raise ValueError(f"{binary.name} reports {info.strip()}, expected Arranger {version}")
            payload[binary.name] = binary.read_bytes()
        for name in INTERFACE_FILES:
            payload[name] = (stage / name).read_bytes()
    readme = payload["README.md"].decode("utf-8")
    readme = re.sub(r"^# Arranger(?: [0-9.]+)? · Windows x64 便携版",
                    f"# Arranger {version} · Windows x64 便携版", readme, count=1)
    if "AGENT_INTERFACE_MANUAL.md" not in readme:
        readme += (
            "\n## Agent 操作接口\n\n"
            "- [功能与接口手册](AGENT_INTERFACE_MANUAL.md) 包含后端命令及界面没有按钮的能力。\n"
            "- [JSON Schema](api-v1.schema.json) 与两个 EXE 内嵌的接口清单一致。\n"
            '- 在 PowerShell 运行 `.\\arranger-headless.exe describe`.\n'
        )
    payload["README.md"] = readme.encode("utf-8")
    result = io.BytesIO()
    with zipfile.ZipFile(result, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for name, data in sorted(payload.items()):
            archive.writestr(f"Arranger/{name}", data)
    output.parent.mkdir(parents=True, exist_ok=True)
    with output.open("xb") as archive:
        archive.write(result.getbuffer())
    print(output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--template", required=True, type=Path, help="Verified public Arranger Windows ZIP")
    parser.add_argument("--runtime-dir", required=True, type=Path, help="Both newly built EXEs")
    parser.add_argument("--output", required=True, type=Path, help="Destination directory")
    args = parser.parse_args()
    build(args.template.resolve(), args.runtime_dir.resolve(), args.output.resolve())
