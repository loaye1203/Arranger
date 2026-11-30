"""Package and verify Arranger's public agent reference files."""
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess


INTERFACE_FILES = ("AGENT_INTERFACE_MANUAL.md", "api-v1.schema.json")


def copy_interface(source, destination):
    for name in INTERFACE_FILES:
        shutil.copyfile(source / name, destination / name)


def verify_interface(directory, *executables):
    manual, schema_file = (directory / name for name in INTERFACE_FILES)
    schema = json.loads(schema_file.read_bytes())
    reference = manual.read_text(encoding="utf-8")
    for definition, heading in (("Command", "请求命令"), ("Operation", "编辑操作")):
        section = reference.partition(f"\n## {heading}\n")[2].split("\n## ", 1)[0]
        described = re.findall(r"^\| \x60([a-z_][a-z0-9_]*)\x60 \|", section, re.M)
        described = [name for name in described if name != "type"]
        declared = {entry["properties"]["type"]["const"]
                    for entry in schema["$defs"][definition]["oneOf"]}
        if len(described) != len(declared) or set(described) != declared:
            raise ValueError(f"{definition} names in {manual} differ from {schema_file}")
    for binary in executables:
        result = subprocess.run([str(binary.resolve()), "describe"], capture_output=True,
                                check=True, timeout=30)
        if json.loads(result.stdout).get("schema") != schema:
            raise ValueError(f"{binary} embeds a different schema. Rebuild it with {schema_file}.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="Directory containing both interface files")
    parser.add_argument("executables", type=Path, nargs="+")
    args = parser.parse_args()
    verify_interface(args.directory, *args.executables)
