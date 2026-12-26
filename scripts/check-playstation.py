import io, pathlib, urllib.request, zipfile, concurrent.futures

repos = [
    (
        "ps3dev/PSL1GHT",
        "abc72c232697c84235ac633ff905feb071ca34c9",
        "ps3",
        "ppu/include/",
    ),
    ("ps4dev/ps4sdk", "4df9d001b66ae4ec07d9a51b62d1e4c5e270eecc", "ps4", "include/"),
    ("PS5Dev/PS5SDK", "a2e03a2a0231a3a3397fa6cd087a01ca6d04f273", "ps5", "include/"),
    ("libsdl-org/SDL", "release-2.30.11", "sdl", "include/"),
    ("akheron/jansson", "v2.14", "jansson", "src/"),
    ("curl/curl", "curl-8_11_1", "curl", "include/"),
]


def fetch(args):
    repo, ref, target, prefix = args
    base = pathlib.Path("target/playstation") / target
    try:
        with urllib.request.urlopen(
            f"https://codeload.github.com/{repo}/zip/{ref}", timeout=60
        ) as response:
            with zipfile.ZipFile(io.BytesIO(response.read())) as archive:
                for m in archive.namelist():
                    name = m.partition("/")[2]
                    if (
                        name.startswith(prefix)
                        and name.endswith((".h", ".h.in"))
                        and ".." not in name.split("/")
                    ):
                        out = base / name[len(prefix) :]
                        out.parent.mkdir(parents=True, exist_ok=True)
                        out.write_bytes(archive.read(m))
        print(repo, len(list(base.rglob("*.h"))))
    except Exception as e:
        raise RuntimeError(repo) from e


import json, hashlib, os, re, subprocess, sys, tarfile
from pathlib import Path

os.chdir(Path(__file__).resolve().parents[1])
base = Path("target/playstation")
base.mkdir(parents=True, exist_ok=True)
zig = Path(
    os.environ.get(
        "ZIG", "target/ps-tools/ziglang/zig.exe" if os.name == "nt" else "zig"
    )
)
os.environ.setdefault("ZIG_GLOBAL_CACHE_DIR", str(Path("target/ps-cache").resolve()))


def run(*args, **kwargs):
    subprocess.run(args, check=True, **kwargs)


def prepare():
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        list(pool.map(fetch, repos))
    config = base / "jansson/jansson_config.h"
    template = (
        config.with_suffix(".h.in").read_text().replace("@json_inline@", "inline")
    )
    config.write_text(re.sub(r"@json_\w+@", "1", template))
    archive = Path("target/3ds/ffmpeg-6.0.tar.xz")
    if not archive.exists():
        archive = base / archive.name
    if not archive.exists():
        urllib.request.urlretrieve(
            "https://ffmpeg.org/releases/" + archive.name, archive
        )
    if (
        hashlib.sha256(archive.read_bytes()).hexdigest()
        != "57be87c22d9b49c112b6d24bc67d42508660e6b718b3db89c44e47e289137082"
    ):
        raise ValueError("Invalid FFmpeg archive")
    with tarfile.open(archive, "r|xz") as files:
        for member in files:
            parts = Path(member.name).parts
            if (
                member.isfile()
                and len(parts) == 3
                and parts[0] == "ffmpeg-6.0"
                and parts[1] in ("libavutil", "libavcodec")
                and member.name.endswith(".h")
            ):
                dest = base / "ffmpeg" / parts[1] / parts[2]
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(files.extractfile(member).read())


def assets():
    with (base / "font.h").open("wb") as out:
        run(sys.executable, "wiiu/font.py", stdout=out)
    run(
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-f",
        "lavfi",
        "-i",
        "testsrc2=size=480x270:rate=24:duration=5",
        "-f",
        "lavfi",
        "-i",
        "sine=sample_rate=48000:duration=5",
        "-c:v",
        "libx264",
        "-profile:v",
        "baseline",
        "-crf",
        "30",
        "-g",
        "120",
        "-c:a",
        "aac",
        "-b:a",
        "64k",
        "-f",
        "mpegts",
        base / "demo.ts",
    )
    run(
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-i",
        base / "demo.ts",
        "-frames:v",
        "1",
        "-vf",
        "scale=640:360",
        "-pix_fmt",
        "rgba",
        "-f",
        "rawvideo",
        base / "frame.rgba",
    )


sources = [
    "wiiu/" + name + ".c"
    for name in "catalogue history hls media network client offline manga".split()
]
sources += ["3ds/codec.c", "3ds/playback.c", "playstation/main.c"]


def build(platform):
    ppc = platform == "ps3"
    label = "powerpc-linux-check" if ppc else platform + "-headers"
    folder = base / label
    (folder / "libavutil").mkdir(parents=True, exist_ok=True)
    (folder / "icon0.png").write_bytes(Path(f"assets/icons/{platform}-icon.png").read_bytes())
    (folder / "libavutil/avconfig.h").write_text(
        f"#define AV_HAVE_BIGENDIAN {int(ppc)}\n#define AV_HAVE_FAST_UNALIGNED {int(not ppc)}\n"
    )
    flags = [
        "-std=gnu11",
        "-O2",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-DANIME_PLAYSTATION",
        "-DANIME_" + platform.upper(),
        '-DDEMO_PATH="target/playstation/demo.ts"',
        "-Iwiiu",
        "-I3ds",
        "-I" + str(folder),
        "-I" + str(base),
        "-include",
        "playstation/compat.h",
    ]
    flags += ["-I" + str(base / name) for name in ("sdl", "curl", "jansson", "ffmpeg")]
    if ppc:
        flags += [
            "-target",
            "powerpc-linux-musl",
            "-lc",
            "-idirafter",
            base / platform,
            "-DPPC_HEADER_CHECK",
        ]
    else:
        lib = Path(json.loads(subprocess.check_output([zig, "env"]))["lib_dir"])
        flags += [
            "-target",
            "x86_64-freestanding-none",
            "-nostdinc",
            "-I" + str(base / platform),
            "-idirafter",
            lib / "include",
            "-mno-red-zone",
            "-fPIC",
        ]
    objects = []
    if not ppc:
        flags.append("-DRUST_MOTION")
        motion = folder / "motion.o"
        run("rustc","--edition=2024","--crate-type=lib","--emit=obj","-O",
            "--target=x86_64-unknown-freebsd","-Cpanic=abort","-Crelocation-model=pic",
            "-Cno-redzone=y","src/console_motion.rs","-o",motion)
        objects.append(motion)
    for src in sources + (["playstation/ps3.c"] if ppc else []):
        obj = folder / (Path(src).stem + ".o")
        run(zig, "cc", *flags, "-c", src, "-o", obj)
        objects.append(obj)
    output = base / (label + ".a")
    run(zig, "ar", "rcs", output, *objects)
    print(output, flush=True)


if __name__ == "__main__":
    if "--ppu" in sys.argv:
        assets()
        sdk = Path(os.environ["PSL1GHT"]) / "ppu/include"
        libs = Path(os.environ["PS3_PORTLIBS"]) / "include"
        folder = base / "ppu"
        folder.mkdir(exist_ok=True)
        (folder / "ICON0.PNG").write_bytes(Path("assets/icons/ps3-icon.png").read_bytes())
        objects = []
        for source in sources + ["playstation/ps3.c"]:
            obj = folder / (Path(source).stem + ".o")
            run(
                "ppu-gcc",
                "-mcpu=cell",
                "-std=gnu11",
                "-O2",
                "-Wall",
                "-DANIME_PLAYSTATION",
                "-DANIME_PS3",
                '-DDEMO_PATH="target/playstation/demo.ts"',
                "-Iwiiu",
                "-I3ds",
                "-I" + str(base),
                "-I" + str(sdk),
                "-I" + str(libs),
                "-I" + str(libs / "SDL2"),
                "-c",
                source,
                "-o",
                obj,
            )
            objects.append(obj)
        run("ppu-ar", "rcs", folder / "client.a", *objects)
        sys.exit(0)
    if "--cached" not in sys.argv:
        prepare()
    assets()
    for platform in ("ps3", "ps4", "ps5"):
        build(platform)
