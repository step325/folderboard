import QtQuick
import org.kde.plasma.plasma5support as P5Support

/** Talks to the `folderboard` command: it reads, calculates and writes; the widget only draws. */
Item {
    id: source

    property string folder
    property var view: null
    property bool commandMissing: false

    property int counter: 0
    property string waiting

    onFolderChanged: restart()
    Component.onCompleted: restart()

    function restart() {
        for (const running of engine.connectedSources.slice()) engine.disconnectSource(running)
        view = null
        waiting = ""
        if (folder !== "") wait("")
    }

    function toggle(item) {
        run("toggle", ["--", folder, String(item.line), item.text])
    }

    function create() {
        run("create", ["--", folder])
    }

    /** The command answers when the board differs from `version`, or after a minute. */
    function wait(version) {
        waiting = run("state", version === "" ? ["--", folder] : ["--", folder, version])
    }

    /** Single quotes keep the shell from reading anything inside folder names and board text. */
    function quote(text) {
        return "'" + text.replace(/'/g, "'\\''") + "'"
    }

    function run(action, args) {
        counter += 1
        const path = 'PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"'
        const command = `${path} folderboard widget ${action} ${args.map(quote).join(" ")} # ${counter}`
        engine.connectSource(command)
        return command
    }

    function finished(command, code, output) {
        let next = null
        if (code === 0) {
            try {
                next = JSON.parse(output)
            } catch (e) {
                console.warn("folderboard: unreadable answer", e)
            }
        }
        // Even a failed edit answers with code 0: anything else is a missing or older command.
        commandMissing = code !== 0
        if (next !== null) view = next
        if (command !== waiting) return
        if (next === null) retry.restart()
        else wait(next.version)
    }

    P5Support.DataSource {
        id: engine
        engine: "executable"
        onNewData: (command, data) => {
            disconnectSource(command)
            source.finished(command, data["exit code"], data.stdout)
        }
    }

    Timer {
        id: retry
        interval: 15000
        onTriggered: if (source.folder !== "") source.wait("")
    }
}
