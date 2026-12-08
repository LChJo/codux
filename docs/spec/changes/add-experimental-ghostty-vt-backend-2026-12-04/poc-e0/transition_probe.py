"""Additional budget, atomic scroll, and formatter observations."""
from probe import *


def sample_budget(cols, rows, logical, p, count):
    cap = logical + p - 1
    with Terminal(cols, rows, cap) as t:
        lows, prev, drops = [], 0, []
        for i in range(count):
            t.feed(b'X\r\n')
            h = t.value(15)
            if i+1 >= logical+rows-1: lows.append(h)
            if h < prev: drops.append((i+1, prev, h))
            prev = h
        print('BUDGET', cols, rows, 'L/N/P', logical, cap, p, 'readback', t.read(34), t.read(35), 'H/min', h, min(lows), 'drops', drops, 'pages', t.pages())
        hypothesis('line-only-budget-sample', min(lows) >= logical)


def transition():
    with Terminal(80, 4, 1072) as t:
        t.feed(b'X\r\n' * 1800)
        print('TRANSITION before', t.value(15), t.pages())
        t.size(8, 4)
        print('TRANSITION resize', t.value(15), t.pages())
        prev, drops = t.value(15), []
        for i in range(12000):
            t.feed(b'X\r\n')
            h = t.value(15)
            if h < prev: drops.append((i+1, prev, h))
            prev = h
        print('TRANSITION post-feed', t.read(34), t.read(35), h, 'drops', drops, 'pages', t.pages())
        hypothesis('80-column-N-after-narrowing', all(h >= 500 for _, _, h in drops))
    with Terminal(80, 800, 1072) as t:
        t.feed(b'X\r\n' * 1800)
        print('ATOMIC_SU before', t.value(15), t.pages())
        t.feed(b'\x1b[800')
        print('ATOMIC_SU prefix', t.value(15), t.value(38, B))
        t.feed(b'S')
        print('ATOMIC_SU final-byte', t.value(15), t.value(38, B), t.pages())


fmt_new = bind('formatter_terminal_new', [P, C.POINTER(P), P])
fmt_opt = bind('formatter_set', [P, I, P])
fmt_buf = bind('formatter_format_buf', [P, P, Z, C.POINTER(Z)])
fmt_free = bind('formatter_free', [P], None)


def format_vt(t):
    f = P()
    ok(fmt_new(None, C.byref(f), t.t))
    try:
        for key, v in ((1, I(1)), (3, B(False)), (5, U32(0xfff))):
            ok(fmt_opt(f, key, C.byref(v)))
        n = Z()
        assert fmt_buf(f, None, 0, C.byref(n)) == -3
        b = C.create_string_buffer(n.value)
        ok(fmt_buf(f, b, len(b), C.byref(n)))
        return b.raw[:n.value]
    finally:
        fmt_free(f)


def state():
    with Terminal(8, 4, 1072) as a, Terminal(8, 4, 1072) as b:
        for t, saved in ((a, b'\x1b[1;2H\x1b[31m'), (b, b'\x1b[3;4H\x1b[32m')):
            t.feed(saved + b'\x1b7\x1b[0m\x1b[4;5H')
        fa, fb = format_vt(a), format_vt(b)
        print('SAVED_COLLISION pre', a.cursor(), b.cursor(), 'full formatter equal', fa == fb, 'bytes', len(fa), len(fb))
        assert fa == fb and a.cursor() == b.cursor()
        for t in (a, b): t.feed(b'\x1b8')
        print('SAVED_COLLISION post', a.cursor(), b.cursor())
        hypothesis('formatter-encodes-saved-state', a.cursor() == b.cursor())
    with Terminal(8, 4, 1072) as t:
        t.option(35, Mode(1049, True))
        print('MODE_RAW_1049', t.mode(1049), 'screen', t.value(6, I))
        t.option(35, Mode(1049, False))
        t.feed(b'\x1b[?1049h')
        print('MODE_VT_1049', t.mode(1049), 'screen', t.value(6, I))
    with Terminal(8, 4, 1072) as a, Terminal(8, 4, 1072) as b:
        a.feed(b'12345678')
        vt = format_vt(a)
        b.feed(vt)
        print('FORMAT pending-wrap', a.cursor(), b.cursor(), 'rows equal', [a.row(y, 8) for y in range(4)] == [b.row(y, 8) for y in range(4)])
        print('FORMAT pending-wrap bytes', repr(vt))
    with Terminal(8, 4, 1072) as a, Terminal(8, 4, 1072) as b:
        a.feed(b'\x1b[2;3r\x1b[?6h\x1b[1;2H\x1b[31m')
        vt = format_vt(a)
        b.feed(vt)
        print('FORMAT margins/style', a.cursor(), b.cursor(), a.mode(6), b.mode(6), 'DECSTBM', b'\x1b[2;3r' in vt)
        for t in (a, b):
            v = (C.c_uint8 * 16)()
            ok(get(t.t, 10, C.byref(v)))
            print('CURRENT_STYLE', bytes(v).hex())


if __name__ == '__main__':
    for args in [(1, 4, 500, 23218, 49000), (8, 4, 2000, 5160, 15000), (215, 24, 500, 215, 1200), (1024, 80, 500, 45, 1200), (1, 4, 500, 65535, 90000)]:
        sample_budget(*args)
    transition()
    state()
    print('TRANSITION PROBE COMPLETE')
