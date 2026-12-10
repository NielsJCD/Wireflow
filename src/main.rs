slint::include_modules!();
pub mod tools;

use slint::SharedString;
use slint::{ModelRc, VecModel};
use tools::internationalization::lang::{set_lang, tr, Language, Msg};

fn text(message: Msg<'_>) -> SharedString {
    tr(message).to_string().into()
}

fn apply_language(app: &AppWindow, language: Language) {
    set_lang(language);
    app.set_window_subtitle(text(Msg::WindowSubtitle));
    app.set_workspace_title(text(Msg::Workspace));
    app.set_console_title(text(Msg::Console));
    app.set_problems_title(text(Msg::Problems));
    app.set_build_output(text(Msg::BuildOutput));
    app.set_ready_label(text(Msg::Ready));
    app.set_activity_labels(ModelRc::new(VecModel::from(vec![
        text(Msg::Explorer),
        text(Msg::Nodes),
        text(Msg::Scripts),
        text(Msg::Hardware),
        text(Msg::Simulation),
        text(Msg::PcbDesigner),
        text(Msg::SourceControl),
        text(Msg::RunDebug),
        text(Msg::Extensions),
        text(Msg::Settings),
    ])));
    app.set_sidebar_headings(ModelRc::new(VecModel::from(vec![
        text(Msg::ExplorerHeading),
        text(Msg::NodesHeading),
        text(Msg::ScriptsHeading),
        text(Msg::HardwareHeading),
        text(Msg::SimulationHeading),
        text(Msg::PcbDesignerHeading),
        text(Msg::SourceControlHeading),
        text(Msg::RunDebugHeading),
        text(Msg::ExtensionsHeading),
        text(Msg::SettingsHeading),
    ])));
    app.set_sidebar_messages(ModelRc::new(VecModel::from(vec![
        text(Msg::ExplorerMessage),
        text(Msg::NodesMessage),
        text(Msg::ScriptsMessage),
        text(Msg::HardwareMessage),
        text(Msg::SimulationMessage),
        text(Msg::PcbDesignerMessage),
        text(Msg::SourceControlMessage),
        text(Msg::RunDebugMessage),
        text(Msg::ExtensionsMessage),
        text(Msg::SettingsMessage),
    ])));
}

fn main() {
    let app = AppWindow::new().unwrap();
    apply_language(&app, Language::De);
    app.run().unwrap();
}
