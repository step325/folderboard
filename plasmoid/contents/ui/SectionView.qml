import QtQuick
import QtQuick.Controls as Controls
import "../code/model.mjs" as Model

/** A heading, its open items, and the finished ones folded away. */
Column {
    id: group

    property var t
    property var section
    property string today
    property Colors colors
    readonly property var open: Model.orderOpen(section.items, today)
    readonly property var done: section.items.filter(i => i.state === "done")
    readonly property int finished: done.length + section.archived
    readonly property bool onSheet: section.role === "me" || section.role === "client"

    signal toggled(var item)

    spacing: 5

    Label {
        width: parent.width
        text: group.t.roles[group.section.role] || group.section.heading
        color: group.colors.ink
        font.weight: Font.DemiBold
    }
    Rectangle {
        width: parent.width
        height: items.height + (group.onSheet ? 8 : 0)
        visible: group.open.length > 0
        radius: 6
        color: group.onSheet ? group.colors.sheet : "transparent"
        Column {
            id: items
            x: group.onSheet ? 10 : 0
            y: group.onSheet ? 4 : 0
            width: parent.width - 2 * x
            Repeater {
                model: group.open
                ItemRow {
                    required property var modelData
                    width: items.width
                    t: group.t
                    item: modelData
                    today: group.today
                    colors: group.colors
                    onTicked: group.toggled(modelData)
                }
            }
        }
    }
    Label {
        width: parent.width
        visible: group.open.length === 0
        text: group.t.allDone
        color: group.colors.soft
    }
    Controls.AbstractButton {
        id: fold
        checkable: true
        enabled: group.done.length > 0
        visible: group.finished > 0
        text: (enabled ? (checked ? "▾ " : "▸ ") : "") + group.t.done(group.finished)
        contentItem: Label {
            text: fold.text
            color: group.colors.soft
            font.underline: fold.visualFocus
        }
    }
    Repeater {
        model: fold.checked ? group.done : []
        ItemRow {
            required property var modelData
            width: group.width
            t: group.t
            item: modelData
            today: group.today
            colors: group.colors
            onTicked: group.toggled(modelData)
        }
    }
}
