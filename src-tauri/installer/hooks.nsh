; Gives the installer and uninstaller the app's own look. Tauri includes this file before
; it adds the pages, so everything here is a default or a macro those pages then use.

!define INK "14142B"
!define NIGHT "1F2040"
!define SNOW "F4F7FF"
; The same colours the way Windows takes them, blue first.
!define INK_BGR 0x2B1414
!define SNOW_BGR 0xFFF7F4
!define BUTTER_BGR 0x6BD3FF

!define MUI_BGCOLOR ${NIGHT}
!define MUI_TEXTCOLOR ${SNOW}
!define MUI_FORCECLASSICCONTROLS ; Themed check boxes ignore the text colour.
!define MUI_HEADERIMAGE_RIGHT
!define MUI_INSTFILESPAGE_COLORS "AAB4E4 ${INK}"
!define MUI_INSTFILESPAGE_PROGRESSBAR "" ; Blocks, not a smooth bar.

!define MUI_WELCOMEPAGE_TITLE "Welcome to CopyLoot"
!define MUI_WELCOMEPAGE_TEXT "Your clipboard is now a treasure chest.$\r$\n$\r$\nCopy text, links, code, colors or images. CopyLoot keeps them all, and pastes any of them back.$\r$\n$\r$\nPress Ctrl+Alt+V to open it anywhere.$\r$\n$\r$\nChoose Next to continue."
!macro NSIS_HOOK_PREFINISHPAGE
  !define MUI_FINISHPAGE_TITLE "Your chest is ready"
  !define MUI_FINISHPAGE_TEXT "Copy something, then press Ctrl+Alt+V to see your loot."
  !define MUI_FINISHPAGE_RUN_TEXT "Open CopyLoot"
!macroend

!define MUI_CUSTOMFUNCTION_GUIINIT PaintWindow
!define MUI_CUSTOMFUNCTION_UNGUIINIT un.PaintWindow

; Every page made by Modern UI runs this macro once its controls exist.
!macroundef MUI_PAGE_FUNCTION_CUSTOM
!macro MUI_PAGE_FUNCTION_CUSTOM TYPE
  !ifdef MUI_PAGE_CUSTOMFUNCTION_${TYPE}
    Call "${MUI_PAGE_CUSTOMFUNCTION_${TYPE}}"
    !undef MUI_PAGE_CUSTOMFUNCTION_${TYPE}
  !endif
  !if "${TYPE}" == "SHOW"
    Call ${MUI_PAGE_UNINSTALLER_FUNCPREFIX}PaintPage
  !endif
!macroend

; Tauri's own "already installed" page does not, but it ends by setting the focus.
!macroundef __NSD_SetFocus
!macro __NSD_SetFocus HWND
  System::Call "user32::SetFocus(p${HWND})"
  !if "${__FUNCTION__}" == "PageReinstall"
    Call PaintPage
    ; Room for all lines of the longer messages in the wider pixel font.
    Push $0
    Push $1
    IntOp $0 $PaintDpi * 450
    IntOp $0 $0 / 96
    IntOp $1 $PaintDpi * 76
    IntOp $1 $1 / 96
    System::Call "user32::SetWindowPos(p$ReinstallLabel, p0, i0, i0, ir0, ir1, i0x16)"
    Pop $1
    Pop $0
  !endif
!macroend

Var PaintDpi
Var BodyFont
Var TitleFont

!macro PixelFont OUT SIZE FACE
  IntOp $0 ${SIZE} * $PaintDpi
  IntOp $0 $0 / -96 ; Below zero: the height of the letters, without the space between lines.
  IntOp $1 $PaintDpi % 96
  ${If} $1 = 0
    StrCpy $1 3 ; No smoothing: every art pixel is a whole number of screen pixels.
  ${Else}
    StrCpy $1 5
  ${EndIf}
  System::Call 'gdi32::CreateFontW(i r0, i 0, i 0, i 0, i 400, i 0, i 0, i 0, i 1, i 0, i 0, i r1, i 0, w "${FACE}") p .s'
  Pop ${OUT}
!macroend

!macro PaintFunctions UN
  ; The frame around the pages: title bar, header, buttons.
  Function ${UN}PaintWindow
    System::Store S
    InitPluginsDir
    File "/oname=$PLUGINSDIR\body.otf" "${TAURIDIR}\installer\departure-mono.otf"
    File "/oname=$PLUGINSDIR\title.ttf" "${TAURIDIR}\installer\pixelify-sans.ttf"
    System::Call 'gdi32::AddFontResourceExW(w "$PLUGINSDIR\body.otf", i 0x10, p 0)'
    System::Call 'gdi32::AddFontResourceExW(w "$PLUGINSDIR\title.ttf", i 0x10, p 0)'
    System::Call 'user32::GetDpiForWindow(p $HWNDPARENT) i .s'
    Pop $PaintDpi
    ${If} $PaintDpi = 0
    ${OrIf} $PaintDpi == "error"
      StrCpy $PaintDpi 96
    ${EndIf}
    !insertmacro PixelFont $BodyFont 11 "Departure Mono"
    !insertmacro PixelFont $TitleFont 24 "Pixelify Sans"

    ; Dark buttons and title bar. Windows versions without them ignore these calls.
    System::Call 'uxtheme::#135(i 2)'
    System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 20, *i 1, i 4)'
    System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 35, *i ${INK_BGR}, i 4)'
    System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 36, *i ${SNOW_BGR}, i 4)'

    SetCtlColors $HWNDPARENT "${SNOW}" "${NIGHT}"
    Push $HWNDPARENT
    Call ${UN}PaintControls
    GetDlgItem $0 $HWNDPARENT 1037
    SetCtlColors $0 "FFD36B" "${NIGHT}"
    GetDlgItem $0 $HWNDPARENT 1038
    SetCtlColors $0 "AAB4E4" "${NIGHT}"
    ; The small print above the buttons is two texts, the second as a shadow. One will do.
    GetDlgItem $0 $HWNDPARENT 1256
    ShowWindow $0 ${SW_HIDE}
    GetDlgItem $0 $HWNDPARENT 1028
    SetCtlColors $0 "8B96D6" "${NIGHT}"
    EnableWindow $0 1
    SendMessage $0 ${WM_SETTEXT} 0 "STR:github.com/MusabehMoh/copyloot"
    System::Store L
  FunctionEnd

  Function ${UN}PaintPage
    System::Store S
    ; The page before this one may still be there, so take the newest.
    StrCpy $1 0
    ${Do}
      StrCpy $0 $1
      FindWindow $1 "#32770" "" $HWNDPARENT $1
    ${LoopUntil} $1 = 0
    SetCtlColors $0 "${SNOW}" "${NIGHT}"
    Push $0
    Call ${UN}PaintControls
    ; The first and last page start with the picture and then have a title.
    GetDlgItem $1 $HWNDPARENT 1037
    System::Call 'user32::GetWindowLongW(p r1, i -16) i .r1'
    IntOp $1 $1 & 0x10000000 ; Those pages hide the header. The window itself may not be open yet.
    ${If} $1 = 0
      System::Call 'user32::GetWindow(p r0, i 5) p .r0'
      System::Call 'user32::GetWindow(p r0, i 2) p .r0'
      SendMessage $0 ${WM_SETFONT} $TitleFont 0
      SetCtlColors $0 "FFD36B" "${NIGHT}"
    ${EndIf}
    System::Store L
  FunctionEnd

  ; Takes a window from the stack and paints its controls.
  Function ${UN}PaintControls
    Exch $0 ; Window
    Push $2 ; Control
    Push $3 ; Class
    Push $4 ; Style
    System::Call 'user32::GetWindow(p r0, i 5) p .r2'
    ${DoWhile} $2 <> 0
      System::Call 'user32::GetClassNameW(p r2, w .r3, i 64)'
      System::Call 'user32::GetWindowLongW(p r2, i -16) i .r4'
      SendMessage $2 ${WM_SETFONT} $BodyFont 0
      ${If} $3 == "Button"
        IntOp $4 $4 & 0xF
        ${If} $4 < 2
          System::Call 'uxtheme::#133(p r2, i 1)'
          System::Call 'uxtheme::SetWindowTheme(p r2, w "DarkMode_Explorer", p 0)'
        ${Else}
          System::Call 'uxtheme::SetWindowTheme(p r2, w " ", w " ")'
        ${EndIf}
        SetCtlColors $2 "${SNOW}" "${NIGHT}"
      ${ElseIf} $3 == "Edit"
        System::Call 'uxtheme::SetWindowTheme(p r2, w "DarkMode_CFD", p 0)'
        SetCtlColors $2 "${SNOW}" "${INK}"
      ${ElseIf} $3 == "msctls_progress32"
        System::Call 'uxtheme::SetWindowTheme(p r2, w " ", w " ")'
        System::Call 'user32::SetWindowLongW(p r2, i -20, i 0)'
        SendMessage $2 0x409 0 ${BUTTER_BGR} ; PBM_SETBARCOLOR
        SendMessage $2 0x2001 0 ${INK_BGR} ; PBM_SETBKCOLOR
      ${ElseIf} $3 == "Static"
        IntOp $4 $4 & 0x1F
        ${If} $4 = 0x10 ; An etched line. The colours already mark that edge.
          System::Call 'user32::SetWindowPos(p r2, p 0, i 0, i 0, i 0, i 0, i 0x16)'
        ${Else}
          SetCtlColors $2 "${SNOW}" "${NIGHT}"
        ${EndIf}
      ${EndIf}
      System::Call 'user32::GetWindow(p r2, i 2) p .r2'
    ${Loop}
    Pop $4
    Pop $3
    Pop $2
    Pop $0
  FunctionEnd
!macroend
!insertmacro PaintFunctions ""
!insertmacro PaintFunctions "un."

; Windows keeps the font files open until they are given back, and the installer's
; temporary folder could then not be deleted.
!macro GiveBackFonts
  System::Call 'gdi32::RemoveFontResourceExW(w "$PLUGINSDIR\body.otf", i 0x10, p 0)'
  System::Call 'gdi32::RemoveFontResourceExW(w "$PLUGINSDIR\title.ttf", i 0x10, p 0)'
!macroend
Function .onGUIEnd
  !insertmacro GiveBackFonts
FunctionEnd
Function un.onGUIEnd
  !insertmacro GiveBackFonts
FunctionEnd
