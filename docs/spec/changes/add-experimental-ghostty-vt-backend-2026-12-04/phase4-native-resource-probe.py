import base64
from collections import Counter
import ctypes as c
import hashlib
import json
from pathlib import Path
import sys
import time
import unittest

DLL_SHA = "ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6"

def image_commands(image_id, width, height):
    remaining = width * height * 3
    first = True
    while remaining:
        size = min(remaining, 3072)
        remaining -= size
        prefix = f"a=t,f=24,s={width},v={height},i={image_id}," if first else ""
        yield b"\x1b_G" + (prefix + f"m={int(remaining != 0)};").encode() + base64.b64encode(b"\x7f" * size) + b"\x1b\\"
        first = False

def region_delta(before, after):
    return dict(Counter(str(size) for addr, size in after.items() if before.get(addr) != size))

class MBI(c.Structure):
    _fields_ = [("base", c.c_void_p), ("allocation_base", c.c_void_p),
                ("allocation_protect", c.c_uint32), ("partition", c.c_uint16),
                ("size", c.c_size_t), ("state", c.c_uint32),
                ("protect", c.c_uint32), ("kind", c.c_uint32)]

class GhosttyString(c.Structure):
    _fields_ = [("ptr", c.c_void_p), ("len", c.c_size_t)]

class Memory(c.Structure):
    _fields_ = [("cb", c.c_uint32), ("faults", c.c_uint32)] + [
        (name, c.c_size_t) for name in
        ("peak_rss", "rss", "peak_paged", "paged", "peak_nonpaged", "nonpaged",
         "pagefile", "peak_pagefile", "private_bytes")]

class Native:
    def __init__(self, dll):
        self.dll = c.CDLL(str(dll))
        self.k = c.WinDLL("kernel32", use_last_error=True)
        self.k.VirtualQuery.argtypes = [c.c_void_p, c.POINTER(MBI), c.c_size_t]
        self.k.VirtualQuery.restype = c.c_size_t
        self.k.GetCurrentProcess.restype = c.c_void_p
        self.k.K32GetProcessMemoryInfo.argtypes = [c.c_void_p, c.POINTER(Memory), c.c_uint32]
        self.k.K32GetProcessMemoryInfo.restype = c.c_int
        h = c.c_void_p
        n = c.c_size_t
        def bind(name, types, result):
            fn = getattr(self.dll, name)
            fn.argtypes, fn.restype = types, result
            return fn
        self.new = bind("ghostty_terminal_new", [h, c.POINTER(h), c.c_uint16, c.c_uint16], c.c_int)
        self.free = bind("ghostty_terminal_free", [h], None)
        self.write = bind("ghostty_terminal_vt_write", [h, c.c_char_p, n], None)
        self.get = bind("ghostty_terminal_get", [h, c.c_int, h], c.c_int)
        self.image = bind("ghostty_kitty_graphics_image", [h, c.c_uint32], h)
        self.image_get = bind("ghostty_kitty_graphics_image_get", [h, c.c_int, h], c.c_int)

    def terminal(self):
        t = c.c_void_p()
        assert self.new(None, c.byref(t), 107, 32) == 0 and t
        return t

    def memory(self):
        m = Memory()
        m.cb = c.sizeof(m)
        assert self.k.K32GetProcessMemoryInfo(self.k.GetCurrentProcess(), c.byref(m), m.cb)
        return {"rss_bytes": m.rss, "private_bytes": m.private_bytes, "peak_rss_bytes": m.peak_rss}

    def regions(self):
        # Only committed private read/write regions, grouped by allocation base.
        regions = Counter()
        addr = 0
        while True:
            mbi = MBI()
            if not self.k.VirtualQuery(addr, c.byref(mbi), c.sizeof(mbi)):
                break
            if mbi.state == 0x1000 and mbi.kind == 0x20000 and mbi.protect == 4:
                regions[mbi.allocation_base] += mbi.size
            addr = (mbi.base or 0) + mbi.size
        return dict(regions)

    def value(self, t, key, typ):
        v = typ()
        assert self.get(t, key, c.byref(v)) == 0, key
        return v.value

    def feed(self, t, b):
        self.write(t, b, len(b))

    def sizes(self, t, ids):
        g = self.value(t, 30, c.c_void_p)
        found = {}
        for i in ids:
            h = self.image(g, i)
            if h:
                sz = c.c_size_t()
                assert self.image_get(h, 8, c.byref(sz)) == 0
                pixels = GhosttyString()
                assert self.image_get(h, 7, c.byref(pixels)) == 0
                assert pixels.len == sz.value and pixels.ptr
                assert c.string_at(pixels.ptr, 1) == b"\x7f"
                found[str(i)] = sz.value
        return found

def measure(dll):
    assert c.sizeof(MBI) == 48 and c.sizeof(c.c_void_p) == 8
    assert hashlib.sha256(dll.read_bytes()).hexdigest() == DLL_SHA
    a = Native(dll)
    # Prime allocator and library initialization before the baseline.
    t = a.terminal()
    a.free(t)
    initial = a.regions()
    base_mem = a.memory()
    terms = []
    pages = []
    try:
        for count in (1, 10, 100):
            terms.extend(a.terminal() for _ in range(count-len(terms)))
            time.sleep(.15)
            pages.append({"terminals":count, "memory":a.memory(),
                          "new_committed_rw_private_regions_by_bytes":region_delta(initial,a.regions())})
    finally:
        for t in terms:
            a.free(t)
    time.sleep(.15)
    released = {"memory":a.memory(),"new_regions":region_delta(initial,a.regions())}
    t = a.terminal()
    samples = []
    try:
        limit = a.value(t,26,c.c_uint64)
        assert limit == 10_000_000
        for i in range(1,5):
            for b in image_commands(i,1000,1000):
                a.feed(t,b)
            found = a.sizes(t,range(1,i+1))
            samples.append({"submitted_id":i,"submitted_bytes":3_000_000,
                            "stored_expected_pixel_bytes":found,"total":sum(found.values()),
                            "memory":a.memory()})
            assert str(i) in found and found[str(i)] == 3_000_000
            assert sum(found.values()) <= limit
        assert [s["total"] for s in samples] == [3_000_000,6_000_000,9_000_000,9_000_000]
        a.feed(t,b"\x1b[?1049h")
        alt_limit=a.value(t,26,c.c_uint64)
        assert alt_limit == limit and not a.sizes(t,range(1,5))
        for i in range(5,8):
            for b in image_commands(i,1000,1000):
                a.feed(t,b)
        alt_images=a.sizes(t,range(5,8))
        assert sum(alt_images.values()) == 9_000_000
        both_screens_memory=a.memory()
        a.feed(t,b"\x1b[?1049l")
        primary_after_alt=a.sizes(t,range(1,5))
        assert primary_after_alt == samples[-1]["stored_expected_pixel_bytes"]
    finally:
        a.free(t)
    return {"dll_sha256":DLL_SHA,"baseline":base_mem,"pages":pages,"released":released,
            "image_limit_primary_bytes":limit,"image_limit_alt_bytes":alt_limit,
            "image_samples":samples,"alt_images":alt_images,
            "both_screens_memory":both_screens_memory,"primary_after_alt":primary_after_alt}

class Tests(unittest.TestCase):
    def test_chunks(self):
        chunks = list(image_commands(7, 1000, 1000))
        self.assertTrue(chunks[0].startswith(b"\x1b_Ga=t,f=24,s=1000,v=1000,i=7,m=1;"))
        self.assertTrue(chunks[-1].startswith(b"\x1b_Gm=0;"))
        import base64
        self.assertEqual(sum(len(base64.b64decode(c.split(b";",1)[1][:-2])) for c in chunks), 3000000)

    def test_regions(self):
        self.assertEqual(region_delta({1: 409600, 2: 123}, {1: 409600, 3: 409600}), {"409600": 1})


if __name__ == "__main__":
    if len(sys.argv) == 2 and sys.argv[1] == "--test":
        unittest.main(argv=[sys.argv[0]])
    else:
        assert len(sys.argv)==2, "usage: phase4-native-resource-probe.py DLL"
        print(json.dumps(measure(Path(sys.argv[1]).resolve()),indent=2))

