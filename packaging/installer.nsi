Unicode True
Name "Mizan"
BrandingText "CipherVaults"
VIProductVersion "1.0.0.0"
VIAddVersionKey /LANG=1033 "ProductName" "Mizan"
VIAddVersionKey /LANG=1033 "CompanyName" "CipherVaults"
VIAddVersionKey /LANG=1033 "FileDescription" "Mizan Setup"
VIAddVersionKey /LANG=1033 "FileVersion" "1.0.0"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Mohamed Sayed"
OutFile "Mizan-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Mizan"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "Mizan"
  SetOutPath "$INSTDIR"
  File "..\target\release\mizan.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortCut "$SMPROGRAMS\Mizan.lnk" "$INSTDIR\mizan.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mizan" "DisplayName" "Mizan"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mizan" "DisplayVersion" "1.0.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mizan" "Publisher" "CipherVaults"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mizan" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\Mizan.lnk"
  Delete "$INSTDIR\mizan.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mizan"
SectionEnd
