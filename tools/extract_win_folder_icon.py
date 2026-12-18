# -*- coding: utf-8 -*-
"""Extract Windows Explorer yellow folder icon (imageres.dll ID 3) into Arke brand & installer assets."""

from __future__ import annotations

import ctypes
import io
import struct
from ctypes import wintypes
from pathlib import Path
from PIL import Image

REPO_ROOT = Path(__file__).resolve().parent.parent
DLL_PATH = r"C:\Windows\System32\imageres.dll"
GROUP_ICON_ID = 3  # SIID_FOLDER
RT_ICON = 3
RT_GROUP_ICON = 14
LOAD_LIBRARY_AS_DATAFILE = 0x00000002

SCALES = [
    (100, "100"),
    (125, "125"),
    (150, "150"),
    (175, "175"),
    (200, "200"),
]


def extract_ico_bytes(dll_path: str, group_id: int) -> bytes:
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel32.LoadLibraryExW.argtypes = [wintypes.LPCWSTR, wintypes.HANDLE, wintypes.DWORD]
    kernel32.LoadLibraryExW.restype = wintypes.HMODULE
    kernel32.FreeLibrary.argtypes = [wintypes.HMODULE]
    kernel32.FindResourceW.argtypes = [wintypes.HMODULE, wintypes.LPVOID, wintypes.LPVOID]
    kernel32.FindResourceW.restype = wintypes.HRSRC
    kernel32.SizeofResource.argtypes = [wintypes.HMODULE, wintypes.HRSRC]
    kernel32.SizeofResource.restype = wintypes.DWORD
    kernel32.LoadResource.argtypes = [wintypes.HMODULE, wintypes.HRSRC]
    kernel32.LoadResource.restype = wintypes.HGLOBAL
    kernel32.LockResource.argtypes = [wintypes.HGLOBAL]
    kernel32.LockResource.restype = wintypes.LPVOID

    hmod = kernel32.LoadLibraryExW(dll_path, None, LOAD_LIBRARY_AS_DATAFILE)
    if not hmod:
        raise ctypes.WinError(ctypes.get_last_error())

    try:
        hr_grp = kernel32.FindResourceW(hmod, ctypes.c_void_p(group_id), ctypes.c_void_p(RT_GROUP_ICON))
        if not hr_grp:
            raise ctypes.WinError(ctypes.get_last_error())
        sz_grp = kernel32.SizeofResource(hmod, hr_grp)
        hg_grp = kernel32.LoadResource(hmod, hr_grp)
        ptr_grp = kernel32.LockResource(hg_grp)
        grp_data = ctypes.string_at(ptr_grp, sz_grp)

        reserved, rtype, count = struct.unpack_from("<HHH", grp_data, 0)
        if rtype != 1 or count == 0:
            raise RuntimeError(f"Unexpected RT_GROUP_ICON header: reserved={reserved}, type={rtype}, count={count}")

        entries: list[tuple[bytes, bytes]] = []
        for i in range(count):
            w, h, cc, res, planes, bitcount, bytes_in_res, icon_id = struct.unpack_from(
                "<BBBBHHIH", grp_data, 6 + i * 14
            )
            hr_ico = kernel32.FindResourceW(hmod, ctypes.c_void_p(icon_id), ctypes.c_void_p(RT_ICON))
            if not hr_ico:
                raise ctypes.WinError(ctypes.get_last_error())
            sz_ico = kernel32.SizeofResource(hmod, hr_ico)
            hg_ico = kernel32.LoadResource(hmod, hr_ico)
            ptr_ico = kernel32.LockResource(hg_ico)
            ico_payload = ctypes.string_at(ptr_ico, sz_ico)
            dir_header_12 = struct.pack("<BBBBHHII", w, h, cc, res, planes, bitcount, len(ico_payload), 0)[:12]
            entries.append((dir_header_12, ico_payload))

        out = bytearray()
        out.extend(struct.pack("<HHH", 0, 1, count))
        offset = 6 + 16 * count
        for dir_12, payload in entries:
            out.extend(dir_12)
            out.extend(struct.pack("<I", offset))
            offset += len(payload)
        for _, payload in entries:
            out.extend(payload)
        return bytes(out)
    finally:
        kernel32.FreeLibrary(hmod)


def write_bmp_straight_rgba(path: Path, image: Image.Image) -> None:
    rgba = image.convert("RGBA")
    w, h = rgba.size
    raw = rgba.tobytes()
    row = w * 4
    data_len = row * h
    file_len = 54 + data_len
    buf = bytearray(54 + data_len)
    struct.pack_into("<2sIIII", buf, 0, b"BM", file_len, 0, 54, 40)
    # BITMAPINFOHEADER: biSize (40, written above at offset 14), then width at offset 18.
    struct.pack_into("<iiHHIIiiII", buf, 18, w, h, 1, 32, 0, data_len, 0, 0, 0, 0)
    pos = 54
    for y in range(h - 1, -1, -1):
        start = y * row
        for x in range(w):
            px = start + x * 4
            buf[pos] = raw[px + 2]      # B
            buf[pos + 1] = raw[px + 1]  # G
            buf[pos + 2] = raw[px]      # R
            buf[pos + 3] = raw[px + 3]  # A
            pos += 4
    path.write_bytes(bytes(buf))


def main() -> None:
    ico_bytes = extract_ico_bytes(DLL_PATH, GROUP_ICON_ID)
    brand_dir = REPO_ROOT / "crates" / "app" / "assets" / "brand"
    brand_dir.mkdir(parents=True, exist_ok=True)
    ico_path = brand_dir / "arke.ico"
    ico_path.write_bytes(ico_bytes)

    # Load frames from the extracted ICO
    ico_img = Image.open(io.BytesIO(ico_bytes))
    sizes = sorted(ico_img.info.get("sizes", []), key=lambda s: s[0], reverse=True)
    print(f"Extracted arke.ico with frames: {sizes}")

    # Load 256x256 (or largest) for high-res scaling, and exact 32x32 if available
    largest_size = sizes[0]
    ico_img.size = largest_size
    ico_img.load()
    base_large = ico_img.copy().convert("RGBA")

    if (32, 32) in sizes:
        ico_img_32 = Image.open(io.BytesIO(ico_bytes))
        ico_img_32.size = (32, 32)
        ico_img_32.load()
        img_32 = ico_img_32.copy().convert("RGBA")
    else:
        img_32 = base_large.resize((32, 32), Image.Resampling.LANCZOS)

    img_32.save(brand_dir / "arke-32.png", format="PNG")
    base_large.resize((96, 96), Image.Resampling.LANCZOS).save(brand_dir / "arke-96.png", format="PNG")

    linux_dir = REPO_ROOT / "packaging" / "linux" / "icons"
    linux_dir.mkdir(parents=True, exist_ok=True)
    for sz in (48, 128, 256):
        if (sz, sz) in sizes:
            im = Image.open(io.BytesIO(ico_bytes))
            im.size = (sz, sz)
            im.load()
            frame = im.copy().convert("RGBA")
        else:
            frame = base_large.resize((sz, sz), Image.Resampling.LANCZOS)
        frame.save(linux_dir / f"arke-{sz}.png", format="PNG")

    inst_dir = REPO_ROOT / "installer"
    inst_dir.mkdir(parents=True, exist_ok=True)
    for scale, tag in SCALES:
        px = lambda n: n * scale // 100
        small = base_large.resize((px(55), px(55)), Image.Resampling.LANCZOS)
        write_bmp_straight_rgba(inst_dir / f"wizard-small-{tag}.bmp", small)

        panel = Image.new("RGBA", (px(164), px(314)), (0, 0, 0, 0))
        mark = base_large.resize((px(112), px(112)), Image.Resampling.LANCZOS)
        panel.alpha_composite(mark, (px(26), px(56)))
        write_bmp_straight_rgba(inst_dir / f"wizard-{tag}.bmp", panel)

    print("Updated brand PNGs/ICO, linux icons, and installer BMPs successfully.")


if __name__ == "__main__":
    main()
