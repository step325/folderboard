import QtQuick
import "../code/model.mjs" as Model

/** Recap, schedule and sections of a board. */
Column {
    id: board

    property var t
    property var view
    property Colors colors
    readonly property var sections: view?.board ? Model.orderSections(view.board).filter(s => s.items.length > 0 || s.archived > 0) : []

    signal toggled(var item)

    spacing: 18

    Label {
        width: parent.width
        visible: text !== ""
        text: board.view?.board?.recap ?? ""
        color: board.colors.ink
        font.pixelSize: 15
        lineHeight: 1.15
    }
    Schedule {
        width: parent.width
        t: board.t
        metrics: board.view?.metrics ?? null
        colors: board.colors
    }
    Repeater {
        model: board.sections
        SectionView {
            required property var modelData
            width: board.width
            t: board.t
            section: modelData
            today: board.view.today
            colors: board.colors
            onToggled: item => board.toggled(item)
        }
    }
    Label {
        width: parent.width
        visible: board.sections.length === 0
        text: board.t.empty
        color: board.colors.soft
    }
}
