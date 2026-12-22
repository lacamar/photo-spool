import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Window
import PhotoSpool
import "views"
import "components"

Window {
    id: window
    // One-time read: avoids a flash-then-hide under the systemd service;
    // superseded once the window is shown/hidden imperatively.
    visible: !appController.startHidden
    width: 760
    height: 720
    minimumWidth: 480
    minimumHeight: 420
    title: "Photo Spool"
    color: "transparent"

    onClosing: (close) => {
        // Keep importing in the background; only the tray quits.
        close.accepted = false
        window.hide()
    }

    SessionListModel { id: sessionModel }
    SourceListModel { id: sourcesModel }
    AppController {
        id: appController
        sessionModel: sessionModel
        sourcesModel: sourcesModel
    }

    function showWindow() {
        window.show()
        window.raise()
        window.requestActivate()
    }

    Component.onCompleted: {
        appController.start()
        Theme.mode = appController.getSetting("theme_mode")
        Theme.systemPrefersDark = appController.systemPrefersDark
        Theme.systemAccent = Qt.binding(() => appController.themeAccent)
        Theme.custom = Qt.binding(() => appController.themeCustom)
    }

    Connections {
        target: appController
        function onSystemPrefersDarkChanged() { Theme.systemPrefersDark = appController.systemPrefersDark }
        function onNavigateToSession(sessionId, deviceLabel) {
            detailPopup.openForSession(sessionId, deviceLabel)
            window.showWindow()
        }
        function onShowRequested() { window.showWindow() }
        function onToast(message) { toast.show(message) }
    }

    Rectangle {
        anchors.fill: parent
        color: Theme.backgroundGlass
        Behavior on color { ColorAnimation { duration: Theme.animMedium } }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: 60
            color: "transparent"

            Rectangle {
                anchors.bottom: parent.bottom
                width: parent.width
                height: 1
                color: Theme.border
            }

            RowLayout {
                anchors.top: parent.top
                anchors.bottom: parent.bottom
                anchors.horizontalCenter: parent.horizontalCenter
                width: Math.min(parent.width - 44, Theme.contentMaxWidth)
                spacing: 10

                Text {
                    text: "Photo Spool"
                    font.pixelSize: 18
                    font.weight: Font.Bold
                    color: Theme.textPrimary
                }

                Item { Layout.fillWidth: true }

                HeaderIconButton {
                    icon: Theme.isDark ? "moon" : "sun"
                    tooltip: Theme.isDark ? "Switch to light mode" : "Switch to dark mode"
                    onClicked: {
                        Theme.mode = Theme.isDark ? "light" : "dark"
                        appController.setSetting("theme_mode", Theme.mode)
                    }
                }

                HeaderIconButton {
                    icon: "chart"
                    tooltip: "Library stats"
                    onClicked: { statsView.reload(); statsPopup.open() }
                }

                HeaderIconButton {
                    icon: "settings"
                    tooltip: "Settings"
                    onClicked: settingsPopup.open()
                }
            }
        }

        ImportView {
            id: importView
            Layout.fillWidth: true
            Layout.fillHeight: true
            onSessionOpened: (sessionId, deviceLabel) => detailPopup.openForSession(sessionId, deviceLabel)
        }
    }

    ModalPopup {
        id: settingsPopup
        width: Math.min(480, window.width - 60)
        height: Math.min(560, window.height - 60)

        SettingsView { anchors.fill: parent }
    }

    ModalPopup {
        id: statsPopup
        width: Math.min(480, window.width - 60)
        height: Math.min(560, window.height - 60)

        StatsView { id: statsView; anchors.fill: parent }
    }

    ModalPopup {
        id: detailPopup
        width: Math.min(460, window.width - 60)
        height: Math.min(520, window.height - 60)

        function openForSession(sessionId, deviceLabel) {
            sessionDetail.openFor(sessionId, deviceLabel || "Session")
            detailPopup.open()
        }

        SessionDetailView { id: sessionDetail; anchors.fill: parent }
    }

    Toast { id: toast }
}
