@echo off
call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
if not exist "artifacts\media-p3" mkdir "artifacts\media-p3"
cl.exe /nologo /LD /O2 /MT /EHsc /Fo"artifacts\media-p3\udp_clock.obj" "scripts\windows_udp_clock.cc" /link /OUT:"artifacts\media-p3\udp_clock.node" /IMPLIB:"artifacts\media-p3\udp_clock.lib" winmm.lib
