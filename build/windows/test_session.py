"""Play through the packaged launcher with a stand-in for Roblox and check what reaches it."""
import ctypes
import json
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ABOVE_NORMAL_PRIORITY = 0x8000
QUERY_LIMITED_INFORMATION = 0x1000
HIGH_PERFORMANCE_PLAN = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"
BALANCED_PLAN = "381b4222-f694-41f0-9685-ff5bb260df2e"
LINK = "roblox://placeId=1818&gameInstanceId=fake-job"

launcher, stand_in = map(Path, sys.argv[1:])
kernel = ctypes.windll.kernel32
kernel.OpenProcess.restype = ctypes.c_void_p
kernel.GetPriorityClass.argtypes = [ctypes.c_void_p]
user = ctypes.windll.user32
user.FindWindowW.restype = ctypes.c_void_p
user.IsWindowVisible.argtypes = [ctypes.c_void_p]
user.PostMessageW.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_size_t, ctypes.c_ssize_t]
WM_HOTKEY = 0x0312


def wait_for(description, check, patience=45):
    deadline = time.monotonic() + patience
    while time.monotonic() < deadline:
        found = check()
        if found:
            print("ok:", description)
            return found
        time.sleep(0.5)
    sys.exit(f"FAILED: {description}")


def roblox_process():
    listed = subprocess.check_output(
        ["tasklist", "/FI", "IMAGENAME eq RobloxPlayerBeta.exe", "/FO", "CSV", "/NH"], text=True
    )
    fields = listed.split('","')
    return int(fields[1]) if len(fields) > 1 else None


def priority_of(process):
    handle = kernel.OpenProcess(QUERY_LIMITED_INFORMATION, False, process)
    return kernel.GetPriorityClass(handle)


def power_plan():
    listed = subprocess.check_output(["powercfg", "/getactivescheme"], text=True)
    return re.search(r"[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}", listed).group()


def contents_of(file):
    return file.read_text(encoding="utf-8") if file.is_file() else ""


def check_overlay():
    shortcut = wait_for(
        "overlay shortcut registered", lambda: user.FindWindowW("ProBloxOverlayShortcut", None)
    )

    def visible():
        return user.IsWindowVisible(user.FindWindowW(None, "ProBlox Overlay"))

    assert user.PostMessageW(shortcut, WM_HOTKEY, 1, 0)
    wait_for("the overlay opens", visible, 10)
    assert user.PostMessageW(shortcut, WM_HOTKEY, 1, 0)
    wait_for("the overlay closes", lambda: not visible(), 10)


subprocess.run(["powercfg", "/setactive", BALANCED_PLAN], check=True)
usual_plan = power_plan()

with tempfile.TemporaryDirectory(dir=os.environ["LOCALAPPDATA"], ignore_cleanup_errors=True) as folder:
    root = Path(folder)
    version = root / "Roblox" / "Versions" / "version-fake"
    sounds = version / "content" / "sounds"
    sounds.mkdir(parents=True)
    (sounds / "test.ogg").write_text("original")
    sky = version / "PlatformContent/pc/textures/sky"
    sky.mkdir(parents=True)
    faces = [sky / f"sky512_{side}.tex" for side in ("bk", "dn", "ft", "lf", "rt", "up")]
    for face in faces:
        face.write_bytes(b"original")
    wheel = version / "content/textures/ui/Emotes/Large/SegmentedCircle.png"
    wheel.parent.mkdir(parents=True)
    wheel.write_bytes(b"original")
    (version / "RobloxPlayerBeta.exe").write_bytes(stand_in.read_bytes())
    mods = root / "xylarblox" / "modifications" / "sounds"
    mods.mkdir(parents=True)
    (mods / "test.ogg").write_text("mod")
    (root / "xylarblox" / "config.toml").write_text(
        'process_priority = "above_normal"\n'
        'graphics_api = "vulkan"\n'
        'sky_preset = "aurora"\n'
        'wheel_preset = "prism"\n'
        'cursor_style = "dot"\n'
        "fastest_power_plan = true\n"
        "performance_boost = true\n"
        "compress_roblox = true\n"
        "[fast_flags]\n"
        "DFIntExample = 7\n"
        "FFlagDebugGraphicsPreferOpenGL = true\n"
    )
    environment = dict(
        os.environ,
        LOCALAPPDATA=folder,
        XDG_CONFIG_HOME=folder,
        XDG_DATA_HOME=folder,
        XDG_CACHE_HOME=str(root / "cache"),
        GSK_RENDERER="cairo",
    )
    session = subprocess.Popen(
        [launcher, "--roblox", LINK], env=environment, stderr=open(root / "errors.txt", "w")
    )
    try:
        process = wait_for("Roblox starts", roblox_process)
        wait_for(
            "the link reaches Roblox",
            lambda: contents_of(root / "Roblox" / "arguments.txt") == LINK,
        )
        flags = json.loads(contents_of(version / "ClientSettings" / "ClientAppSettings.json"))
        assert str(flags["DFIntExample"]) == "7", flags
        assert "FFlagDebugGraphicsPreferOpenGL" not in flags, flags
        assert flags["FFlagDebugGraphicsPreferVulkan"].lower() == "true", flags
        print("ok: Vulkan overrides OpenGL and preserves the custom flag")
        print("mod in place:", contents_of(sounds / "test.ogg"))
        assert contents_of(sounds / "test.ogg") == "mod"
        assert all(face.read_bytes().startswith(b"DDS ") for face in faces)
        assert wheel.read_bytes().startswith(b"\x89PNG")
        assert (version / "content/textures/Cursors/KeyboardMouse/ArrowCursor.png").read_bytes().startswith(b"\x89PNG")
        print("ok: all six sky faces, cursor and emote wheel applied")
        assert (version / "xylarblox-compressed").is_file(), "Roblox was not compressed"
        wait_for("the priority is raised", lambda: priority_of(process) == ABOVE_NORMAL_PRIORITY)
        wait_for(
            "the joined server is remembered",
            lambda: "fake-job" in contents_of(root / "xylarblox" / "server-history.json"),
        )
        wait_for("the power plan is raised", lambda: power_plan() == HIGH_PERFORMANCE_PLAN)
        assert session.poll() is None, "ProBlox closed while Roblox was open"
        check_overlay()
        subprocess.run(["taskkill", "/IM", "RobloxPlayerBeta.exe"], check=True)
        wait_for("ProBlox ends with the game", lambda: session.poll() is not None)
        assert session.returncode == 0, session.returncode
        assert power_plan() == usual_plan, power_plan()
        print("ok: the power plan is back to normal")
    finally:
        session.kill()
        subprocess.run(["taskkill", "/F", "/IM", "RobloxPlayerBeta.exe"], capture_output=True)
        print(contents_of(root / "errors.txt"))
