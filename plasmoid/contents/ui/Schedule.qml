import QtQuick
import "../code/model.mjs" as Model

/** One track: the fill is work done, the notch is time used. */
Column {
    id: schedule

    property var t
    property var metrics
    property Colors colors
    readonly property var percent: metrics?.percent ?? null
    readonly property var time: metrics?.time_percent ?? null
    readonly property var remaining: metrics ? Model.deadlineText(metrics.days_left, t) : null

    visible: percent !== null || remaining !== null
    spacing: 7

    Item {
        width: parent.width
        height: Math.max(figure.height, deadline.height)
        Label {
            id: figure
            visible: schedule.percent !== null
            text: schedule.percent + "%"
            color: schedule.colors.ink
            font.pixelSize: 24
            font.weight: Font.DemiBold
        }
        Label {
            id: deadline
            anchors { right: parent.right; baseline: figure.visible ? figure.baseline : undefined }
            text: schedule.remaining ?? ""
            color: (schedule.metrics?.days_left ?? 0) < 0 ? schedule.colors.alert : schedule.colors.ink
        }
    }
    Rectangle {
        id: track
        width: parent.width
        height: 12
        radius: 3
        visible: schedule.percent !== null
        color: schedule.colors.line
        Accessible.role: Accessible.ProgressBar
        Accessible.name: visible ? schedule.t.barLabel(schedule.percent, schedule.time) : ""
        Rectangle {
            width: track.width * (schedule.percent ?? 0) / 100
            height: parent.height
            radius: 3
            color: schedule.colors.cover
        }
        Rectangle {
            visible: schedule.time !== null
            x: Math.max(0, Math.min(track.width - 3, track.width * (schedule.time ?? 0) / 100 - 2)) - 2
            y: -7
            width: 7
            height: 26
            color: schedule.colors.paper
            Rectangle {
                anchors { fill: parent; margins: 2 }
                color: schedule.colors.ink
            }
        }
    }
    Label {
        width: parent.width
        visible: text !== ""
        text: (schedule.metrics ? Model.trendText(schedule.metrics.gap, schedule.t) : null) ?? ""
        readonly property bool behind: Model.pace(schedule.metrics?.gap ?? null) === "behind"
        color: behind ? schedule.colors.alert : schedule.colors.soft
        font.weight: behind ? Font.DemiBold : Font.Normal
    }
}
