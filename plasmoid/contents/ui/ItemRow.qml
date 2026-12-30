import QtQuick
import QtQuick.Controls as Controls
import "../code/model.mjs" as Model

/** One item: tick box, text, and what matters about it. */
Controls.AbstractButton {
    id: row

    property var t
    property var item
    property string today
    property Colors colors
    readonly property bool done: item.state === "done"
    readonly property bool partial: item.state === "doing" && item.percent !== null
    readonly property var days: item.due !== null && !done ? Model.daysUntil(item.due, today) : null
    /** Set by a click until the board comes back, so a second click does nothing. */
    property bool sent: false

    signal ticked

    verticalPadding: 5
    enabled: !sent
    Accessible.role: Accessible.CheckBox
    Accessible.name: item.text
    Accessible.checked: done
    onItemChanged: sent = false
    onClicked: {
        sent = true
        ticked()
    }

    contentItem: Column {
        spacing: 2
        Item {
            width: parent.width
            height: words.height
            Rectangle {
                y: 2
                width: 15
                height: 15
                radius: 3
                color: row.done || row.sent ? row.colors.cover : "transparent"
                border.width: row.visualFocus ? 2 : 1
                border.color: row.visualFocus || row.hovered ? row.colors.cover : row.colors.soft
                Label {
                    anchors.centerIn: parent
                    visible: row.done || row.sent
                    text: "✓"
                    color: row.colors.coverInk
                    font.pixelSize: 12
                    font.bold: true
                }
            }
            Label {
                id: words
                x: 24
                width: parent.width - x
                text: row.item.text
                color: row.done ? row.colors.soft : row.colors.ink
                font.strikeout: row.done
            }
        }
        Row {
            x: 24
            spacing: 12
            visible: row.item.state === "blocked" || row.partial || row.days !== null
            Label {
                visible: row.item.state === "blocked"
                text: row.t.blocked
                color: row.colors.alert
                font.pixelSize: 13
                font.weight: Font.DemiBold
            }
            Label {
                visible: row.partial
                text: row.item.percent + "%"
                color: row.colors.soft
                font.pixelSize: 13
            }
            Label {
                visible: row.days !== null
                text: visible ? Model.dueText(row.days, row.t) : ""
                color: row.days < 0 ? row.colors.alert : row.days <= 2 ? row.colors.ink : row.colors.soft
                font.pixelSize: 13
                font.weight: row.days <= 2 ? Font.DemiBold : Font.Normal
            }
        }
        Rectangle {
            x: 24
            width: parent.width - x
            height: 3
            radius: 2
            visible: row.partial
            color: row.colors.line
            Rectangle {
                width: parent.width * (row.item.percent ?? 0) / 100
                height: parent.height
                radius: 2
                color: row.colors.cover
            }
        }
    }
}
