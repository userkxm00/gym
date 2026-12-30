; GymFlow Windows installer (NSIS / MUI2)
; Build on Windows after:  cargo build --release   (in apps\desktop)
; Then:  makensis packaging\gymflow.nsi
; Output: packaging\GymFlow-Setup.exe
; User data always stays in %LOCALAPPDATA%\GymFlow and is NEVER deleted
; by the uninstaller.

Unicode True
!include "MUI2.nsh"

Name "GymFlow"
OutFile "GymFlow-Setup.exe"
InstallDir "$PROGRAMFILES64\GymFlow"
InstallDirRegKey HKLM "Software\GymFlow" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma

; --- Interface pages (FR/EN via MUI language strings would need MUI_LANGUAGE;
;     keep the wizard in English labels + French welcome text for DZ users) ---
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "English"

Section "GymFlow" SecMain
  SetOutPath "$INSTDIR"
  ; Built by: cargo build --release  (apps\desktop\target\release\gymflow-desktop.exe)
  File "${__FILEDIR__}\..\apps\desktop\target\release\gymflow-desktop.exe"

  ; Shortcuts
  CreateDirectory "$SMPROGRAMS\GymFlow"
  CreateShortcut "$SMPROGRAMS\GymFlow\GymFlow.lnk" "$INSTDIR\gymflow-desktop.exe"
  CreateShortcut "$DESKTOP\GymFlow.lnk" "$INSTDIR\gymflow-desktop.exe"

  ; Registry (Add/Remove Programs)
  WriteRegStr HKLM "Software\GymFlow" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\GymFlow" "DisplayName" "GymFlow"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\GymFlow" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\GymFlow" "DisplayVersion" "1.1.0"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\GymFlow.lnk"
  RMDir /r "$SMPROGRAMS\GymFlow"
  Delete "$INSTDIR\gymflow-desktop.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\GymFlow"
  DeleteRegKey HKLM "Software\GymFlow"
  ; NOTE: %LOCALAPPDATA%\GymFlow (database + backups) is intentionally kept.
SectionEnd
