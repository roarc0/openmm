"""Small wlroots virtual pointer and keyboard client for a private 640x480 Sway seat."""
import ctypes as c
import os
import socket
import struct
import time


def _send(sock, obj, opcode, payload=b""):
    sock.sendall(struct.pack("=II", obj, ((8 + len(payload)) << 16) | opcode) + payload)


def _globals(sock):
    # wl_display.get_registry (object 2) followed by a sync barrier (object 3).
    _send(sock, 1, 1, struct.pack("=I", 2))
    _send(sock, 1, 0, struct.pack("=I", 3))
    result = {}
    with sock.makefile("rb") as stream:
        while True:
            obj, tag = struct.unpack("=II", stream.read(8))
            data = stream.read((tag >> 16) - 8)
            if obj == 3:
                return result
            if obj == 2 and tag & 65535 == 0:
                number, length = struct.unpack_from("=II", data)
                result[data[8:8 + length - 1]] = number


def connect(path):
    sock = socket.socket(socket.AF_UNIX)
    sock.settimeout(4)
    try:
        sock.connect(str(path))
        names = _globals(sock)
        # Assign contiguous object IDs after the registry and sync callback.
        interfaces = (b"wl_seat", b"zwlr_virtual_pointer_manager_v1", b"zwp_virtual_keyboard_manager_v1")
        for obj, name in enumerate(interfaces, start=4):
            # wl_registry.bind, version 1. Wayland strings include a NUL and padding.
            text = name + bytes(4 - len(name) % 4)
            _send(sock, 2, 0, struct.pack("=II", names[name], len(name) + 1) + text + struct.pack("=II", 1, obj))
        _send(sock, 5, 0, struct.pack("=II", 4, 7))
        _send(sock, 6, 0, struct.pack("=II", 4, 8))
        _keymap(sock)
        return sock
    except Exception:
        sock.close()
        raise


def click(sock, x, y):
    def event(opcode, *args):
        now = int(time.monotonic() * 1000) % (1 << 32)
        _send(sock, 7, opcode, struct.pack(f"={1 + len(args)}I", now, *args))
        _send(sock, 7, 4)  # frame
    event(1, x, y, 640, 480)
    time.sleep(.25)
    for pressed in (1, 0):
        event(2, 272, pressed)  # BTN_LEFT
        time.sleep(.15)

def _keymap(sock):
    # zwp_virtual_keyboard_v1.keymap carries a file descriptor and byte count.
    xkb = c.CDLL("libxkbcommon.so.0")
    xkb.xkb_context_new.restype = xkb.xkb_keymap_new_from_names.restype = c.c_void_p
    xkb.xkb_keymap_get_as_string.restype = c.c_void_p
    ctx = c.c_void_p(xkb.xkb_context_new(0))
    if not ctx:
        raise RuntimeError("Missing XKB context")
    keymap = c.c_void_p(xkb.xkb_keymap_new_from_names(ctx, None, 0))
    xkb.xkb_context_unref(ctx)
    if not keymap:
        raise RuntimeError("Missing default XKB keymap")
    ptr = c.c_void_p(xkb.xkb_keymap_get_as_string(keymap, 1))
    xkb.xkb_keymap_unref(keymap)
    if not ptr:
        raise RuntimeError("Cannot serialize XKB keymap")
    try:
        data = c.string_at(ptr) + bytes(1)
    finally:
        c.CDLL(None).free(ptr)
    with os.fdopen(os.memfd_create("route-keys"), "wb") as keys:
        keys.write(data)
        keys.seek(0)
        socket.send_fds(sock, [struct.pack("=IIII", 8, 16 << 16, 1, len(data))], [keys.fileno()])


def send(sock, *actions):
    for action in actions:
        if isinstance(action, str):
            code = {"Escape": 1, "r": 19, "Return": 28}[action]
            for pressed in (1, 0):
                now = int(time.monotonic() * 1000) % (1 << 32)
                _send(sock, 8, 1, struct.pack("=III", now, code, pressed))
                time.sleep(.14)
        else:
            click(sock, *action)
        time.sleep(.55)
