use crate::{APP_ID, GUI_VERSION, REPO_URL, UGC_VERSION};
use adw::prelude::AdwDialogExt;
use lact_schema::GIT_COMMIT;
use relm4::{ComponentParts, ComponentSender};

pub struct AboutDialog {
    parent: adw::ApplicationWindow,
}

#[derive(Debug)]
pub enum AboutDialogMsg {
    Show,
}

#[relm4::component(pub)]
impl relm4::Component for AboutDialog {
    type Init = adw::ApplicationWindow;
    type Input = AboutDialogMsg;
    type Output = ();
    type CommandOutput = ();

    view! {
        adw::AboutDialog {
            set_application_name: "Unified GPU Control",
            set_application_icon: APP_ID,
            set_version: UGC_VERSION,
            set_developer_name: "Donta1979",
            set_comments: &format!(
                "Unified GPU monitoring, tuning, Astral Guard and MangoHud configuration.\n\nBased on LACT {GUI_VERSION} ({GIT_COMMIT})."
            ),
            set_developers: &[
                "Donta1979 - Unified GPU Control development and integration",
                "Ilya Zlobintsev - Original LACT developer",
                "LACT contributors",
                "FlightlessMango and MangoHud contributors",
                "Astral Guard / astral-hwmon upstream contributors",
            ],
            set_copyright: "UGC integration © 2026 Donta1979; LACT © 2023 Ilya Zlobintsev and contributors. Third-party components retain their respective copyrights.",
            set_website: REPO_URL,
            set_issue_url: &format!("{REPO_URL}/issues"),
            set_release_notes: r#"<p>Commands and shortcuts</p>
<p>Launch UGC: flatpak run io.github.Donta1979.UnifiedGPUControl</p>
<p>For CLI commands use flatpak run --command=ugc io.github.Donta1979.UnifiedGPUControl followed by the arguments below. Native builds use ugc directly.</p>
<ul>
<li>--help; gui --help; cli --help</li>
<li>gui [--log-level LEVEL] [--tcp-address ADDRESS]</li>
<li>cli [--gpu-id ID] list (alias list-gpus), info, stats, snapshot</li>
<li>cli [--gpu-id ID] power-limit [get | set LIMIT]</li>
<li>cli profile [list | get | set NAME]</li>
<li>cli profile auto-switch [get | enable | disable]</li>
<li>cli [--gpu-id ID] detach | reattach</li>
<li>daemon (native service use only; do not start a second daemon)</li>
</ul>
<p>UGC shortcuts: Ctrl+, Preferences; Ctrl+G Historical Graphs; Ctrl+P Process Monitor; Ctrl+Q Quit. Vulkan feature window: Esc or Ctrl+W closes the window.</p>
<p>MangoHud launch commands (host): Steam launch options: mangohud %command%; terminal: mangohud GAME; OpenGL fallback: mangohud --dlsym GAME; Vulkan environment option: MANGOHUD=1 %command% (Steam).</p>
<p>MangoHud defaults: Right Shift+F12 toggles overlay; Right Shift+F11 changes position; Left Shift+F4 cycles FPS limits; Left Shift+F2 toggles logging; Left Shift+F1 reloads configuration. Installed versions and custom key bindings may differ.</p>"#,
            set_license_type: gtk::License::MitX11,
        }
    }

    fn init(
        parent: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = AboutDialog { parent };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        msg: Self::Input,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match msg {
            AboutDialogMsg::Show => {
                root.present(Some(&self.parent));
            }
        }
        self.update_view(widgets, sender);
    }
}
