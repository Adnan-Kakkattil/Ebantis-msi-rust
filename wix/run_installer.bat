@echo off
REM This batch file is called by WiX to run the Rust installer with BRANCH_ID
set BRANCH_ID=%1
"%INSTALLFOLDER%\ebantis_installer.exe"
exit /b %ERRORLEVEL%

