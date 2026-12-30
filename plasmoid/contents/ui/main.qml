import QtQuick
import QtQuick.Dialogs
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasmoid
import "../code/text.mjs" as Strings

PlasmoidItem {
    id: root

    readonly property var t: Strings.textFor(Qt.locale().name)
    readonly property string folder: Plasmoid.configuration.folder
    readonly property string folderName: folder.split("/").filter(Boolean).pop() ?? "Folderboard"

    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    toolTipMainText: source.view?.board?.title || folderName
    toolTipSubText: source.view?.board?.recap ?? ""
    toolTipTextFormat: Text.PlainText

    Plasmoid.contextualActions: [
        PlasmaCore.Action {
            text: root.t.open
            icon.name: "document-edit"
            visible: (source.view?.board ?? null) !== null
            onTriggered: Qt.openUrlExternally("file://" + root.folder.split("/").map(encodeURIComponent).join("/") + "/BOARD.md")
        },
        PlasmaCore.Action {
            text: root.t.change
            icon.name: "folder-open"
            onTriggered: dialog.open()
        }
    ]

    BoardSource {
        id: source
        folder: root.folder
    }

    FolderDialog {
        id: dialog
        title: root.t.noFolderTitle
        onAccepted: Plasmoid.configuration.folder = decodeURIComponent(selectedFolder.toString().replace(/^file:\/\//, ""))
    }

    fullRepresentation: FolderFrame {
        Layout.minimumWidth: 240
        Layout.minimumHeight: 180
        Layout.preferredWidth: 340
        Layout.preferredHeight: 480

        t: root.t
        view: source.view
        folder: root.folder
        title: source.view?.board?.title || root.folderName
        commandMissing: source.commandMissing
        colors: Colors {
            name: Plasmoid.configuration.color
            dark: Kirigami.ColorUtils.brightnessForColor(Kirigami.Theme.backgroundColor) === Kirigami.ColorUtils.Dark
        }
        onChooseFolder: dialog.open()
        onCreateBoard: source.create()
        onToggled: item => source.toggle(item)
    }
}
