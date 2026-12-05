"""Package and verify immutable, reusable cross-platform native library SDKs."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile

ROOT = Path(__file__).resolve().parents[1]
TARGETS = {"linux-loong64": "loongarch64-unknown-linux-gnu",
           "linux-loong64-oldworld": "loongarch64-unknown-linux-gnu",
           "linux-mips64el": "mips64el-unknown-linux-gnuabi64"}
VERSION = "v1"
MANIFEST_NAME = "native-sdk.json"
LIBRARIES_DIR = "native-libraries"
OPENH264_SHA = "414f5bd53da84e126dc9449eb6f0003bb6994b2de63c48119b0c9b7a8b28086a"
DRM_REVISION = "5936a7a88b94aa43516a3dd0eb509d2383f31e2d"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def sdk_lock():
    return json.loads((ROOT / "ci/native-sdk.lock.json").read_text(encoding="utf-8"))


def archive_layout(platform):
    lock = sdk_lock()
    if platform in lock["platforms"]:
        layout = lock["platforms"][platform].get("archive_layout", lock["archive_layout"])
        return layout["manifest"], layout["libraries"]
    return MANIFEST_NAME, LIBRARIES_DIR


def package_headers(platform, libraries=None):
    source = ROOT / "artifacts/openh264-sys2-patched/upstream"
    output = ROOT / "artifacts/native-sdk"
    output.mkdir(parents=True, exist_ok=True)
    archive = output / ("native-sdk-" + VERSION + "-" + platform + "-openh264-headers.tar.xz")
    headers = sorted((source / "codec/api/wels").glob("*.h"))
    if len(headers) != 4:
        raise ValueError("Pinned OpenH264 public headers are incomplete")
    libraries = libraries or archive_layout(platform)[1]
    with tarfile.open(archive, "w:xz") as bundle:
        for header in headers:
            info = bundle.gettarinfo(str(header), libraries + "/openh264/include/wels/" + header.name)
            info.uid = info.gid = info.mtime = 0
            info.uname = info.gname = ""
            info.mode = 0o644
            with header.open("rb") as stream:
                bundle.addfile(info, stream)
    checksum = digest(archive)
    (output / (archive.name + ".sha256")).write_text(checksum + "  " + archive.name + "\n", encoding="utf-8")
    print("Packaged public OpenH264 headers:", archive.name, checksum)


def verify(root, platform):
    manifest_name, libraries = archive_layout(platform)
    manifest = json.loads((root / manifest_name).read_text(encoding="utf-8"))
    if manifest["version"] != VERSION or manifest["platform"] != platform:
        raise ValueError("Native SDK version/platform mismatch")
    if manifest["openh264_source_sha256"] != OPENH264_SHA or manifest["drmtap_revision"] != DRM_REVISION:
        raise ValueError("Native SDK dependency versions changed; rebuild the SDK")
    if manifest.get("mozjpeg_sys_version") != "2.2.2":
        raise ValueError("Native SDK mozjpeg version mismatch")
    for name, checksum in manifest["files"].items():
        if digest(root / name) != checksum:
            raise ValueError("Native SDK checksum mismatch: " + name)
    return root / libraries


def package(platform):
    target = TARGETS[platform]
    root = Path("/opt/component-tools") / ("sysroot-" + platform.removeprefix("linux-"))
    if platform == "linux-loong64-oldworld":
        root = Path(os.environ["NATIVE_SDK_ROOT"])
    lock = sdk_lock()
    if platform in lock["platforms"]:
        verify(root, platform)
        print("Reused published native SDK:", platform, VERSION)
        return
    extras = root / LIBRARIES_DIR
    h264 = extras / "openh264"
    h264.mkdir(parents=True, exist_ok=True)
    for library in ("common", "processing", "decoder", "encoder"):
        name = "libopenh264_" + library + ".a"
        outputs = list((ROOT / "target" / target / "release/build").glob("openh264-sys2-*/out/" + name))
        if outputs:
            shutil.copy2(max(outputs, key=lambda item: item.stat().st_mtime), h264 / name)
        if not (h264 / name).is_file():
            raise ValueError("OpenH264 archive is not complete: " + name)
    (h264 / "VERSION").write_text("0.9.9\n", encoding="utf-8")
    shutil.copy2(ROOT / "artifacts/openh264-sys2-patched/upstream/LICENSE", h264 / "LICENSE")
    shutil.copytree(ROOT / "artifacts/openh264-sys2-patched/upstream/codec/api",
                    h264 / "include", dirs_exist_ok=True)
    jpeg = extras / "mozjpeg"
    jpeg.mkdir(exist_ok=True)
    outputs = list((ROOT / "desk-engine/target" / target / "release/build").glob("mozjpeg-sys-*/out/libmozjpeg62.a"))
    if outputs:
        built = max(outputs, key=lambda item: item.stat().st_mtime)
        shutil.copy2(built, jpeg / built.name)
        shutil.copytree(built.parent / "include", jpeg / "include", dirs_exist_ok=True)
        for header in (ROOT / "artifacts/mozjpeg-engine-patched/vendor").glob("*.h"):
            shutil.copy2(header, jpeg / "include" / header.name)
    if not (jpeg / "libmozjpeg62.a").is_file():
        raise ValueError("Native mozjpeg SDK is incomplete")
    (jpeg / "VERSION").write_text("2.2.2\n", encoding="utf-8")
    shutil.copy2(ROOT / "artifacts/mozjpeg-engine-patched/LICENSE", jpeg / "LICENSE")
    if platform == "linux-loong64":
        drm = extras / "drmtap"
        drm.mkdir(exist_ok=True)
        for name in ("libdrmtap.so.0", "libdrmtap.manifest.json", "LICENSE.libdrmtap"):
            shutil.copy2(ROOT / "target/release" / name, drm / name)
    files = {path.relative_to(root).as_posix(): digest(path)
             for path in extras.rglob("*") if path.is_file()}
    manifest = {"schema_version": 1, "version": VERSION, "platform": platform,
                "target": target, "openh264_source_sha256": OPENH264_SHA,
                "drmtap_revision": DRM_REVISION, "mozjpeg_sys_version": "2.2.2", "files": files,
                "aom_version": "3.14.1", "runtime_baseline": "2.43" if platform == "linux-loong64" else "2.28"}
    (root / MANIFEST_NAME).write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    output = ROOT / "artifacts/native-sdk"
    output.mkdir(parents=True, exist_ok=True)
    archive = output / ("native-sdk-" + VERSION + "-" + platform + ".tar.xz")
    excludes = ["--exclude=./" + name for name in
                ("tmp", "proc", "dev", "home", "run", "root", ".qt-acceptance")] if platform == "linux-loong64-oldworld" else []
    subprocess.run(["tar", *excludes, "--sort=name", "--mtime=@0", "--owner=0", "--group=0", "--numeric-owner",
                    "-I", "xz -T0", "-cf", str(archive), "-C", str(root), "."], check=True)
    checksum = digest(archive)
    (output / (archive.name + ".sha256")).write_text(checksum + "  " + archive.name + "\n", encoding="utf-8")
    (output / (archive.name + ".json")).write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print("Packaged reusable native SDK:", archive.name, checksum)
    package_headers(platform, LIBRARIES_DIR)


if __name__ == "__main__":
    action, platform = sys.argv[1:3]
    platform = "linux-loong64" if platform == "loongarch64" else "linux-mips64el" if platform == "mips64el" else platform
    if action == "package":
        package(platform)
    elif action == "verify":
        print(verify(Path(sys.argv[3]), platform))
    elif action == "manifest-name":
        print(archive_layout(platform)[0])
    elif action == "location":
        lock = json.loads((ROOT / "ci/native-sdk.lock.json").read_text(encoding="utf-8"))
        record = lock["platforms"].get(platform)
        if record:
            print(record["url"], record["sha256"])
    elif action == "headers-location":
        lock = json.loads((ROOT / "ci/native-sdk.lock.json").read_text(encoding="utf-8"))
        record = lock["platforms"].get(platform)
        if record and record.get("headers_url"):
            print(record["headers_url"], record["headers_sha256"])
    elif action == "runtime-location":
        lock = json.loads((ROOT / "ci/native-sdk.lock.json").read_text(encoding="utf-8"))
        record = lock["platforms"].get(platform)
        if record and record.get("runtime_url"):
            print(record["runtime_url"], record["runtime_sha256"])
    elif action == "package-headers":
        package_headers(platform)
