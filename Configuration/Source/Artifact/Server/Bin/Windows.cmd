@echo off
setlocal
rem Land Node server launcher for upstream test/automation/src/playwrightBrowser.ts.
rem Resolves the bundled node.exe beside serve.js, falling back to node on PATH.
set "LAND_SERVER_ROOT=%~dp0.."
if exist "%LAND_SERVER_ROOT%\node.exe" (
	"%LAND_SERVER_ROOT%\node.exe" "%LAND_SERVER_ROOT%\serve.js" %*
) else (
	node "%LAND_SERVER_ROOT%\serve.js" %*
)
exit /b %ERRORLEVEL%
