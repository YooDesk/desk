"""Materialize pinned upstream sources inside this repository's ignored build area."""
from pathlib import Path
import json
import os
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]


def checkout(name, target, modules=()):
    entries = json.loads((ROOT / "dependencies.lock.json").read_text(encoding="utf-8"))["repositories"]
    entry = next(item for item in entries if item["name"] == name)
    target = target.resolve()
    if not target.is_relative_to(ROOT):
        raise ValueError("Build checkout must stay inside this repository")
    target.parent.mkdir(parents=True, exist_ok=True)
    if not (target / ".git").exists():
        subprocess.run(["git", "init", str(target)], check=True)
        subprocess.run(["git", "-C", str(target), "remote", "add", "origin", entry["url"]], check=True)
        fetch = ["git", "-C", str(target), "fetch", "--depth", "1", "origin", entry["commit"]]
        for delay in (5, 15, None):
            if subprocess.run(fetch).returncode == 0:
                break
            if delay is None:
                raise RuntimeError(f"{name}: could not fetch pinned revision {entry['commit']}")
            time.sleep(delay)
        subprocess.run(["git", "-C", str(target), "checkout", "--detach", "FETCH_HEAD"], check=True)
    revision = subprocess.check_output(["git", "-C", str(target), "rev-parse", "HEAD"], text=True).strip()
    if revision != entry["commit"]:
        raise RuntimeError(f"{name}: expected {entry['commit']}, got {revision}; refusing to replace checkout")
    for module in modules:
        update = ["git", "-C", str(target), "submodule", "update", "--init", "--depth", "1", "--", module]
        for delay in (5, 15, None):
            result = subprocess.run(update)
            if result.returncode == 0:
                break
            if delay is None:
                result.check_returncode()
            time.sleep(delay)


def main():
    subprocess.run([sys.executable, str(ROOT / "scripts/prepare_openh264.py")], check=True)
    tree = ROOT / "artifacts/rustdesk-engine-src"
    checkout("rustdesk", tree, ["libs/hbb_common"])
    checkout("hwcodec", ROOT / "deps/hwcodec", ["externals"])
    environment = dict(os.environ, DESK_RUSTDESK_DIR=str(tree))
    subprocess.run([sys.executable, str(ROOT / "scripts/build_engine.py"), "--prepare-only"], env=environment, check=True)
    overlay = ROOT / "engine-patches/rustdesk-mfx-local-cstdint.patch"
    apply = ["git", "-C", str(tree), "apply", "--ignore-space-change"]
    if subprocess.run([*apply, "--reverse", "--check", str(overlay)], capture_output=True).returncode:
        # Windows checkouts can carry CRLF; normalize so the patch matches LF sources.
        patch = overlay.read_bytes().replace(b"\r\n", b"\n")
        subprocess.run([*apply, "-"], input=patch, check=True)
    # The pinned upstream patch is checked in so vcpkg need not download it.
    patch = (ROOT / "engine-patches/mfx-dispatch-d6241243.patch").read_bytes()
    (tree / "res/vcpkg/mfx-dispatch/fix-missing-cstdint-import.patch").write_bytes(patch)
    if sys.platform == "win32":
        subprocess.run([sys.executable, str(ROOT / "scripts/prepare_windows_native.py"), str(tree)], check=True)


if __name__ == "__main__":
    main()
