use std::borrow::Cow;

use super::Msg;

pub fn translate(msg: Msg<'_>) -> Cow<'static, str> {
    match msg {
        Msg::Hello => "Hallo, Welt!".into(),
        Msg::Goodbye => "Auf Wiedersehen!".into(),
        Msg::ErrorFile(path) => {
            format!("Fehler: Datei '{path}' kann nicht geöffnet werden.").into()
        }
        Msg::WindowSubtitle => "Entwicklungsumgebung".into(),
        Msg::Workspace => "Arbeitsbereich".into(),
        Msg::Console => "KONSOLE".into(),
        Msg::Problems => "PROBLEME".into(),
        Msg::BuildOutput => "Die Build-Ausgabe erscheint hier.".into(),
        Msg::Ready => "Bereit".into(),
        Msg::Explorer => "Explorer".into(),
        Msg::Nodes => "Knoten".into(),
        Msg::Scripts => "Skripte".into(),
        Msg::Hardware => "Hardware".into(),
        Msg::Simulation => "Simulation".into(),
        Msg::PcbDesigner => "PCB-Designer".into(),
        Msg::SourceControl => "Versionsverwaltung".into(),
        Msg::RunDebug => "Ausführen und Debuggen".into(),
        Msg::Extensions => "Erweiterungen".into(),
        Msg::Settings => "Einstellungen".into(),
        Msg::ExplorerHeading => "EXPLORER".into(),
        Msg::ExplorerMessage => "Projektverwaltung".into(),
        Msg::NodesHeading => "KNOTEN".into(),
        Msg::NodesMessage => "Knotenbibliothek".into(),
        Msg::ScriptsHeading => "SKRIPTE".into(),
        Msg::ScriptsMessage => "Skriptverwaltung".into(),
        Msg::HardwareHeading => "HARDWARE".into(),
        Msg::HardwareMessage => "Mikrocontrollerverwaltung".into(),
        Msg::SimulationHeading => "SIMULATION".into(),
        Msg::SimulationMessage => "Virtuelle Komponenten".into(),
        Msg::PcbDesignerHeading => "PCB-DESIGNER".into(),
        Msg::PcbDesignerMessage => "Elektronikdesign".into(),
        Msg::SourceControlHeading => "VERSIONSVERWALTUNG".into(),
        Msg::SourceControlMessage => "Git-Verwaltung".into(),
        Msg::RunDebugHeading => "AUSFÜHREN UND DEBUGGEN".into(),
        Msg::RunDebugMessage => "Erstellen und Debuggen".into(),
        Msg::ExtensionsHeading => "ERWEITERUNGEN".into(),
        Msg::ExtensionsMessage => "Erweiterungsverwaltung".into(),
        Msg::SettingsHeading => "EINSTELLUNGEN".into(),
        Msg::SettingsMessage => "Wireflow-Einstellungen".into(),
    }
}
