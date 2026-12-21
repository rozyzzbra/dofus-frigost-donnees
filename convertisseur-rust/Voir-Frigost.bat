@echo off
cd /d "%~dp0"
target\release\frigost.exe voir 16000
if errorlevel 1 pause
