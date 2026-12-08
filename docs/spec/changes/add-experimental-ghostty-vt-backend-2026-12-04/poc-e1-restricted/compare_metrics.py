"""Compare matched archived runs; no performance threshold or gate decision."""
import argparse
import json
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument('--prefix', required=True)
args = parser.parse_args()
assert args.prefix.isalnum()
root = Path(__file__).resolve().parent


def read(limit, page):
    stem = root / f'{args.prefix}-{limit}-{page}'
    assert Path(str(stem) + '.exit').read_text().strip() == '0'
    records = [json.loads(line.removeprefix('METRICS ')) for line in Path(str(stem) + '.log').read_text().splitlines()
               if line.startswith('METRICS ')]
    assert len(records) == 1
    r = records[0]
    assert (r['limit'], r['page'], r['logical'], r['writes']) == (limit, page, limit, 80000)
    return r


for limit in (500, 2000):
    geometry, conservative = read(limit, 573), read(limit, 65535)
    extra = (conservative['rss_after_feed'] - geometry['rss_after_feed']) / 1048576
    print('HYPOTHESIS global-budget-no-extra-rss', 'HOLDS_SAMPLE' if extra <= 0 else 'COUNTEREXAMPLE',
          'L', limit, 'extra_working_set_MiB', round(extra, 2), flush=True)
    print('THROUGHPUT rows/s geometry/global', geometry['rows_per_s'], conservative['rows_per_s'])
    print('SNAPSHOT p50/p95 ms geometry/global', geometry['snapshot_p50_ms'], geometry['snapshot_p95_ms'],
          conservative['snapshot_p50_ms'], conservative['snapshot_p95_ms'])
