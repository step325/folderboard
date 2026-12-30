import QtQuick

/** The same colours as the desktop app. */
QtObject {
    readonly property var covers: ({
        manila: "#f2b84b",
        teal: "#4fc0ae",
        coral: "#f58f78",
        violet: "#b79df0",
        sky: "#72b6f0",
        moss: "#a3c55f"
    })
    property bool dark: true
    property string name: "manila"

    readonly property color cover: covers[name] ?? covers.manila
    readonly property color coverInk: "#1c2835"
    readonly property color paper: dark ? "#22303f" : "#eef2f6"
    readonly property color sheet: dark ? "#2b3b4d" : "#ffffff"
    readonly property color ink: dark ? "#f1f5f9" : "#1c2835"
    readonly property color soft: dark ? "#b3c1d0" : "#526375"
    readonly property color line: dark ? "#41546a" : "#c4d0db"
    readonly property color alert: dark ? "#ff9c8a" : "#b3301a"
}
