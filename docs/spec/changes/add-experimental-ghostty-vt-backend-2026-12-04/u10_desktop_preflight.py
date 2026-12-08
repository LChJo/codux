import json, os, ctypes as c
from pathlib import Path
import psutil
from u10_supplement_run import sha
root=Path.cwd()
p=root/"target/t44-release-smoke/stage-on/Codux.exe"
dll=p.with_name("ghostty-vt.dll")
k=c.WinDLL("kernel32",use_last_error=True)
u=c.WinDLL("user32",use_last_error=True)
k.ProcessIdToSessionId.argtypes=[c.c_uint32,c.POINTER(c.c_uint32)]
session=c.c_uint32()
assert k.ProcessIdToSessionId(os.getpid(),c.byref(session))
u.OpenInputDesktop.argtypes=[c.c_uint32,c.c_int,c.c_uint32]
u.OpenInputDesktop.restype=c.c_void_p
u.CloseDesktop.argtypes=[c.c_void_p]
h=u.OpenInputDesktop(0,False,1)
err=c.get_last_error() if not h else None
if h: u.CloseDesktop(h)
print(json.dumps({"profile":"desktop-preflight","status":"NOT_RUN","session_id":session.value,
 "input_desktop_access":bool(h),"input_desktop_error":err,
 "staged_exe":str(p),"exe_exists":p.is_file(),"dll_sha256":sha(dll) if dll.is_file() else None,
 "existing_codux_process_count":sum(x.info["name"].lower()=="codux.exe" for x in psutil.process_iter(["name"]) if x.info["name"]),
 "existing_wgc_helper":(root/"target/t36-product-split-eef6f4d9-993c-4e41-ab46-9f9dde7e7a0d/capture_hwnd.exe").is_file(),
 "reason":"Existing product driver persists terminal capture; no verified no-capture isolated app/PTY/GPU sampler. Do not launch installed instance."}))
