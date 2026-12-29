"""Build a per-user Windows installer containing the launcher and its GTK runtime."""
import argparse
import os
import re
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("executable", type=Path)
parser.add_argument("gtk_prefix", type=Path)
parser.add_argument("installer", type=Path)
args = parser.parse_args()
if args.installer.suffix.lower() != ".exe":
    parser.error("The installer must be an .exe")
args.installer.parent.mkdir(parents=True, exist_ok=True)
repository = Path(__file__).resolve().parents[2]
version = tomllib.loads((repository / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
compiler = shutil.which("ISCC") or Path(os.environ["ProgramFiles(x86)"]) / "Inno Setup 6/ISCC.exe"
objdump = shutil.which("llvm-objdump") or "objdump"

with tempfile.TemporaryDirectory(dir=args.installer.parent) as temp:
    root = Path(temp) / "ProBlox"
    binaries = root / "bin"
    binaries.mkdir(parents=True)
    queue = [Path(shutil.copy(args.executable, binaries / "ProBlox.exe"))]
    for helper in ("gspawn-win64-helper.exe", "gspawn-win64-helper-console.exe", "gdbus.exe"):
        queue.append(Path(shutil.copy(args.gtk_prefix / "bin" / helper, binaries)))
    dlls = {file.name.lower(): file for file in (args.gtk_prefix / "bin").glob("*.dll")}
    while queue:
        imports = subprocess.check_output([objdump, "-p", queue.pop()], text=True)
        for name in re.findall(r"DLL Name:\s*(\S+)", imports):
            source = dlls.get(name.lower())
            if source and not (binaries / source.name).exists():
                queue.append(Path(shutil.copy(source, binaries)))
    for directory in ("glib-2.0/schemas", "icons", "licenses"):
        shutil.copytree(args.gtk_prefix / "share" / directory, root / "share" / directory)
    shutil.copytree(repository / "data/icons", root / "share/icons", dirs_exist_ok=True)
    subprocess.run(["glib-compile-schemas", root / "share/glib-2.0/schemas"], check=True)
    for license_file in ("LICENSE", "LICENSE-QUADRA"):
        shutil.copy(repository / license_file, root)
    subprocess.run(
        [
            compiler,
            "/Q",
            f"/DVersion={version}",
            f"/DFileVersion={version.split('-')[0].split('+')[0]}.0",
            f"/DBundle={root.resolve()}",
            f"/O{args.installer.parent.resolve()}",
            f"/F{args.installer.stem}",
            Path(__file__).with_name("installer.iss"),
        ],
        check=True,
    )
