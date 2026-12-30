; The installer for Windows. The Dockerfile gives the values NAME, FILE, PROGRAM, and VERSION.
; It contains the program for Intel and AMD processors and the program for ARM processors, and it installs the correct one.
; The game goes in the folder of the user, so Windows does not ask for the password of an administrator.
;
; The game starts this installer with "/S /UPDATE" to update itself: no windows, and the new game starts at the end.
Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
RequestExecutionLevel user
!include MUI2.nsh
!include x64.nsh
!include WinVer.nsh
!include FileFunc.nsh

!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAME}"
Name "${NAME}"
OutFile "/out/${FILE}-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\${NAME}"
; An update goes in the folder of the installed game.
InstallDirRegKey HKCU "${KEY}" "InstallLocation"
BrandingText "Crayon Rebellion"
VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "${NAME}"
VIAddVersionKey ProductVersion "${VERSION}"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey FileDescription "${NAME} Setup"
VIAddVersionKey CompanyName "Crayon Rebellion"
VIAddVersionKey LegalCopyright "MIT license"

!define MUI_ICON "icon.ico"
!define MUI_UNICON "icon.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "windows-side.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "windows-top.bmp"
!define MUI_HEADERIMAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_WELCOMEPAGE_TITLE "Install ${NAME} ${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "This installs the game on this computer for your Windows account.$\r$\n$\r$\nIf you have an older version, the new version replaces it. Your settings and your progress stay.$\r$\n$\r$\nClick Install to continue."
!define MUI_FINISHPAGE_TITLE "${NAME} is ready"
!define MUI_FINISHPAGE_TEXT "You can always find the game in the Start menu.$\r$\n$\r$\nHave fun!"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${NAME}.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start ${NAME}"
; This check box of the library is for a text file. Here, it makes the icon on the desktop.
!define MUI_FINISHPAGE_SHOWREADME ""
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Put an icon on the desktop"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION AddDesktopIcon
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!define MUI_UNCONFIRMPAGE_TEXT_TOP "This removes the game from this computer. Your settings and your progress stay in the folder %APPDATA%\${NAME}."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Var isUpdate

; Waits until the game is closed. Windows does not open the file of a running program for a change.
!macro WaitForGame un
Function ${un}WaitForGame
    StrCpy $1 0
    ${Do}
        ${IfNot} ${FileExists} "$INSTDIR\${NAME}.exe"
            Return
        ${EndIf}
        ClearErrors
        FileOpen $0 "$INSTDIR\${NAME}.exe" a
        ${IfNot} ${Errors}
            FileClose $0
            Return
        ${EndIf}
        ; The updated game needs some seconds to close.
        ${If} $1 < 40
            IntOp $1 $1 + 1
            Sleep 500
        ${Else}
            MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${NAME} is open. Close the game, and then click Retry." /SD IDCANCEL IDRETRY +2
            Abort "The game is open."
        ${EndIf}
    ${Loop}
FunctionEnd
!macroend
!insertmacro WaitForGame ""
!insertmacro WaitForGame "un."

Function .onInit
    ${IfNot} ${RunningX64}
    ${AndIfNot} ${IsNativeARM64}
        MessageBox MB_OK|MB_ICONSTOP "${NAME} needs a 64-bit version of Windows." /SD IDOK
        Abort
    ${EndIf}
    ${IfNot} ${AtLeastWin10}
        MessageBox MB_OK|MB_ICONSTOP "${NAME} needs Windows 10 or later." /SD IDOK
        Abort
    ${EndIf}
    StrCpy $isUpdate 0
    ${GetParameters} $0
    ClearErrors
    ${GetOptions} $0 "/UPDATE" $1
    ${IfNot} ${Errors}
        StrCpy $isUpdate 1
    ${EndIf}
FunctionEnd

Function AddDesktopIcon
    CreateShortcut "$DESKTOP\${NAME}.lnk" "$INSTDIR\${NAME}.exe"
FunctionEnd

Section
    Call WaitForGame
    SetOutPath "$INSTDIR"
    ${If} ${IsNativeARM64}
        File "/oname=${NAME}.exe" "ARM/${NAME}.exe"
    ${Else}
        File "/oname=${NAME}.exe" "Intel/${NAME}.exe"
    ${EndIf}
    File "/oname=Licenses.html" "licenses.html"
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    CreateShortcut "$SMPROGRAMS\${NAME}.lnk" "$INSTDIR\${NAME}.exe"
    WriteRegStr HKCU "${KEY}" "DisplayName" "${NAME}"
    WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\${NAME}.exe"
    WriteRegStr HKCU "${KEY}" "Publisher" "Crayon Rebellion"
    WriteRegStr HKCU "${KEY}" "URLInfoAbout" "https://github.com/crayonrebellion/${PROGRAM}"
    WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegStr HKCU "${KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
    WriteRegDWORD HKCU "${KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
    ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
    WriteRegDWORD HKCU "${KEY}" "EstimatedSize" $0
    ${If} $isUpdate == 1
        Exec '"$INSTDIR\${NAME}.exe"'
    ${EndIf}
SectionEnd

Section Uninstall
    Call un.WaitForGame
    Delete "$INSTDIR\${NAME}.exe"
    Delete "$INSTDIR\Licenses.html"
    Delete "$INSTDIR\Uninstall.exe"
    ; This removes the folder only when it is empty.
    RMDir "$INSTDIR"
    Delete "$SMPROGRAMS\${NAME}.lnk"
    Delete "$DESKTOP\${NAME}.lnk"
    DeleteRegKey HKCU "${KEY}"
SectionEnd
