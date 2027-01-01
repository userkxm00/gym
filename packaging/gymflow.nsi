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
VIProductVersion "1.9.0.0"
VIAddVersionKey "ProductName" "GymFlow"
VIAddVersionKey "FileDescription" "GymFlow - Gestion de salle de sport"
VIAddVersionKey "CompanyName" "GymFlow"
VIAddVersionKey "FileVersion" "1.3.0.0"
VIAddVersionKey "LegalCopyright" "GymFlow"

; --- Interface pages (FR/EN via MUI language strings would need MUI_LANGUAGE;
;     keep the wizard in English labels + French welcome text for DZ users) ---
!define MUI_ICON "${__FILEDIR__}\app.ico"
!define MUI_UNICON "${__FILEDIR__}\app.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "${__FILEDIR__}\wizard.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_BITMAP "${__FILEDIR__}\header.bmp"
!define MUI_WELCOMEPAGE_TITLE "Bienvenue dans l'installation de GymFlow"
!define MUI_WELCOMEPAGE_TEXT "GymFlow va s'installer sur cet ordinateur.$\r$\n$\r$\nFermez toutes les autres applications avant de continuer.$\r$\n$\r$\nCliquez sur Suivant pour continuer."
!define MUI_FINISHPAGE_TITLE "Installation terminée"
!define MUI_FINISHPAGE_TEXT "GymFlow a été installé sur cet ordinateur.$\r$\n$\r$\nVos données locales ne sont jamais supprimées par le désinstallateur."
!define MUI_FINISHPAGE_RUN "$INSTDIR\gymflow-desktop.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Lancer GymFlow"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Arabic"
!insertmacro MUI_LANGUAGE "Spanish"

Section "GymFlow" SecMain
  SetOutPath "$INSTDIR"
  ; Built by: cargo build --release  (apps\desktop\target\release\gymflow-desktop.exe)
  File "${__FILEDIR__}\..\apps\desktop\target\release\gymflow-desktop.exe"

  ; Shortcuts
  CreateDirectory "$SMPROGRAMS\GymFlow"
  CreateShortcut "$SMPROGRAMS\GymFlow\GymFlow.lnk" "$INSTDIR\gymflow-desktop.exe" "" "$INSTDIR\gymflow-desktop.exe" 0
  CreateShortcut "$DESKTOP\GymFlow.lnk" "$INSTDIR\gymflow-desktop.exe" "" "$INSTDIR\gymflow-desktop.exe" 0

  ; Registry (Add/Remove Programs)
  WriteRegStr HKLM "Software\GymFlow" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\GymFlow" "DisplayName" "GymFlow"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\GymFlow" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\GymFlow" "DisplayVersion" "1.9.0"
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
