import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Shapes

/** The folder: a coloured cover with a tab, and the sheet inside it. */
Item {
    id: frame

    property var t
    property var view
    property string folder
    property string title
    property bool commandMissing
    property Colors colors

    signal chooseFolder
    signal createBoard
    signal toggled(var item)

    readonly property bool hasBoard: (view?.board ?? null) !== null
    readonly property string problem: commandMissing ? t.noCommand : view?.error ? (view.error.stale ? t.stale : view.error.message) : ""

    Shape {
        id: tab
        readonly property real edge: Math.min(name.implicitWidth + 42, frame.width - 20)
        width: frame.width
        height: 38
        preferredRendererType: Shape.CurveRenderer
        ShapePath {
            strokeWidth: -1
            fillColor: frame.colors.cover
            startX: 0
            startY: 38
            PathLine { x: 0; y: 11 }
            PathArc { x: 11; y: 0; radiusX: 11; radiusY: 11 }
            PathLine { x: tab.edge - 18; y: 0 }
            PathLine { x: tab.edge; y: 31 }
            PathLine { x: tab.width - 9; y: 31 }
            PathArc { x: tab.width; y: 38; radiusX: 9; radiusY: 7 }
            PathLine { x: 0; y: 38 }
        }
        Label {
            id: name
            x: 16
            y: 9
            width: Math.min(implicitWidth, tab.edge - 40)
            text: frame.title
            color: frame.colors.coverInk
            font.pixelSize: 15
            font.weight: Font.DemiBold
            wrapMode: Text.NoWrap
            elide: Text.ElideRight
        }
    }

    Rectangle {
        anchors { fill: parent; topMargin: 38 }
        color: frame.colors.paper
        bottomLeftRadius: 11
        bottomRightRadius: 11

        Controls.ScrollView {
            id: scroll
            anchors { fill: parent; margins: 16; topMargin: 14; rightMargin: 8 }
            contentWidth: availableWidth

            Column {
                width: scroll.availableWidth - 8
                spacing: 14

                Label {
                    width: parent.width
                    visible: frame.problem !== ""
                    text: frame.problem
                    color: frame.colors.alert
                }
                Loader {
                    width: parent.width
                    active: frame.hasBoard
                    visible: active
                    sourceComponent: BoardView {
                        t: frame.t
                        view: frame.view
                        colors: frame.colors
                        onToggled: item => frame.toggled(item)
                    }
                }
                StartView {
                    width: parent.width
                    visible: !frame.hasBoard && !frame.commandMissing && (frame.folder === "" || frame.view !== null)
                    colors: frame.colors
                    title: frame.folder === "" ? frame.t.noFolderTitle : frame.t.noBoardTitle
                    text: frame.folder === "" ? frame.t.noFolder : frame.t.noBoard
                    action: frame.folder === "" ? frame.t.choose : frame.t.create
                    onActivated: frame.folder === "" ? frame.chooseFolder() : frame.createBoard()
                }
            }
        }
    }
}
