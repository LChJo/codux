@echo off
setlocal
call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"
if errorlevel 1 exit /b %errorlevel%
set "PATH=C:\Users\Bry\.cargo\bin;%PATH%"
set "BASE=I:\AI\codux\docs\spec\changes\add-experimental-ghostty-vt-backend-2026-12-04"
set "ROOT=%BASE%\poc-windows\reproduction-20261206"
cd /d "%ROOT%"
if not exist run mkdir run
rustc -vV
where link
where dumpbin
for %%V in (original new) do (
  if "%%V"=="original" (set "INSTALL=%BASE%\poc-windows\build\install") else (set "INSTALL=%ROOT%\install")
  call :inspect %%V
  if errorlevel 1 exit /b 1
)
dumpbin /imports "%BASE%\poc-windows\run\poc-route-a-windows.exe" > evidence\original-exe-imports.log
if errorlevel 1 exit /b %errorlevel%
echo === compile using new import library ===
rustc --edition 2021 -O "%BASE%\poc-windows\poc\poc-route-a-windows.rs" -o run\poc-route-a-windows.exe -L native=install\lib -l dylib=ghostty-vt
if errorlevel 1 exit /b %errorlevel%
copy install\bin\ghostty-vt.dll run\ghostty-vt.dll
if errorlevel 1 exit /b %errorlevel%
dumpbin /imports run\poc-route-a-windows.exe > evidence\new-exe-imports.log
if errorlevel 1 exit /b %errorlevel%
dumpbin /headers run\poc-route-a-windows.exe > evidence\new-exe-headers.log
if errorlevel 1 exit /b %errorlevel%
dumpbin /dependents run\poc-route-a-windows.exe > evidence\new-exe-dependents.log
if errorlevel 1 exit /b %errorlevel%
echo COMPILE_AND_INSPECT_PASS
exit /b 0

:inspect
dumpbin /exports "%INSTALL%\bin\ghostty-vt.dll" > "evidence\%1-dll-exports.log"
if errorlevel 1 exit /b %errorlevel%
dumpbin /dependents "%INSTALL%\bin\ghostty-vt.dll" > "evidence\%1-dll-dependents.log"
if errorlevel 1 exit /b %errorlevel%
dumpbin /headers "%INSTALL%\bin\ghostty-vt.dll" > "evidence\%1-dll-headers.log"
if errorlevel 1 exit /b %errorlevel%
dumpbin /linkermember:1 "%INSTALL%\lib\ghostty-vt.lib" > "evidence\%1-lib-linkermember.log"
if errorlevel 1 exit /b %errorlevel%
dumpbin /headers "%INSTALL%\lib\ghostty-vt.lib" > "evidence\%1-lib-headers.log"
exit /b %errorlevel%
