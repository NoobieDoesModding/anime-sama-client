from pathlib import Path
import re, shutil, subprocess as sp, concurrent.futures as cf, os

os.chdir(Path(__file__).resolve().parents[1])
import sys, hashlib, urllib.request

sdk = Path(
    os.environ.get("OO_PS4_TOOLCHAIN", "target/oo/OpenOrbis/PS4Toolchain")
).resolve()
os.environ["OO_PS4_TOOLCHAIN"] = str(sdk)
zig = os.environ.get("ZIG", "target/ps-tools/ziglang/zig.exe")
lld = os.environ.get("LLD", shutil.which("ld.lld") or "C:/Dev/rust-lld.exe")
build = Path("target/ps4")
build.mkdir(parents=True, exist_ok=True)
import ps4_buttons

ps4_buttons.generate(build / "buttons.h")
ff = build / "ffmpeg-6.0"
js = build / "jansson-2.14/src"
cfg = Path("playstation/ps4-ffmpeg")


def extract(archive, url, digest, folder):
    if folder.is_dir():
        return
    archive.parent.mkdir(parents=True, exist_ok=True)
    if not archive.exists():
        urllib.request.urlretrieve(url, archive)
    with archive.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != digest:
            raise ValueError(f"Checksum failed for {archive}")
    sp.run(["tar.exe", "-xf", archive, "-C", archive.parent], check=True)


if sdk == Path("target/oo/OpenOrbis/PS4Toolchain").resolve():
    extract(
        Path("target/oo/toolchain.tar.gz"),
        "https://github.com/OpenOrbis/OpenOrbis-PS4-Toolchain/releases/download/v0.5.4/toolchain-llvm-18.tar.gz",
        "3c7cd5bb593ca74fa1c13fd59f3938dc0fc07985167f7275063019e63abe4526",
        sdk,
    )
extract(
    build / "ffmpeg-6.0.tar.xz",
    "https://ffmpeg.org/releases/ffmpeg-6.0.tar.xz",
    "57be87c22d9b49c112b6d24bc67d42508660e6b718b3db89c44e47e289137082",
    ff,
)
extract(
    build / "jansson.tar.gz",
    "https://codeload.github.com/akheron/jansson/tar.gz/refs/tags/v2.14",
    "c739578bf6b764aa0752db9a2fdadcfe921c78f1228c7ec0bb47fa804c55d17b",
    js,
)
with (build / "font.h").open("wb") as out:
    sp.run(
        [sys.executable, "wiiu/font.py", "--ps4"],
        stdout=out,
        check=True,
    )
if not (build / "demo.ts").exists():
    sp.run(
        [
            "ffmpeg",
            "-v",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=1920x1080:rate=24:duration=5",
            "-f",
            "lavfi",
            "-i",
            "sine=sample_rate=48000:duration=5",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-profile:v",
            "baseline",
            "-crf",
            "22",
            "-g",
            "120",
            "-c:a",
            "aac",
            "-b:a",
            "96k",
            "-f",
            "mpegts",
            build / "demo.ts",
        ],
        check=True,
    )
for f in cfg.rglob("*"):
    if f.is_file() and f.suffix in (".h", ".c"):
        shutil.copyfile(f, ff / f.relative_to(cfg))
(js / "jansson_config.h").write_text(
    re.sub(
        "@json_\\w+@",
        "1",
        (js / "jansson_config.h.in").read_text().replace("@json_inline@", "inline"),
    )
)
(js / "jansson_private_config.h").write_text(
    "#define HAVE_STDINT_H 1\n#define HAVE_UNISTD_H 1\n#define HAVE_SYS_TIME_H 1\n#define HAVE_SNPRINTF 1\n#define HAVE_VSNPRINTF 1\n#define HAVE_STRTOLL 1\n"
)
sources = [ff / f for f in (cfg / "sources.txt").read_text().splitlines()] + list(
    js.glob("*.c")
)
sources += [
    Path("wiiu/" + name + ".c")
    for name in "client history catalogue hls offline media manga".split()
]
sources += list(
    map(
        Path,
        [
            "3ds/codec.c",
            "3ds/playback.c",
            "playstation/ps4.c",
            "playstation/ps4_network.c",
        ],
    )
)


def compile_one(src):
    obj = build / ("ps-" + src.parent.name + "-" + src.stem + ".o")
    if (
        (ff not in src.parents and js not in src.parents)
        or not obj.exists()
        or obj.stat().st_mtime < src.stat().st_mtime
        or "--clean" in sys.argv
    ):
        sp.run(
            [
                zig,
                "cc",
                "-target",
                "x86_64-freebsd",
                "-fshort-wchar",
                "-nostdinc",
                "-I" + str(sdk / "include"),
                "-I" + str(ff),
                "-I" + str(js),
                "-Iwiiu",
                "-Itarget/ps4",
                "-DPS4",
                "-DRUST_MOTION",
                "-DANIME_PS4",
                "-DANIME_PLAYSTATION",
                *(["-DHAVE_AV_CONFIG_H"] if ff in src.parents else []),
                "-DHAVE_CONFIG_H",
                "-DHAVE_STDINT_H",
                '-DDEMO_PATH="target/ps4/demo.ts"',
                "-O2",
                "-fPIC",
                "-fno-stack-protector",
                "-ffunction-sections",
                "-fdata-sections",
                "-g0",
                "-Wno-deprecated-declarations",
                "-c",
                src,
                "-o",
                obj,
            ],
            check=True,
        )
    return obj


with cf.ThreadPoolExecutor(5) as pool:
    objects = list(pool.map(compile_one, sources))
motion = build / "motion.o"
sp.run(["rustc", "--edition=2024", "--crate-type=lib", "--emit=obj", "-O",
        "--target=x86_64-unknown-freebsd", "-Cpanic=abort", "-Crelocation-model=pic",
        "-Cno-redzone=y", "src/console_motion.rs", "-o", motion],check=True)
objects.append(motion)

sp.run(
    [
        lld,
        *(["-flavor", "gnu"] if "rust-lld" in lld else []),
        "-m",
        "elf_x86_64",
        "-pie",
        "--script",
        sdk / "link.x",
        "--eh-frame-hdr",
        "--gc-sections",
        "-L" + str(sdk / "lib"),
        sdk / "lib/crt1.o",
        *objects,
        *[
            "-l" + lib
            for lib in "c kernel SceUserService SceVideoOut SceAudioOut ScePad SceSysmodule SceNet SceHttp SceSsl".split()
        ],
        "-o",
        build / "app.elf",
    ],
    check=True,
)


tools = sdk / "bin/windows"
app = Path("dist/ANSM00001")
sysdir = app / "sce_sys"
(sysdir / "about").mkdir(parents=True, exist_ok=True)
shutil.copyfile(
    sdk / "samples/SDL2/sce_sys/about/right.sprx", sysdir / "about/right.sprx"
)
shutil.copyfile("assets/icons/ps4-icon.png", sysdir / "icon0.png")
sp.run(
    [
        tools / "create-fself.exe",
        "-in",
        build / "app.elf",
        "-out",
        build / "app.oelf",
        "--eboot",
        app / "eboot.bin",
        "--paid",
        "0x3800000000000011",
    ],
    check=True,
)
pkg = [os.environ.get("DOTNET", "dotnet"), (tools / "PkgTool.Core.dll").resolve()]
cid = "IV0000-ANSM00001_00-ANIMESAMA0000000"
sfo = sysdir / "param.sfo"
if not sfo.exists():
    sp.run([*pkg, "sfo_new", sfo], check=True)
    for name, val, n in [
        ("APP_TYPE", 1, 4),
        ("APP_VER", "01.30", 8),
        ("ATTRIBUTE", 0, 4),
        ("CATEGORY", "gd", 4),
        ("CONTENT_ID", cid, 48),
        ("DOWNLOAD_DATA_SIZE", 0, 4),
        ("SYSTEM_VER", 0, 4),
        ("TITLE", "Anime-Sama", 128),
        ("TITLE_ID", app.name, 12),
        ("VERSION", "01.30", 8),
    ]:
        sp.run(
            [
                *pkg,
                "sfo_setentry",
                sfo,
                name,
                "--type",
                "Integer" if isinstance(val, int) else "Utf8",
                "--maxsize",
                str(n),
                "--value",
                str(val),
            ],
            check=True,
        )

files = [
    "eboot.bin",
    "sce_sys/about/right.sprx",
    "sce_sys/param.sfo",
    "sce_sys/icon0.png",
]
sp.run(
    [
        (tools / "create-gp4.exe").resolve(),
        "-out",
        "pkg.gp4",
        "--content-id=" + cid,
        "--files",
        " ".join(files),
    ],
    cwd=app,
    check=True,
)
sp.run([*pkg, "pkg_build", "pkg.gp4", "."], cwd=app, check=True)
(app / (cid + ".pkg")).replace(app.parent / "Anime-Sama-PS4.pkg")
shutil.copyfile("playstation/Lancer-PS4.cmd", app.parent / "Lancer-PS4.cmd")

from zipfile import ZipFile, ZIP_DEFLATED

with ZipFile(app.parent / "Anime-Sama-PS4.zip", "w", ZIP_DEFLATED) as archive:
    for name in files:
        archive.write(app / name, app.name + "/" + name)
    archive.write(app.parent / "Lancer-PS4.cmd", "Lancer-PS4.cmd")
    archive.write("playstation/README.md", "README.md")
    archive.write("wiiu/MANGA.md", "MANGA.md")
    for source in ["wiiu/kotatsu.h", "wiiu/manga.c", "wiiu/stb_image.h", "scripts/kotatsu-mangadex.py"]:
        archive.write(source, "source/" + source)
    archive.write("wiiu/Kotatsu-GPL-3.0.txt", "licenses/Kotatsu-GPL-3.0.txt")
    for path, name in [
        (ff / "COPYING.LGPLv2.1", "FFmpeg"),
        (js.parent / "LICENSE", "Jansson"),
        (sdk / "LICENSE", "OpenOrbis"),
        ("assets/OFL.txt", "Lato"),
        ("assets/bebas/OFL.txt", "BebasNeue"),
    ]:
        archive.write(path, "licenses/" + name + ".txt")
