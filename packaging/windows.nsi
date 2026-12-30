Unicode True
Name "SViewer"
OutFile "..\dist\SViewer-setup.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\SViewer"
Icon "..\packages\gpui\icons\icon.ico"
Section
  SetOutPath "$INSTDIR"
  File "..\packages\gpui\target\release\sviewer-gpui.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\SViewer.lnk" "$INSTDIR\sviewer-gpui.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\SViewer" "DisplayName" "SViewer"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\SViewer" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Uninstall"
  Delete "$SMPROGRAMS\SViewer.lnk"
  Delete "$INSTDIR\sviewer-gpui.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\SViewer"
SectionEnd
