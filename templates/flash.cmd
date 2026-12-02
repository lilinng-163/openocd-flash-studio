@echo off
setlocal DisableDelayedExpansion
if not defined OPENOCD set "OPENOCD=openocd"
set "OFS_ARGC=0"
set "OFS_JOB=%~dp0job.cfg"
:next
if "%~1"=="" goto run
set /a OFS_ARGC+=1 >nul
set "OFS_ARG_%OFS_ARGC%=%~1"
shift
goto next
:run
"%OPENOCD%" -f "%OFS_JOB%"
exit /b %errorlevel%
