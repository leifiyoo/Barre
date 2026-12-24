; Installs Barre for one user, without administrator rights.
; packaging/build.ps1 calls it: makensis /DVERSION=0.1.0 /DFROM=<folder>
; /DLICENSES=<file> /DOUT=<file>

Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include MUI2.nsh
!include FileFunc.nsh
!include LogicLib.nsh

!define ENTRY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Barre"
; MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH
!define REPLACE 9

; Runs on the uninstaller before it goes into the installer.
!ifdef SIGN
  !uninstfinalize '"${SIGN}" "%1"' = 0
!endif

Name "Barre"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\Barre"
InstallDirRegKey HKCU "${ENTRY}" "InstallLocation"
BrandingText " "
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Barre"
VIAddVersionKey "FileDescription" "Installs Barre"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT or Apache-2.0"

!define MUI_ICON "..\crates\app\assets\barre.ico"
!define MUI_UNICON "..\crates\app\assets\barre.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\barre.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start Barre"
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE OnFolder
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Var IsUpdate

; Barre starts the installer with /S /UPDATE and ends for it.
Function .onInit
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/UPDATE" $1
  ${IfNot} ${Errors}
    StrCpy $IsUpdate 1
  ${EndIf}
FunctionEnd

; Leaves what was installed before, and starts it again after a failed update.
Function GiveUp
  Delete "$INSTDIR\barre.exe.new"
  Delete "$INSTDIR\barre-worker.exe.new"
  Delete "$INSTDIR\barre-worker.exe.old"
  ${If} $IsUpdate = 1
    Exec '"$INSTDIR\barre.exe" --update-failed'
  ${EndIf}
  SetErrorLevel 2
  Quit
FunctionEnd

; NSIS ends the installation itself if it cannot write a file.
Function .onInstFailed
  Call GiveUp
FunctionEnd

; Another program may have files with the names of ours. Sets $0 to 1 then.
Function IsForeign
  StrCpy $0 0
  ${IfNot} ${FileExists} "$INSTDIR\barre.exe"
  ${AndIfNot} ${FileExists} "$INSTDIR\barre-worker.exe"
    ${If} ${FileExists} "$INSTDIR\uninstall.exe"
    ${OrIf} ${FileExists} "$INSTDIR\licenses.txt"
      StrCpy $0 1
    ${EndIf}
  ${EndIf}
FunctionEnd

Function OnFolder
  Call IsForeign
  ${If} $0 = 1
    MessageBox MB_OK|MB_ICONEXCLAMATION "Another program is in this folder. Choose a different one."
    Abort
  ${EndIf}
FunctionEnd

Function un.GiveUp
  SetErrorLevel 2
  Quit
FunctionEnd

; Sets $2 to 1 if the program runs. `${Errors}` also clears the flag, so each file
; needs its own look.
!macro CHECK_FREE name
  ${If} ${FileExists} "$INSTDIR\${name}"
    ClearErrors
    FileOpen $0 "$INSTDIR\${name}" a
    ${If} ${Errors}
      StrCpy $2 1
    ${Else}
      FileClose $0
    ${EndIf}
  ${EndIf}
!macroend

; Windows lets nobody write to a program that runs. Barre may still be saving a
; draft when it starts this, so wait up to 30 seconds before asking.
!macro WAIT_FOR_END un
Function ${un}WaitForEnd
  StrCpy $1 0
  again:
  StrCpy $2 0
  !insertmacro CHECK_FREE "barre.exe"
  !insertmacro CHECK_FREE "barre-worker.exe"
  ${If} $2 = 1
    ${If} $1 < 60
      IntOp $1 $1 + 1
      Sleep 500
      Goto again
    ${EndIf}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Barre is still running. Close it and try again." /SD IDCANCEL IDRETRY again
    Call ${un}GiveUp
  ${EndIf}
FunctionEnd
!macroend
!insertmacro WAIT_FOR_END ""
!insertmacro WAIT_FOR_END "un."

; In one step, so that there is always a whole program under the name. $0 is 0 if
; Windows refuses.
!macro PUT from name
  System::Call 'kernel32::MoveFileEx(t "$INSTDIR\${from}", t "$INSTDIR\${name}", i ${REPLACE}) i .r0'
!macroend

Section
  Call IsForeign
  ${If} $0 = 1
    ; Only without a window, where nobody chose the folder on the page.
    SetErrorLevel 2
    Quit
  ${EndIf}
  Call WaitForEnd
  SetOutPath "$INSTDIR"
  ; Everything is written before anything is replaced.
  ClearErrors
  File "/oname=barre.exe.new" "${FROM}\barre.exe"
  File "/oname=barre-worker.exe.new" "${FROM}\barre-worker.exe"
  ${If} ${Errors}
    MessageBox MB_OK|MB_ICONSTOP "The files could not be written. Is the disk full?" /SD IDOK
    Call GiveUp
  ${EndIf}
  ; The two only work as a pair, so the old worker comes back if the second swap
  ; fails.
  ${If} ${FileExists} "$INSTDIR\barre-worker.exe"
    CopyFiles /SILENT "$INSTDIR\barre-worker.exe" "$INSTDIR\barre-worker.exe.old"
  ${EndIf}
  !insertmacro PUT "barre-worker.exe.new" "barre-worker.exe"
  ${If} $0 <> 0
    !insertmacro PUT "barre.exe.new" "barre.exe"
    ${If} $0 = 0
    ${AndIf} ${FileExists} "$INSTDIR\barre-worker.exe.old"
      !insertmacro PUT "barre-worker.exe.old" "barre-worker.exe"
      StrCpy $0 0
    ${EndIf}
  ${EndIf}
  ${If} $0 = 0
    MessageBox MB_OK|MB_ICONSTOP "Windows does not let the installer replace Barre." /SD IDOK
    Call GiveUp
  ${EndIf}
  Delete "$INSTDIR\barre-worker.exe.old"
  File "/oname=licenses.txt" "${LICENSES}"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Barre.lnk" "$INSTDIR\barre.exe"

  WriteRegStr HKCU "${ENTRY}" "DisplayName" "Barre"
  WriteRegStr HKCU "${ENTRY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${ENTRY}" "DisplayIcon" "$INSTDIR\barre.exe"
  WriteRegStr HKCU "${ENTRY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ENTRY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${ENTRY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${ENTRY}" "NoModify" 1
  WriteRegDWORD HKCU "${ENTRY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${ENTRY}" "EstimatedSize" $0

  ${If} $IsUpdate = 1
    Exec '"$INSTDIR\barre.exe"'
  ${EndIf}
SectionEnd

Section "Uninstall"
  Call un.WaitForEnd
  StrCpy $2 ""
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "Also delete your accounts, mail and settings from this computer?$\r$\n$\r$\nMail on the server stays. Drafts and mail in the outbox that are not on the server yet are lost." /SD IDNO IDNO keep
  StrCpy $2 " --delete-data"
  keep:
  ClearErrors
  ExecWait '"$INSTDIR\barre.exe" --uninstall$2' $0
  ${If} ${Errors}
  ${OrIf} $0 <> 0
    MessageBox MB_ABORTRETRYIGNORE|MB_ICONEXCLAMATION "Barre could not remove everything that it stored. Remove the program anyway?" /SD IDIGNORE IDRETRY keep IDIGNORE go_on
    SetErrorLevel 2
    Quit
  ${EndIf}
  go_on:
  Delete "$INSTDIR\barre.exe"
  Delete "$INSTDIR\barre-worker.exe"
  ${If} ${FileExists} "$INSTDIR\barre.exe"
  ${OrIf} ${FileExists} "$INSTDIR\barre-worker.exe"
    ; With the entry and the uninstaller still there, the user can try again.
    MessageBox MB_OK|MB_ICONSTOP "Windows does not let the uninstaller delete Barre. Try again later." /SD IDOK
    Call un.GiveUp
  ${EndIf}
  ; Left by an installer that was stopped.
  Delete "$INSTDIR\barre.exe.new"
  Delete "$INSTDIR\barre-worker.exe.new"
  Delete "$INSTDIR\barre-worker.exe.old"
  Delete "$INSTDIR\licenses.txt"
  Delete "$INSTDIR\uninstall.exe"
  Delete "$SMPROGRAMS\Barre.lnk"
  ; Only if nothing else is in it.
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${ENTRY}"
SectionEnd
