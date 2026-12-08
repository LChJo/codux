"""Synthetic Windows x64 observations against the archived 1.0.2 C ABI."""
import ctypes as C
import hashlib
import itertools
import platform
from pathlib import Path

INSTALL = Path(__file__).resolve().parent.parent / 'poc-windows/reproduction-20261206/install'
DLL = INSTALL / 'bin/ghostty-vt.dll'
EXPECTED = 'ac07aa2bb9185b9e0c00e5ee02abfa37a9b50eeb2a74002d764c157b1b6664a6'
assert hashlib.sha256(DLL.read_bytes()).hexdigest() == EXPECTED
assert C.sizeof(C.c_void_p) == 8 and platform.system() == 'Windows'
print('platform', platform.platform(), platform.machine(), 'python', platform.python_version(), flush=True)
for p in (DLL, INSTALL / 'lib/ghostty-vt.lib', *(INSTALL / 'include/ghostty/vt' / f for f in ('terminal.h', 'grid_ref.h', 'grid_ref_tracked.h', 'point.h', 'modes.h'))):
    print('sha256', hashlib.sha256(p.read_bytes()).hexdigest(), p.name)
lib = C.CDLL(str(DLL))
P, Z, U16, U32, B, I = C.c_void_p, C.c_size_t, C.c_uint16, C.c_uint32, C.c_bool, C.c_int


class Coordinate(C.Structure):
    _fields_ = [('x', U16), ('y', U32)]


class Value(C.Union):
    _fields_ = [('coordinate', Coordinate), ('padding', C.c_uint64 * 2)]


class Point(C.Structure):
    _fields_ = [('tag', I), ('value', Value)]


class Ref(C.Structure):
    _fields_ = [('node', P), ('x', U16), ('y', U16)]


class Mode(C.Structure):
    _fields_ = [('mode', U16), ('value', B)]


class Stop(C.Structure):
    _fields_ = [('size', Z), ('consumed', Z), ('reached', U32), ('kind', I), ('introducer', I), ('end', I), ('byte', C.c_uint8)]


assert (C.sizeof(Point), C.sizeof(Ref), C.sizeof(Mode), C.sizeof(Stop)) == (24, 16, 4, 40)


def bind(name, args, result=I):
    f = getattr(lib, 'ghostty_' + name)
    f.argtypes, f.restype = args, result
    return f


new = bind('terminal_new', [P, C.POINTER(P), U16, U16])
free = bind('terminal_free', [P], None)
setopt = bind('terminal_set', [P, I, P])
get = bind('terminal_get', [P, I, P])
write = bind('terminal_vt_write', [P, C.c_char_p, Z], None)
until = bind('terminal_vt_write_until', [P, C.c_char_p, Z, U32, C.POINTER(Stop)])
resize = bind('terminal_resize', [P, U16, U16, U32, U32])
grid = bind('terminal_grid_ref', [P, Point, C.POINTER(Ref)])
graphemes = bind('grid_ref_graphemes', [C.POINTER(Ref), C.POINTER(U32), Z, C.POINTER(Z)])
track = bind('terminal_grid_ref_track', [P, Point, C.POINTER(P)])
track_free = bind('tracked_grid_ref_free', [P], None)
track_has = bind('tracked_grid_ref_has_value', [P], B)
track_point = bind('tracked_grid_ref_point', [P, I, C.POINTER(Coordinate)])
track_snapshot = bind('tracked_grid_ref_snapshot', [P, C.POINTER(Ref)])


def ok(rc):
    assert rc == 0, rc


def point(x, y, tag=2):
    return Point(tag, Value(coordinate=Coordinate(x, y)))


def cell(ref):
    buf, n = (U32 * 32)(), Z()
    ok(graphemes(C.byref(ref), buf, len(buf), C.byref(n)))
    return ''.join(chr(c) for c in buf[:n.value])


class Terminal:
    def __init__(self, cols, rows, cap=None, bytecap=None):
        self.t, self.tracks = P(), []
        ok(new(None, C.byref(self.t), cols, rows))
        self.cols, self.rows = cols, rows
        self.option(28, Z(-1 if bytecap is None else bytecap))
        self.option(29, Z(-1 if cap is None else cap))
        self.option(41, B(False))
        assert self.read(34) == ((-4, 0) if bytecap is None else (0, bytecap))
        assert self.read(35) == ((-4, 0) if cap is None else (0, cap))

    def __enter__(self): return self
    def __exit__(self, *args):
        for ref in self.tracks: track_free(ref)
        free(self.t)

    def option(self, key, value): ok(setopt(self.t, key, C.byref(value)))
    def read(self, key, typ=Z):
        v = typ()
        return get(self.t, key, C.byref(v)), v.value

    def value(self, key, typ=Z):
        rc, v = self.read(key, typ)
        ok(rc)
        return v

    def feed(self, data):
        write(self.t, data, len(data))
        assert not self.value(33, B), 'VT processing error'

    def ref(self, x, y, tag=2):
        r = Ref()
        ok(grid(self.t, point(x, y, tag), C.byref(r)))
        return r

    def row(self, y, width=6, tag=2):
        return ''.join(cell(self.ref(x, y, tag)) or ' ' for x in range(min(self.cols, width)))

    def pages(self):
        # Compare node tokens only within this unchanged grid. Never retain a token.
        total, hist = self.value(14), self.value(15)
        assert total == hist + self.rows
        groups = []
        for _, rows in itertools.groupby(range(total), key=lambda y: self.ref(0, y).node):
            groups.append(sum(1 for _ in rows))
        assert sum(groups) == total
        start = 0
        spans = []
        for n in groups:
            spans.append((n, max(0, min(n, hist-start))))
            start += n
        return spans  # (used rows, history rows); active overlap visible

    def pin(self, x, y, tag=2):
        p = P()
        ok(track(self.t, point(x, y, tag), C.byref(p)))
        self.tracks.append(p)
        return p

    def observe(self, p):
        c, r = Coordinate(), Ref()
        rc = track_point(p, 2, C.byref(c))
        rs = track_snapshot(p, C.byref(r))
        return (bool(track_has(p)), rc, (c.x, c.y) if rc == 0 else None, rs, cell(r) if rs == 0 else None)

    def size(self, cols, rows):
        ok(resize(self.t, cols, rows, 8, 16))
        self.cols, self.rows = cols, rows
        assert (self.value(1, U16), self.value(2, U16)) == (cols, rows)

    def cursor(self): return (self.value(3, U16), self.value(4, U16), self.value(5, B))
    def mode(self, n):
        mode = Mode(n, False)
        ok(get(self.t, 37, C.byref(mode)))
        return mode.value


def numbered(n): return f'{n:05d}\r\n'.encode()


def hypothesis(name, result, *details):
    print('HYPOTHESIS', name, 'HOLDS_SAMPLE' if result else 'COUNTEREXAMPLE', *details, flush=True)


def geometry():
    for c, r, lines in [(1, 4, 50000), (8, 4, 12000), (80, 4, 1800), (215, 24, 700), (1024, 80, 250), (65535, 2, 220), (80, 800, 1800)]:
        with Terminal(c, r) as t:
            t.feed(b'X\r\n' * lines)
            spans = t.pages()
            print('GEOMETRY', c, r, 'lines', lines, 'limits', t.read(34), t.read(35), 'H', t.value(15), 'page/Hist', spans, flush=True)
            assert all(0 < n <= 65535 for n, _ in spans)
    with Terminal(80, 4) as t:
        for i in range(1800):
            # Unique RGB style and URI per row, with a combining mark.
            t.feed(f'\x1b[38;2;{i%256};{i//256};17m\x1b]8;;https://example.invalid/{i}\x1b\\X\u0301\x1b]8;;\x1b\\\x1b[0m\r\n'.encode())
        print('STYLED 80x4', 'H', t.value(15), 'page/Hist', t.pages(), flush=True)
        for c, r in [(8, 40), (1024, 80), (16, 4), (80, 4)]:
            t.size(c, r)
            print('STYLED_RESIZE', c, r, 'H', t.value(15), 'page/Hist', t.pages(), flush=True)


def retention():
    for cap, count in [(500, 600), (1072, 3600), (2572, 4600)]:
        with Terminal(80, 4, cap) as t:
            lo, previous, drops = None, 0, []
            for i in range(count):
                t.feed(numbered(i))
                h = t.value(15)
                if h < previous:
                    drops.append((i+1, previous, h, previous+1-h))
                logical = 500 if cap <= 1072 else 2000
                if i+1 >= logical+3:
                    lo = h if lo is None else min(lo, h)
                previous = h
            print('RETENTION', cap, 'limits', t.read(34), t.read(35), 'H', h, 'min_after_L', lo, 'drops', drops, 'page/Hist', t.pages(), 'first/last', t.row(0), t.row(h-1), flush=True)
            hypothesis('80col-cap-'+str(cap), lo >= logical, 'L', logical)
            # Check the numbered logical suffix including order, not just count.
            if h >= logical:
                assert all(t.row(y, 5) == f'{count-3-logical+y-(h-logical):05d}' for y in range(h-logical, h))
    for cap_bytes in [0, 1, 400000, 1000000]:
        with Terminal(80, 4, 2572, cap_bytes) as t:
            t.feed(b''.join(numbered(i) for i in range(4600)))
            print('BYTE_CAP', t.read(34), t.read(35), 'H', t.value(15), 'page/Hist', t.pages(), flush=True)
            hypothesis('byte-cap-L2000', t.value(15) >= 2000, cap_bytes)
    with Terminal(80, 4, 2572) as t:
        t.feed(b''.join(numbered(i) for i in range(4600)))
        old = t.value(15)
        print('MULTIPAGE before', old, t.pages())
        t.option(29, Z(500))
        print('MULTIPAGE lowered', t.read(35), t.value(15), t.pages())
        t.option(29, Z(2572))
        print('MULTIPAGE raised', t.read(35), t.value(15), t.pages())
        for c, r in [(8, 4), (16, 800), (80, 4)]:
            t.size(c, r)
            print('CAPPED_RESIZE', c, r, t.read(34), t.read(35), t.value(15), t.pages())


def identity_partial():
    with Terminal(80, 4, 500) as t:
        t.feed(b'AAA\r\nBBB\r\nCCC\r\nDDD')
        p = t.pin(0, 1)
        print('PIN initial', t.observe(p))
        t.feed(b'\x1b[2;1HZZZ')
        after = t.observe(p)
        hypothesis('pin-identifies-content', after[-1] == 'B', after)
        t.feed(b'\x1b[1;1H\x1b[M')
        print('PIN delete-line', t.observe(p), 'rows', [t.row(y) for y in range(4)])
        t.feed(b'\x1b[4;1H' + b'X\r\n' * 600)
        print('PIN evicted', t.observe(p), 'H', t.value(15))
    with Terminal(80, 4, 500) as t:
        data = b''.join(numbered(i) for i in range(6000))
        assert len(data) < 65536
        p = t.pin(0, 0)
        stop = Stop(C.sizeof(Stop))
        rc = until(t.t, data, len(data), 1, C.byref(stop))
        print('UNTIL GROUND', rc, stop.consumed, stop.reached)
        assert (rc, stop.consumed, stop.reached) == (0, 0, 1)
        rc = until(t.t, data, len(data), 126, C.byref(stop))
        print('UNTIL STRING boundaries', rc, stop.consumed, stop.reached, 'H', t.value(15), 'first', t.row(0), 'pin', t.observe(p))
        assert (rc, stop.consumed, stop.reached) == (-4, len(data), 0)
        assert not t.value(33, B)
        hypothesis('one-chunk-preserves-all-scrolled', t.value(15) == 5997, 'bytes', len(data), 'H', t.value(15))


def modes():
    with Terminal(8, 4, 1072) as t:
        for n in (1, 6, 7, 25, 1000, 1006, 2004, 4|0x8000):
            before = t.mode(n)
            t.option(35, Mode(n, not before))
            after = t.mode(n)
            t.option(35, Mode(n, before))
            print('MODE', n, before, after, t.mode(n))
            assert after != before and t.mode(n) == before
        t.feed(b'12345678')
        print('PENDING', t.cursor())
        assert t.cursor() == (7, 0, True)
        t.feed(b'\x1b[1;8H')
        print('CUP same coordinates', t.cursor())
        assert t.cursor() == (7, 0, False)
        t.feed(b'\x1b[2;3H\x1b[31m\x1b7\x1b[4;5H\x1b[32m')
        print('SAVED before restore', t.cursor())
        t.feed(b'\x1b8')
        print('SAVED after restore', t.cursor())
        t.feed(b'\x1b[2;3r\x1b[?6h\x1b[1;1H')
        print('MARGINS origin', t.mode(6), t.cursor())
        p = t.pin(0, 0)
        t.feed(b'\x1b[?1049hALT')
        print('ALT', t.value(6, I), t.cursor(), t.row(0, 3), 'primary pin', t.observe(p))
        t.feed(b'\x1b[?1049l')
        print('PRIMARY', t.value(6, I), t.cursor(), 'pin', t.observe(p))
        t.feed(b'\x1b[')
        print('PARTIAL CSI ground', t.value(38, B))
        t.feed(b'0m')
        print('COMPLETED CSI ground', t.value(38, B))
        t.size(16, 5)
        print('RESIZE cursor', t.cursor(), 'origin', t.mode(6), 'px', t.value(16, U32), t.value(17, U32), 'pages', t.pages())


if __name__ == '__main__':
    for test in (geometry, retention, identity_partial, modes):
        print('SECTION', test.__name__, flush=True)
        test()
    print('PROBE COMPLETE (hypothesis counterexamples are evidence, not gate passes)', flush=True)
