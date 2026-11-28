@echo off
call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
if not exist "artifacts\media-p3" mkdir "artifacts\media-p3"
cl.exe /nologo /O2 /MT /EHsc /std:c++17 /I"artifacts\hwcodec-patched\externals\nv-codec-headers_n12.1.14.0\include\ffnvcodec" /Fo"artifacts\media-p3\nvenc-capabilities.obj" "scripts\probe_nvenc_capabilities.cpp" /link /OUT:"artifacts\media-p3\nvenc-capabilities.exe" d3d11.lib dxgi.lib user32.lib
