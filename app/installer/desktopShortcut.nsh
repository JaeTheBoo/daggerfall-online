# The desktop shortcut, asked on the Windows installer's own page.
# electron-builder makes the shortcut on a fresh install and keeps the player's choice across silent updates
# (--keep-shortcuts), so this page only asks, and customInstall takes the new shortcut away when the player said no.
# An update and a silent install never show the page, and change nothing.

!ifndef BUILD_UNINSTALLER
  !include nsDialogs.nsh
  Var desktopShortcutCheckbox
  Var desktopShortcutWanted
!endif

!macro customPageAfterChangeDir
  Page custom desktopShortcutPageShow desktopShortcutPageLeave

  Function desktopShortcutPageShow
    ${if} ${isUpdated}
      Abort
    ${endIf}
    !insertmacro MUI_HEADER_TEXT "Shortcuts" "Choose how you start Daggerfall Online."
    nsDialogs::Create 1018
    Pop $0
    ${if} $0 == error
      Abort
    ${endIf}
    ${NSD_CreateCheckbox} 0 0 100% 12u "Create a desktop shortcut"
    Pop $desktopShortcutCheckbox
    ${if} $desktopShortcutWanted != "no"
      ${NSD_Check} $desktopShortcutCheckbox
    ${endIf}
    nsDialogs::Show
  FunctionEnd

  Function desktopShortcutPageLeave
    ${NSD_GetState} $desktopShortcutCheckbox $0
    ${if} $0 == ${BST_CHECKED}
      StrCpy $desktopShortcutWanted "yes"
    ${else}
      StrCpy $desktopShortcutWanted "no"
    ${endIf}
  FunctionEnd
!macroend

!macro customInstall
  ${ifNot} ${isUpdated}
  ${andIf} $desktopShortcutWanted == "no"
    WinShell::UninstShortcut "$newDesktopLink"
    Delete "$newDesktopLink"
    System::Call 'Shell32::SHChangeNotify(i 0x8000000, i 0, i 0, i 0)'
  ${endIf}
!macroend
