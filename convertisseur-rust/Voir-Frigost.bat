@echo off
chcp 65001 >nul
cd /d "%~dp0"
set "CARTE=%~1"
if not defined CARTE set /p "CARTE=Id de la carte Dofus 3 (Entree = village 54172969) : "
if not defined CARTE set "CARTE=54172969"
python exporter.py %CARTE% || goto erreur
python agrandir_ia.py || echo Agrandissement HD impossible : images normales utilisees.
.\frigost.exe convertir || goto erreur
.\frigost.exe voir %CARTE% || goto erreur
exit /b 0
:erreur
echo.
echo Une etape a echoue : lire le message ci-dessus, puis README.md.
pause
exit /b 1
