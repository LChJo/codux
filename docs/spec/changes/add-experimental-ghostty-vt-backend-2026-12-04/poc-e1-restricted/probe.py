"""Fixed 80x4 numbered hard-line fixtures; no product or native writes."""
import argparse
import ctypes as C
import hashlib
import json
import statistics
import sys
import time
from collections import deque
from pathlib import Path

from ledger import Ledger, budget

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / 'poc-e0'))
from probe import Terminal, INSTALL, bind, ok, Ref, cell, hypothesis, Z, B, P, I

COLS, ROWS = 80, 4
U64 = C.c_uint64
grid_cell = bind('grid_ref_cell', [C.POINTER(Ref), C.POINTER(U64)])
grid_row = bind('grid_ref_row', [C.POINTER(Ref), C.POINTER(U64)])
grid_style = bind('grid_ref_style', [C.POINTER(Ref), P])
cell_get = bind('cell_get', [U64, I, P])
row_get = bind('row_get', [U64, I, P])

for name, expected in {
    'lib/ghostty-vt.lib': '718a83dc52aeb5a4b4638c4fedee6010956783a4c2b28151d39729f0c1c2b227',
    'include/ghostty/vt/terminal.h': '13dbd0b137a5503d9c842a67b4850e4a1d64d88ba28d77e1f31dc1e62679eae7',
    'include/ghostty/vt/grid_ref.h': '3618e00e9d1637481b0662f327b5363783d6fcc0f1fbd16fc6e0a32247198d31',
    'include/ghostty/vt/grid_ref_tracked.h': '57cdc4f349de150a944d4dd7b6f17bf604b15d8368563102f577253098482e5a',
}.items():
    assert hashlib.sha256((INSTALL / name).read_bytes()).hexdigest() == expected


def fixture(i):
    assert 0 <= i < 100000
    return f'{i:05d}\u754c'


def full_row(t, y):
    r = t.ref(0, y)
    raw = U64()
    ok(grid_row(C.byref(r), C.byref(raw)))
    flags = []
    for k in (1, 2):
        b = B()
        ok(row_get(raw, k, C.byref(b)))
        flags.append(b.value)
    cells = []
    for x in range(COLS):
        r = t.ref(x, y)
        c, width, style = U64(), I(), (C.c_ubyte * 16)()
        ok(grid_cell(C.byref(r), C.byref(c)))
        ok(cell_get(c, 3, C.byref(width)))
        ok(grid_style(C.byref(r), style))
        cells.append((cell(r), width.value, bytes(style)))
    return tuple(flags), tuple(cells)


def expected_row(i):
    chars = [] if i is None else [(c, 0) for c in fixture(i)[:5]] + [('\u754c', 1), ('', 2)]
    chars += [('', 0)] * (COLS - len(chars))
    return (False, False), tuple((c, w, bytes(16)) for c, w in chars)


def text(row):
    return ''.join(c for c, w, _ in row[1] if w != 2)


def view(t, ledger, logical_rows):
    h = t.value(15)
    return [full_row(t, ledger.physical(y, h)) for y in logical_rows]


def copy_selection(t, ledger, first, last):
    h = t.value(15)
    return '\n'.join(''.join(c for c, w, _ in full_row(t, ledger.physical(y, h))[1][a:b] if w != 2)
                     for y, a, b in ledger.selection(first, last, COLS))


class Case:
    def __init__(self, t, limit, page):
        self.t, self.page = t, page
        self.l = Ledger(ROWS, limit)
        self.active = deque([None] * ROWS)
        self.oracle = deque()
        self.previous = 0
        self.drops = 0
        self.min_saturated = None
        self.max_loss = 0
        self.checks = 0

    def feed(self):
        i = self.l.writes
        self.t.feed((fixture(i) + '\r\n').encode())
        # Independent oracle models the physical active grid, including initial blanks.
        self.active[-1 if i >= ROWS - 1 else i] = i
        if i >= ROWS - 1:
            self.oracle.append(self.active.popleft())
            self.active.append(None)
        while len(self.oracle) > self.l.limit:
            self.oracle.popleft()
        self.l.advance()
        h = self.t.value(15)
        assert self.t.value(14) == h + ROWS
        assert self.t.cursor() == (0, min(i + 1, ROWS - 1), False)
        assert self.l.count == len(self.oracle)
        self.l.physical(self.l.count, h)
        if self.previous + 1 > h and i >= ROWS - 1 and self.l.limit:
            loss = self.previous + 1 - h
            assert loss <= self.page, (loss, self.page)
            self.drops += 1
            self.max_loss = max(self.max_loss, loss)
            if self.oracle:
                assert self.t.row(self.l.physical(0, h), 5) == fixture(self.oracle[0])[:5]
        if self.l.limit and self.l.count == self.l.limit:
            self.min_saturated = h if self.min_saturated is None else min(h, self.min_saturated)
        self.previous = h

    def cap(self, limit, clear=False):
        # Clear affects history only; live active rows remain eligible to scroll later.
        if clear or not limit:
            self.t.option(28, Z(0))
            assert self.t.read(34) == (0, 0) and self.t.value(15) == 0
            self.oracle.clear()
            self.l.clear_history()
        self.t.option(29, Z(budget(limit, self.page)))
        self.t.option(28, Z(-1 if limit else 0))
        self.l.set_limit(limit)
        while len(self.oracle) > limit:
            self.oracle.popleft()
        assert self.t.read(34) == ((-4, 0) if limit else (0, 0))
        assert self.t.read(35) == (0, budget(limit, self.page))
        self.previous = self.t.value(15)
        self.l.physical(self.l.count, self.previous)
        self.verify('cap-change')

    def verify(self, label):
        expected = list(self.oracle) + list(self.active)
        n = len(self.oracle)
        actual = view(self.t, self.l, range(n + ROWS))
        assert actual == [expected_row(i) for i in expected], label
        # History export and selection/copy consume the same physical mapping.
        export = '\n'.join(map(text, view(self.t, self.l, range(n))))
        assert export == '\n'.join(fixture(i) for i in self.oracle)
        assert len(export) <= 200000
        h = self.t.value(15)
        for offset in range(n + 1):
            for overscan in (0, 2):
                top = n - offset
                a, b = max(0, top - overscan), min(n + ROWS, top + ROWS + overscan)
                assert [self.l.physical(y, h) for y in self.l.window(offset, overscan)] == list(range(h - n + a, h - n + b))
        for offset in (0, 1, n // 2, n, n + 100):
            for overscan in (0, 2):
                top = n - min(offset, n)
                a, b = max(0, top - overscan), min(n + ROWS, top + ROWS + overscan)
                ids = self.l.window(offset, overscan)
                assert list(ids) == list(range(a, b))
                assert view(self.t, self.l, ids) == actual[a:b]
                assert '\n'.join(map(text, view(self.t, self.l, ids))) == '\n'.join(map(text, actual[a:b]))
        for y in range(n, n + ROWS):
            for x in (0, 5, 6, 79):
                ax, ay = self.l.active_input(y, x, COLS)
                assert ax == x and ay == y - n
                assert cell(self.t.ref(ax, ay, 0)) == actual[y][1][x][0]
        if n:
            assert copy_selection(self.t, self.l, (0, 5), (0, 6)) == '\u754c'
            assert copy_selection(self.t, self.l, (n - 1, 5), (n, 2)) == '\u754c\n' + fixture(self.active[0])[:3]
            try:
                self.l.active_input(n - 1, 0, COLS)
            except ValueError:
                pass
            else:
                raise AssertionError('history accepted as input coordinate')
        self.checks += 1
        print('VERIFY', label, 'writes', self.l.writes, 'H', self.t.value(15), 'L', self.l.limit,
              'logical', n, 'first/last', (self.oracle[0], self.oracle[-1]) if n else None,
              'limits', self.t.read(34), self.t.read(35), 'export_chars', len(export), flush=True)


class ProcessMemory(C.Structure):
    _fields_ = [('cb', C.c_ulong), ('faults', C.c_ulong)] + [(name, Z) for name in
        ('peak_ws', 'ws', 'quota_peak_paged', 'quota_paged', 'quota_peak_nonpaged', 'quota_nonpaged', 'pagefile', 'peak_pagefile')]


def rss():
    kernel = C.WinDLL('kernel32', use_last_error=True)
    kernel.GetCurrentProcess.restype = P
    psapi = C.WinDLL('psapi', use_last_error=True)
    psapi.GetProcessMemoryInfo.argtypes = [P, C.POINTER(ProcessMemory), C.c_ulong]
    psapi.GetProcessMemoryInfo.restype = B
    m = ProcessMemory()
    m.cb = C.sizeof(m)
    assert psapi.GetProcessMemoryInfo(kernel.GetCurrentProcess(), C.byref(m), m.cb)
    return m.ws, m.peak_ws


def main(limit, page, count, lifecycle):
    baseline, _ = rss()
    with Terminal(COLS, ROWS, budget(limit, page)) as t:
        c = Case(t, limit, page)
        start = time.perf_counter()
        for _ in range(count):
            c.feed()
        seconds = time.perf_counter() - start
        after, peak = rss()
        h = t.value(15)
        spans = t.pages()
        assert c.l.count == limit
        if count - ROWS + 1 > budget(limit, page):
            assert c.drops > 0
        assert all(n <= page for n, _ in spans)
        times = []
        for _ in range(30):
            start = time.perf_counter_ns()
            view(t, c.l, c.l.window(0, 2))
            times.append((time.perf_counter_ns() - start) / 1e6)
        start = time.perf_counter()
        c.verify('saturated')
        verification_ms = (time.perf_counter() - start) * 1000
        print('METRICS', json.dumps(dict(limit=limit, page=page, cap=budget(limit, page), writes=count,
              H=h, logical=c.l.count, min_saturated=c.min_saturated, drops=c.drops, max_loss=c.max_loss,
              max_page=max(n for n, _ in spans), rss_baseline=baseline, rss_after_feed=after, rss_peak_feed=peak,
              feed_s=seconds, rows_per_s=count/seconds, bytes_per_s=count*10/seconds,
              snapshot_p50_ms=statistics.median(times), snapshot_p95_ms=sorted(times)[28], verify_ms=verification_ms)), flush=True)
        hypothesis('budget-and-exact-tail', True, 'bounded fixture', limit, page)
        if lifecycle:
            c.cap(200)
            c.cap(500)
            for _ in range(35): c.feed()
            c.verify('raise-and-feed')
            c.cap(0)
            for _ in range(20): c.feed()
            c.verify('zero-feed')
            c.cap(500)
            for _ in range(10): c.feed()
            c.verify('zero-raise-and-feed')
            c.cap(500, clear=True)
            for _ in range(10): c.feed()
            c.verify('clear-and-feed')
            hypothesis('no-history-resurrection', True, 'cap decrease, zero, clear')


def controls():
    for limit, native_cap, byte_cap, count in [(500, 500, None, 600), (2000, 2572, 400000, 4600)]:
        with Terminal(COLS, ROWS, native_cap, byte_cap) as t:
            l = Ledger(ROWS, limit)
            for i in range(count):
                t.feed((fixture(i) + '\r\n').encode())
                l.advance()
            h = t.value(15)
            hypothesis('insufficient-budget-still-has-L', h >= limit, 'H', h, 'L', limit, 'limits', t.read(34), t.read(35))
            assert h < limit
            try:
                l.physical(0, h)
            except ValueError as exc:
                print('EXPECTED_REJECTION', str(exc), flush=True)
            else:
                raise AssertionError('short history accepted')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--limit', type=int, choices=(500, 2000))
    parser.add_argument('--page', type=int, choices=(573, 65535))
    parser.add_argument('--count', type=int, default=80000)
    parser.add_argument('--lifecycle', action='store_true')
    parser.add_argument('--controls', action='store_true')
    args = parser.parse_args()
    try:
        if args.controls:
            controls()
        else:
            assert args.limit and args.page
            main(args.limit, args.page, args.count, args.lifecycle)
    except (AssertionError, ValueError) as exc:
        hypothesis('restricted-prototype', False, repr(exc))
        raise
