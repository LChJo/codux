"""Each case uses a fresh Python process and separate stdout/stderr/exit files."""
import argparse
import subprocess
import sys
from pathlib import Path

root = Path(__file__).resolve().parent
parser = argparse.ArgumentParser()
parser.add_argument('--prefix', required=True)
args = parser.parse_args()
assert args.prefix.isalnum(), 'use an alphanumeric run prefix'

cases = [('unit', 'test_ledger.py', []), ('controls', 'probe.py', ['--controls'])]
for limit, count in [(500, 600), (2000, 2600)]:
    cases.append((f'short-{limit}', 'probe.py', ['--limit', str(limit), '--page', '573', '--count', str(count)]))
for limit in (500, 2000):
    for page in (573, 65535):
        opts = ['--limit', str(limit), '--page', str(page)]
        if limit == 500:
            opts.append('--lifecycle')
        cases.append((f'{limit}-{page}', 'probe.py', opts))

failed = False
for name, script, opts in cases:
    stem = root / (args.prefix + '-' + name)
    stdout, stderr, status = (Path(str(stem) + suffix) for suffix in ('.log', '.stderr.log', '.exit'))
    assert not any(p.exists() for p in (stdout, stderr, status)), 'refuse to overwrite evidence'
    with stdout.open('xb') as out, stderr.open('xb') as err:
        result = subprocess.run([sys.executable, '-B', '-u', str(root / script), *opts], stdout=out, stderr=err)
    status.write_text(str(result.returncode) + '\n', encoding='ascii')
    print(name, result.returncode, flush=True)
    failed |= result.returncode != 0
sys.exit(int(failed))
