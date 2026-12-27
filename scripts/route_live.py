"""Linux-only capture in disposable Sway desktops. No input goes to the user's display."""
from contextlib import contextmanager, ExitStack
import os
from pathlib import Path
import shutil
import signal
import subprocess as sp
import tempfile
import time

from PIL import Image, ImageStat
from gameplay import ROOT
from route_state import read_save
import route_input


def wait_for(check, description, timeout=30):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        if result := check():
            return result
        time.sleep(.2)
    raise TimeoutError(f"Timed out waiting for {description}")


@contextmanager
def process(args, env, log, cwd=ROOT):
    with log.open("wb") as stream:
        child = sp.Popen(args, env=env, cwd=cwd, stdout=stream, stderr=sp.STDOUT, start_new_session=True)
        try:
            yield child
        finally:
            # Only the group created here, including its helper processes.
            try:
                os.killpg(child.pid, signal.SIGTERM)
                child.wait(timeout=5)
            except ProcessLookupError:
                child.wait()
            except sp.TimeoutExpired:
                os.killpg(child.pid, signal.SIGKILL)
                child.wait()


@contextmanager
def desktop(logs, renderer):
    # Short runtime path for WAYLAND and Pulse unix socket limits.
    with tempfile.TemporaryDirectory(prefix="omm-", dir="/tmp") as name, ExitStack() as stack:
        runtime = Path(name)
        env = dict(os.environ, XDG_RUNTIME_DIR=name, WLR_BACKENDS="headless",
                   WLR_RENDERER=renderer, WLR_LIBINPUT_NO_DEVICES="1")
        for key in ("SWAYSOCK", "DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "I3SOCK"):
            env.pop(key, None)
        config = runtime / "config"
        config.write_text('output * mode 640x480\ndefault_border none\nxwayland force\n'
                          'exec printenv DISPLAY WAYLAND_DISPLAY > "$XDG_RUNTIME_DIR/endpoints"\n')
        stack.enter_context(process(["sway", "-c", config], env, logs / f"sway-{renderer}.log"))
        endpoints = runtime / "endpoints"
        wait_for(lambda: endpoints.exists() and len(endpoints.read_text().splitlines()) == 2,
                 "private Sway desktop")
        display, wayland = endpoints.read_text().splitlines()
        if not display.startswith(":") or display == os.getenv("DISPLAY") or not (runtime / wayland).is_socket():
            raise RuntimeError("Missing private Xwayland display")
        env.update(DISPLAY=display, WAYLAND_DISPLAY=wayland)
        for service in ("pipewire", "wireplumber", "pipewire-pulse"):
            if service == "wireplumber":
                wait_for((runtime / "pipewire-0").is_socket, "private PipeWire daemon")
            stack.enter_context(process([service], env, logs / f"{renderer}-{service}.log"))
        socket = runtime / "pulse/native"
        wait_for(socket.is_socket, "private Pulse server")
        env["PULSE_SERVER"] = f"unix:{socket}"
        yield env


def grab(env, path):
    sp.run(["grim", path], env=env, timeout=8, check=True)
    with Image.open(path) as frame:
        if frame.size != (640, 480):
            raise ValueError(f"Unexpected desktop size {frame.size}")
        return ImageStat.Stat(frame.convert("RGB").crop((8, 8, 468, 352))).stddev[0] > 8


def wine_route(root, stages, work, env):
    env.update(WINEPREFIX=str(work / "prefix"), TMPDIR=str(work), WINEDEBUG="-all", OPENMM_NO_GAMESCOPE="1",
               OPENMM_OG_DESKTOP="640x480")
    log = root / "wine.log"
    with process(["sh", "scripts/run_og.sh", "--isolated", "-nomovie"], env, log) as wine:
        def ready():
            if wine.poll() is not None:
                raise RuntimeError(f"Wine exited, check {log}")
            return grab(env, work / "boot.png")
        wait_for(ready, "MM6 menu", 70)
        time.sleep(2)
        isolated, = work.glob("openmm-original.*")
        saves = isolated / "Saves"
        if not saves.resolve().is_relative_to(work) or not (isolated / "MM6.exe").is_file():
            raise ValueError("Missing isolated game copy")
        saves.mkdir(exist_ok=True)
        control = route_input.connect(Path(env["XDG_RUNTIME_DIR"]) / env["WAYLAND_DISPLAY"])
        try:
            route_input.send(control, (546, 30), (460, 452))
            for stage in stages:
                print(f"Wine  {stage}", flush=True)
                first = stage == "new-sorpigal"
                if not first:
                    # Slot 1 is the input, slot 2 the output. Load also lists autosave.
                    shutil.copyfile(root / "openmm" / f"{stage}.mm6", saves / "save001.mm6")
                    route_input.send(control, "Escape", (348, 231), (90, 245), (304, 320))
                time.sleep(2)
                if not grab(env, root / "original" / f"{stage}.png"):
                    raise ValueError(f"Missing game image at {stage}")
                slot = saves / ("save000.mm6" if first else "save002.mm6")
                before = slot.stat().st_mtime_ns if slot.exists() else None
                route_input.send(control, "Escape", (120, 286), (85, 205 if first else 245), "r", "Return")
                wait_for(lambda: slot.exists() and slot.stat().st_mtime_ns != before,
                         f"fresh MM6 save for {stage}", 8)
                time.sleep(.4)
                saved = root / "original" / f"{stage}.mm6"
                shutil.copyfile(slot, saved)
                if read_save(saved)["map"] != stages[stage]:
                    raise RuntimeError(f"Wrong map at {stage}, inspect {saved}")
        except Exception:
            grab(env, root / "failed.png")
            raise
        finally:
            control.close()


def openmm_route(root, stages, work, env, binary):
    client = work / "client"
    slots = client / "data/Saves"
    slots.mkdir(parents=True)
    (client / "openmm").symlink_to(ROOT / "openmm", target_is_directory=True)
    libdir = sp.check_output(["rustc", "--print", "target-libdir"], text=True).strip()
    env["LD_LIBRARY_PATH"] = os.pathsep.join([str(binary.parent), str(binary.parent / "deps"),
                                              libdir, env.get("LD_LIBRARY_PATH", "")])
    env["BEVY_ASSET_ROOT"] = str(ROOT / "openmm")
    for stage in stages:
        print(f"Classic  {stage}", flush=True)
        shutil.copyfile(root / "openmm" / f"{stage}.mm6", slots / "route.mm6")
        log = root / f"{stage}.log"
        args = [binary, "--save", "route", "--skip-intro", "true", "--skip-logo", "true",
                "--welcome", "false", "--profile", "classic", "--crosshair", "false",
                "--mouse-look", "false", "--width", "640", "--height", "480",
                "--window-mode", "windowed", "--fps-cap", "30", "--log-level", "info"]
        combat = stage == "spider-proof"
        stage_env = dict(env, OPENMM_TRACE_COMBAT="1") if combat else env
        with process(args, stage_env, log, client) as game:
            def ready():
                if game.poll() is not None:
                    raise RuntimeError(f"OpenMM exited, check {log}")
                return "Revealing world" in log.read_text(errors="replace")
            wait_for(ready, stage, 60)
            time.sleep(.6)
            if not grab(env, root / "openmm" / f"{stage}.png"):
                raise ValueError(f"Missing OpenMM image at {stage}")
            if combat:
                from route_combat import samples
                target = read_save(root / "original" / f"{stage}.mm6")["ticks"]
                wait_for(lambda: max(samples(log), default=-1) >= target, "temple combat clock", 20)


def capture(root, stages, binary):
    installation = Path(os.getenv("OPENMM_PATH_MM6", ROOT / "data/mm6")).resolve()
    if not (installation / "MM6.exe").is_file():
        raise ValueError(f"Set OPENMM_PATH_MM6 to the folder containing MM6.exe, got {installation}")
    if root.resolve().is_relative_to(installation):
        raise ValueError("The capture directory must be outside the installation")
    if not binary:
        sp.run(["just", "build"], cwd=ROOT, check=True)
        binary = Path(os.getenv("CARGO_TARGET_DIR", ROOT / "target")) / "debug/openmm"
    binary = binary.resolve(strict=True)
    (root / "original").mkdir()
    with tempfile.TemporaryDirectory(dir=root, ignore_cleanup_errors=True) as scratch:
        work = Path(scratch)
        with desktop(root, "pixman") as env:
            env["OPENMM_PATH_MM6"] = str(installation)
            try:
                wine_route(root, stages, work, env)
            finally:
                time.sleep(2)  # let the private wineserver flush its registry
        with desktop(root, "gles2") as env:
            env["OPENMM_PATH_MM6"] = str(installation)
            openmm_route(root, stages, work, env, binary)
