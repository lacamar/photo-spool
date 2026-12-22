import QtQuick
import QtQuick.Controls
import PhotoSpool

Popup {
    anchors.centerIn: parent
    modal: true
    focus: true
    padding: 0
    background: Rectangle { color: Theme.surface; radius: Theme.radiusLarge; border.color: Theme.isDark ? Theme.border : "transparent" }
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, 0.35) }

    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.animMedium; easing.type: Easing.OutCubic }
        NumberAnimation { property: "scale"; from: 0.96; to: 1; duration: Theme.animMedium; easing.type: Easing.OutCubic }
    }
    exit: Transition {
        NumberAnimation { property: "opacity"; from: 1; to: 0; duration: Theme.animFast; easing.type: Easing.InCubic }
        NumberAnimation { property: "scale"; from: 1; to: 0.96; duration: Theme.animFast; easing.type: Easing.InCubic }
    }
}
