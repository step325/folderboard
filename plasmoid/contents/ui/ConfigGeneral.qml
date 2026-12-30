import QtQuick
import QtQuick.Controls as Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import org.kde.kcmutils as KCM
import org.kde.kirigami as Kirigami
import "../code/text.mjs" as Strings

KCM.SimpleKCM {
    id: page

    property alias cfg_folder: folder.text
    property string cfg_color
    readonly property var t: Strings.textFor(Qt.locale().name)

    Kirigami.FormLayout {
        RowLayout {
            Kirigami.FormData.label: page.t.settingsFolder
            Controls.TextField {
                id: folder
                Layout.fillWidth: true
                Layout.preferredWidth: Kirigami.Units.gridUnit * 18
            }
            Controls.Button {
                icon.name: "folder-open"
                text: page.t.choose
                display: Controls.AbstractButton.IconOnly
                onClicked: dialog.open()
            }
        }
        Row {
            Kirigami.FormData.label: page.t.color + ":"
            spacing: Kirigami.Units.smallSpacing
            Repeater {
                model: Object.keys(palette.covers)
                Controls.AbstractButton {
                    required property string modelData
                    width: Kirigami.Units.gridUnit * 1.5
                    height: width
                    Accessible.name: modelData
                    onClicked: page.cfg_color = modelData
                    background: Rectangle {
                        radius: width / 2
                        color: palette.covers[parent.modelData]
                        border.width: page.cfg_color === parent.modelData || parent.visualFocus ? 3 : 0
                        border.color: Kirigami.Theme.textColor
                    }
                }
            }
        }
    }

    Colors {
        id: palette
    }

    FolderDialog {
        id: dialog
        onAccepted: folder.text = decodeURIComponent(selectedFolder.toString().replace(/^file:\/\//, ""))
    }
}
