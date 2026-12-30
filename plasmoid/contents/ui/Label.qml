import QtQuick

/** Board text is always plain: it must never be read as rich text. */
Text {
    textFormat: Text.PlainText
    wrapMode: Text.Wrap
    font.pixelSize: 14
}
