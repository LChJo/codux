"""Bounded Windows main-entry check. No UI interaction except owned WM_CLOSE."""
import _winapi
import ctypes as c
from ctypes import wintypes as w
import hashlib
import ipaddress
import json
import msvcrt
import os
from pathlib import Path
import subprocess
import sys
import time

import psutil

k = c.WinDLL('kernel32', use_last_error=True)
u = c.WinDLL('user32', use_last_error=True)


def api(dll, name, result, *args):
    func = getattr(dll, name)
    func.restype, func.argtypes = result, args
    return func


create_job = api(k, 'CreateJobObjectW', w.HANDLE, c.c_void_p, w.LPCWSTR)
set_job = api(k, 'SetInformationJobObject', w.BOOL, w.HANDLE, c.c_int, c.c_void_p, w.DWORD)
query_job = api(k, 'QueryInformationJobObject', w.BOOL, w.HANDLE, c.c_int, c.c_void_p, w.DWORD, c.c_void_p)
assign = api(k, 'AssignProcessToJobObject', w.BOOL, w.HANDLE, w.HANDLE)
terminate = api(k, 'TerminateJobObject', w.BOOL, w.HANDLE, w.UINT)
resume = api(k, 'ResumeThread', w.DWORD, w.HANDLE)
window_pid = api(u, 'GetWindowThreadProcessId', w.DWORD, w.HWND, c.POINTER(w.DWORD))
visible = api(u, 'IsWindowVisible', w.BOOL, w.HWND)
title = api(u, 'GetWindowTextW', c.c_int, w.HWND, w.LPWSTR, c.c_int)
post = api(u, 'PostMessageW', w.BOOL, w.HWND, w.UINT, w.WPARAM, w.LPARAM)
callback = c.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
enum = api(u, 'EnumWindows', w.BOOL, callback, w.LPARAM)


class BasicLimits(c.Structure):
    _fields_ = [('process_time', c.c_int64), ('job_time', c.c_int64),
                ('flags', w.DWORD), ('min_ws', c.c_size_t), ('max_ws', c.c_size_t),
                ('active_limit', w.DWORD), ('affinity', c.c_size_t),
                ('priority', w.DWORD), ('scheduling', w.DWORD)]


class ExtendedLimits(c.Structure):
    _fields_ = [('basic', BasicLimits), ('io', c.c_uint64 * 6),
                ('memory', c.c_size_t * 4)]


class Accounting(c.Structure):
    _fields_ = [('times', c.c_int64 * 4), ('faults', w.DWORD),
                ('total', w.DWORD), ('active', w.DWORD), ('terminated', w.DWORD)]


def check(ok):
    if not ok:
        raise c.WinError(c.get_last_error())


def log(event, **data):
    print(json.dumps(dict(event=event, utc=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()), **data)), flush=True)


class OwnedJob:
    def __init__(self):
        self.job = create_job(None, None)
        check(self.job)
        self.process = None
        self.pid = None
        limits = ExtendedLimits()
        limits.basic.flags = 0x2000  # JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE; no breakaway
        try:
            check(set_job(self.job, 9, c.byref(limits), c.sizeof(limits)))
            observed = ExtendedLimits()
            check(query_job(self.job, 9, c.byref(observed), c.sizeof(observed), None))
            assert observed.basic.flags == 0x2000
            log('job-established', flags=observed.basic.flags)
        except BaseException:
            _winapi.CloseHandle(self.job)
            raise

    def counts(self):
        a = Accounting()
        check(query_job(self.job, 1, c.byref(a), c.sizeof(a), None))
        return dict(total=a.total, active=a.active, terminated=a.terminated)

    def start(self, exe, args, env, cwd, logfile):
        # Assign a suspended process before it can execute any application code.
        with open(logfile, 'wb') as out, open(os.devnull, 'rb') as inp:
            hs = [msvcrt.get_osfhandle(f.fileno()) for f in (inp, out)]
            si = subprocess.STARTUPINFO(dwFlags=subprocess.STARTF_USESTDHANDLES,
                                        hStdInput=hs[0], hStdOutput=hs[1], hStdError=hs[1])
            for h in hs:
                os.set_handle_inheritable(h, True)
            try:
                self.process, thread, self.pid, _ = _winapi.CreateProcess(
                    str(exe), subprocess.list2cmdline([str(exe), *args]), None, None,
                    True, 0x4 | 0x8 | 0x400, env, str(cwd), si)
            finally:
                for h in hs:
                    os.set_handle_inheritable(h, False)
            try:
                if not assign(self.job, self.process):
                    error = c.WinError(c.get_last_error())
                    _winapi.TerminateProcess(self.process, 101)
                    _winapi.WaitForSingleObject(self.process, 5000)
                    raise error
                assert self.counts()['active'] == 1
                log('suspended-assigned', pid=self.pid, exe=str(exe), args=args, **self.counts())
                assert resume(thread) == 1
            finally:
                _winapi.CloseHandle(thread)

    def wait(self, seconds):
        if _winapi.WaitForSingleObject(self.process, int(seconds * 1000)) == _winapi.WAIT_OBJECT_0:
            return _winapi.GetExitCodeProcess(self.process)
        return None

    def close(self):
        try:
            counts = self.counts()
            log('cleanup-before', pid=self.pid, **counts)
            if counts['active']:
                log('forced-cleanup', pid=self.pid)
                check(terminate(self.job, 101))
                deadline = time.monotonic() + 10
                while self.counts()['active'] and time.monotonic() < deadline:
                    time.sleep(.1)
            counts = self.counts()
            log('cleanup-after', pid=self.pid, **counts)
            assert counts['active'] == 0
        finally:
            if self.process is not None:
                _winapi.CloseHandle(self.process)
            _winapi.CloseHandle(self.job)


def windows(pid):
    found = []

    @callback
    def visit(hwnd, unused):
        owner = w.DWORD()
        window_pid(hwnd, c.byref(owner))
        if owner.value == pid:
            text = c.create_unicode_buffer(512)
            title(hwnd, text, len(text))
            found.append(dict(hwnd=hwnd, pid=pid, visible=bool(visible(hwnd)), title=text.value))
        return True

    c.set_last_error(0)
    ok = enum(visit, 0)
    if not ok:
        # An empty enumerated desktop can return zero without a Win32 error.
        error = c.get_last_error()
        if error:
            raise c.WinError(error)
        log('enum-empty', pid=pid)
    return found


def sample(job):
    assert job.wait(0) is None, 'product exited early'
    counts = job.counts()
    log('job-sample', pid=job.pid, **counts)
    assert counts['total'] == 1 and counts['active'] == 1, 'unexpected child process'
    try:
        rows = psutil.Process(job.pid).net_connections(kind='inet')
    except (psutil.AccessDenied, psutil.NoSuchProcess) as exc:
        log('socket-sample-unavailable', reason=str(exc))
        return
    records = [dict(local=list(row.laddr), remote=list(row.raddr), status=row.status) for row in rows]
    log('socket-sample', pid=job.pid, rows=records)
    for row in rows:
        assert not row.raddr or ipaddress.ip_address(row.raddr.ip).is_loopback, 'unexpected non-loopback endpoint'


def run_parser(exe, root, env, cwd, name, expected):
    job = OwnedJob()
    try:
        logfile = root / f'{name}.log'
        job.start(exe, [str(root)], env, cwd, logfile)
        code = job.wait(15)
        log('parser-exit', name=name, code=code)
        contents = logfile.read_text(encoding='utf-8', errors='replace')
        assert code == expected, contents
        assert ('memory injection gate' if expected else 'PASS semantic gates, read-only') in contents, contents
        assert job.counts()['total'] == 1
    finally:
        job.close()


def main():
    root = Path(sys.argv[1]).resolve(strict=True)
    repo = Path(__file__).resolve().parent.parent
    assert root.parent == (repo / 'target').resolve() and root.name.startswith('t36-full-entry-')
    assert not (root / 'appdata').exists(), 'fresh execution root required'
    binary = (repo / 'target/debug/codux.exe').resolve(strict=True)
    identity = dict(line.split('=', 1) for line in (root / 'binary-identity.txt').read_text().splitlines() if '=' in line)
    digest = hashlib.file_digest(binary.open('rb'), 'sha256').hexdigest().upper()
    assert digest == identity['sha256'] and str(binary) == identity['binary']
    log('binary-verified', path=str(binary), sha256=digest)
    for name in ['home', 'appdata', 'localappdata', 'tmp', 'programdata', 'public', 'cwd', 'negative-appdata']:
        (root / name).mkdir()
    cwd = root / 'cwd'
    system = Path(os.environ['SystemRoot'])
    env = dict(SystemRoot=str(system), WINDIR=str(system), SystemDrive=system.drive,
               OS='Windows_NT', PATHEXT='.COM;.EXE;.BAT;.CMD', USERNAME='T36',
               PROCESSOR_ARCHITECTURE='AMD64', COMSPEC=str(system / 'System32/cmd.exe'),
               PATH=str(system / 'System32'), GIT_CONFIG_NOSYSTEM='1', GIT_TERMINAL_PROMPT='0',
               HTTP_PROXY='http://127.0.0.1:9', HTTPS_PROXY='http://127.0.0.1:9', ALL_PROXY='http://127.0.0.1:9')
    for key, name in [('HOME','home'), ('USERPROFILE','home'), ('APPDATA','appdata'),
                      ('LOCALAPPDATA','localappdata'), ('TEMP','tmp'), ('TMP','tmp'),
                      ('ProgramData','programdata'), ('ALLUSERSPROFILE','programdata'),
                      ('PUBLIC','public'), ('GIT_CONFIG_GLOBAL','empty-gitconfig')]:
        path = (root / name).resolve()
        assert path.is_relative_to(root)
        env[key] = str(path)
    (root / 'empty-gitconfig').touch()
    (root / 'environment.json').write_text(json.dumps(env, indent=2))
    settings = dict(terminalVtBackend='alacritty', language='english', sleepMode='off',
                    update=dict(enabled=False), remote=dict(isEnabled=False), wslEnabled=False,
                    pet=dict(enabled=False), ai=dict(providers=[], memory=dict(automaticInjectionEnabled=False, automaticExtractionEnabled=False)))
    support = root / 'appdata/Codux Dev'
    negative = root / 'negative-appdata/Codux Dev'
    for path in [support, negative]:
        path.mkdir()
    wrong = dict(settings, memory=settings['ai']['memory'], ai=dict(providers=[]))
    (negative / 'settings.json').write_text(json.dumps(wrong, indent=2))
    run_parser(root / 'settings-check.exe', root, dict(env, APPDATA=str(negative.parent)), cwd, 'parser-negative', 101)
    path = support / 'settings.json'
    path.write_text(json.dumps(settings, indent=2))
    run_parser(root / 'settings-check.exe', root, env, cwd, 'parser-positive', 0)
    assert list(support.iterdir()) == [path] and not list(cwd.iterdir()) and not list((root / 'home').iterdir())
    initial = path.read_bytes()
    (root / 'settings-before.json').write_bytes(initial)
    log('preflight-pass', cwd=str(cwd), support=str(support))
    job = OwnedJob()
    runtime_log = support / 'runtime-rust.log'
    try:
        job.start(binary, [], env, cwd, root / 'launch.log')
        deadline = time.monotonic() + 45
        hwnd = None
        while time.monotonic() < deadline:
            sample(job)
            ws = windows(job.pid)
            log('windows', windows=ws)
            txt = runtime_log.read_text(encoding='utf-8', errors='replace') if runtime_log.exists() else ''
            matches = [x for x in ws if x['visible'] and x['title'] == 'Codux Dev']
            if matches and all(token in txt for token in ('codux 2.1.5 launched os=windows', 'app_runtime_ready start projects=0 selected=none', 'app_runtime_ready finish', 'runtime background initialization start', 'runtime background initialization finish')):
                assert len(matches) == 1
                hwnd = matches[0]['hwnd']
                break
            time.sleep(1)
        assert hwnd is not None, 'missing main window or startup markers'
        log('startup-ready', pid=job.pid, hwnd=hwnd)
        begin = time.monotonic()
        while time.monotonic() - begin < 65:
            sample(job)
            time.sleep(1)
        sample(job)
        log('hold-pass', seconds=time.monotonic() - begin)
        ws = windows(job.pid)
        log('windows-before-close', windows=ws)
        assert any(x['hwnd'] == hwnd and x['visible'] and x['title'] == 'Codux Dev' for x in ws)
        owner = w.DWORD()
        window_pid(hwnd, c.byref(owner))
        assert owner.value == job.pid
        check(post(hwnd, 0x0010, 0, 0))
        log('wm-close-posted', pid=job.pid, hwnd=hwnd)
        code = job.wait(15)
        log('natural-exit', code=code, pid=job.pid)
        assert code == 0, 'WM_CLOSE failed or timed out'
        assert job.counts()['active'] == 0 and job.counts()['total'] == 1
    finally:
        job.close()
    assert not (support / 'remote-controllers.json').exists()
    log('settings-after', same_bytes=path.read_bytes() == initial)
    (root / 'settings-after.json').write_bytes(path.read_bytes())
    run_parser(root / 'settings-check.exe', root, env, cwd, 'parser-after', 0)
    files = sorted(str(f.relative_to(root)) for f in root.rglob('*') if f.is_file())
    (root / 'file-inventory.json').write_text(json.dumps(files, indent=2))
    log('complete-pass')


if __name__ == '__main__':
    main()
