@echo off
setlocal
call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"
set "PATH=C:\Users\Bry\.cargo\bin;%PATH%"
cd /d "I:\AI\codux\docs\spec\changes\add-experimental-ghostty-vt-backend-2026-12-04\poc-windows"
if not exist run mkdir run

echo === tool versions ===
rustc -vV
cargo -vV
where link
where dumpbin

echo === compile ===
rustc --edition 2021 -O poc\poc-route-a-windows.rs -o run\poc-route-a-windows.exe -L native=build\install\lib -l dylib=ghostty-vt
if errorlevel 1 exit /b %errorlevel%

echo === deploy dll beside exe ===
copy /y build\install\bin\ghostty-vt.dll run\ghostty-vt.dll
if errorlevel 1 exit /b %errorlevel%

echo === exe imports ===
dumpbin /imports run\poc-route-a-windows.exe > evidence\dumpbin-imports-exe.log
dumpbin /headers run\poc-route-a-windows.exe > evidence\dumpbin-headers-exe.log
dumpbin /headers build\install\bin\ghostty-vt.dll > evidence\dumpbin-headers-dll.log
dumpbin /dependents build\install\bin\ghostty-vt.dll > evidence\dumpbin-dependents-dll.log

echo === run ===
run\poc-route-a-windows.exe > evidence\poc-route-a-windows.log 2>&1
set "RC=%ERRORLEVEL%"
>> evidence\poc-route-a-windows.log echo RUN_EXIT=%RC%
type evidence\poc-route-a-windows.log
exit /b %RC%
