import QtQuick
import QtQuick.Controls as Controls

/** Empty state: what is missing and the button that provides it. */
Column {
    id: start

    property Colors colors
    property string title
    property string text
    property string action

    signal activated

    spacing: 10
    topPadding: 24

    Label {
        width: parent.width
        text: start.title
        color: start.colors.ink
        font.pixelSize: 18
        font.weight: Font.DemiBold
    }
    Label {
        width: parent.width
        text: start.text
        color: start.colors.soft
    }
    Controls.AbstractButton {
        id: button
        padding: 9
        horizontalPadding: 14
        text: start.action
        onClicked: start.activated()
        contentItem: Label {
            text: button.text
            color: start.colors.coverInk
            font.weight: Font.DemiBold
        }
        background: Rectangle {
            radius: 6
            color: start.colors.cover
            border.width: button.visualFocus ? 2 : 0
            border.color: start.colors.ink
        }
    }
}
