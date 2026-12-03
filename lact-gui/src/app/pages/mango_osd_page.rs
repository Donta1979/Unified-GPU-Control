//! MangoHud settings editor. Writes only user-owned configuration after explicit Apply.
use adw::prelude::*;
use gtk::{self, glib};
use std::{
    cell::RefCell,
    env, fs,
    path::PathBuf,
    process::Command,
    rc::Rc,
};

fn config_candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    // Inside Flatpak, prefer the real host MangoHud configuration.
    if env::var_os("FLATPAK_ID").is_some() {
        if let Ok(home) = env::var("HOME") {
            paths.push(PathBuf::from(home).join(".config/MangoHud/MangoHud.conf"));
        }
        return paths;
    }
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            paths.push(PathBuf::from(xdg).join("MangoHud/MangoHud.conf"));
        }
    }
    if let Ok(home) = env::var("HOME") {
        paths.push(PathBuf::from(&home).join(".config/MangoHud/MangoHud.conf"));
        paths.push(PathBuf::from(&home).join(".config/MangoHud.conf"));
    }
    paths.push(PathBuf::from("/etc/MangoHud.conf"));
    paths
}

fn read_config() -> Option<(PathBuf, String)> {
    for path in config_candidates() {
        if let Ok(data) = fs::read_to_string(&path) {
            return Some((path, data));
        }
    }
    None
}

fn config_value<'a>(content: &'a str, key: &str) -> Option<&'a str> {
    // Last uncommented occurrence wins. This is a simple preview, not a full MangoHud parser.
    content
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.starts_with('#') || line.starts_with(';') || line.is_empty() {
                return None;
            }
            let (name, value) = line.split_once('=')?;
            // Ignore trailing comments in ordinary key=value entries.
            let value = value.split('#').next().unwrap_or("").trim();
            if name.trim() == key {
                Some(value)
            } else {
                None
            }
        })
        .last()
}

fn metric_enabled(content: &str, key: &str) -> bool {
    let mut result = false;
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line == key {
            result = true;
        }
        if let Some((name, value)) = line.split_once('=') {
            if name.trim() == key {
                let value = value.split('#').next().unwrap_or("").trim();
                result = !matches!(value, "0" | "false" | "off" | "False" | "OFF");
            }
        }
    }
    result
}

// Preserve unknown MangoHud options and comments while changing only selected keys.
fn set_option(content: &str, key: &str, enabled: bool) -> String {
    let mut lines: Vec<String> = content.lines().map(str::to_owned).collect();
    let mut found = false;
    for line in &mut lines {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        let option = trimmed
            .split_once('=')
            .map(|(k, _)| k.trim())
            .unwrap_or(trimmed);
        if option == key {
            if !found {
                *line = format!("{key}={}", if enabled { "1" } else { "0" });
                found = true;
            } else {
                *line = format!("# UGC: superseded duplicate: {line}");
            }
        }
    }
    if !found {
        lines.push(format!("{key}={}", if enabled { "1" } else { "0" }));
    }
    let mut result = lines.join("\n");
    result.push('\n');
    result
}

// Update a scalar option while retaining unrelated settings and comments.
fn set_value_option(content: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = content.lines().map(str::to_owned).collect();
    let mut found = false;
    for line in &mut lines {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        let option = trimmed
            .split_once('=')
            .map(|(k, _)| k.trim())
            .unwrap_or(trimmed);
        if option == key {
            if !found {
                *line = format!("{key}={value}");
                found = true;
            } else {
                *line = format!("# UGC: superseded duplicate: {line}");
            }
        }
    }
    if !found {
        lines.push(format!("{key}={value}"));
    }
    format!("{}\n", lines.join("\n"))
}

// Native MangoHud RGB values; no changes to MangoHud itself.
const TEXT_COLORS: &[(&str, &str)] = &[
    ("text_color", "General text"),
    ("gpu_color", "GPU"),
    ("cpu_color", "CPU"),
    ("vram_color", "VRAM"),
    ("ram_color", "RAM"),
    ("engine_color", "VULKAN / engine"),
];
const DIMMER_MARKER: &str = "# UGC text dimmer: ";

fn rgb(value: &str) -> Option<u32> {
    let value = value.trim();
    if value.len() != 6 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(value, 16).ok()
}

fn dim_rgb(color: u32, level: u32) -> String {
    let factor = 100 - level.min(100) * 95 / 100;
    let channel = |shift: u32| {
        let c = (color >> shift) & 255;
        if c == 0 { 0 } else { ((c * factor + 50) / 100).max(1) }
    };
    format!("{:02X}{:02X}{:02X}", channel(16), channel(8), channel(0))
}

fn color_default(key: &str) -> &'static str {
    match key {
        "gpu_color" => "2E9762",
        "cpu_color" => "2E97CB",
        "vram_color" => "AD64C1",
        "ram_color" => "C26693",
        "engine_color" => "EB5B5B",
        _ => "FFFFFF",
    }
}

fn color_state(content: &str, key: &str) -> (String, u32) {
    let current = config_value(content, key).unwrap_or_else(|| color_default(key));
    let prefix = format!("{DIMMER_MARKER}{key} ");
    for line in content.lines().rev() {
        let marker = line.strip_prefix(&prefix).or_else(|| {
            if key == "text_color" { line.strip_prefix(DIMMER_MARKER) } else { None }
        });
        if let Some(marker) = marker {
            if let Some((base, level)) = marker.split_once(' ') {
                if let (Some(base_rgb), Ok(level)) = (rgb(base), level.parse::<u32>()) {
                    if level <= 100 && dim_rgb(base_rgb, level).eq_ignore_ascii_case(current) {
                        return (base.to_owned(), level);
                    }
                }
            }
        }
    }
    (current.to_owned(), 0)
}

fn text_dimmer_state(content: &str) -> (String, u32) {
    color_state(content, "text_color")
}

fn write_color_dimmer(content: &str, key: &str, base: u32, level: u32) -> String {
    let prefix = format!("{DIMMER_MARKER}{key} ");
    let clean = content.lines().filter(|line| {
        !line.starts_with(&prefix) && !(key == "text_color" && line.strip_prefix(DIMMER_MARKER)
            .and_then(|m| m.split_once(' ')).is_some_and(|(base, _)| rgb(base).is_some()))
    }).collect::<Vec<_>>().join("\n");
    let mut result = set_value_option(&clean, key, &dim_rgb(base, level));
    if level != 0 {
        result.push_str(&format!("{prefix}{base:06X} {level}\n"));
    }
    result
}

#[cfg(test)]
mod color_tests {
    use super::*;
    #[test]
    fn all_six_colors_restore() {
        let mut content = String::new();
        for &(key, _) in TEXT_COLORS {
            let base = rgb(color_default(key)).unwrap();
            content = write_color_dimmer(&content, key, base, 100);
            assert_eq!(color_state(&content, key), (color_default(key).into(), 100));
            content = write_color_dimmer(&content, key, base, 0);
            assert_eq!(config_value(&content, key), Some(color_default(key)));
        }
        assert_eq!(TEXT_COLORS.len(), 6);
    }
    #[test]
    fn dimmer_round_trip_and_external_edit() {
        assert_eq!(dim_rgb(0xffffff, 0), "FFFFFF");
        assert_eq!(dim_rgb(0xffffff, 100), "0D0D0D");
        let content = write_color_dimmer("fps_limit=60\n", "text_color", 0xabcdef, 75);
        assert_eq!(text_dimmer_state(&content), ("ABCDEF".into(), 75));
        assert_eq!(text_dimmer_state(&set_value_option(&content, "text_color", "123456")), ("123456".into(), 0));
        assert!(write_color_dimmer(&content, "text_color", 0xabcdef, 0).contains("text_color=ABCDEF"));
        assert!(content.contains("fps_limit=60"));
        assert!(rgb("invalid").is_none());
    }
}

const POSITIONS: &[&str] = &[
    "top-left",
    "top-center",
    "top-right",
    "middle-left",
    "middle-center",
    "middle-right",
    "bottom-left",
    "bottom-center",
    "bottom-right",
];
fn load_position(
    content: &str,
    dropdown: &gtk::DropDown,
    x: &gtk::SpinButton,
    y: &gtk::SpinButton,
    opacity: &gtk::SpinButton,
) {
    let current = config_value(content, "position").unwrap_or("top-left");
    dropdown.set_selected(POSITIONS.iter().position(|p| *p == current).unwrap_or(0) as u32);
    x.set_value(
        config_value(content, "offset_x")
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0)
            .clamp(0.0, 1000000.0),
    );
    y.set_value(
        config_value(content, "offset_y")
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0)
            .clamp(0.0, 1000000.0),
    );
    opacity.set_value(
        config_value(content, "background_alpha")
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.4)
            .clamp(0.0, 1.0),
    );
}

fn save_mangohud(content: &str) -> Result<PathBuf, String> {
    // Never write a system-wide file. Only the current user's config is managed.
    let home = env::var("HOME").map_err(|e| e.to_string())?;
    let base = if env::var_os("FLATPAK_ID").is_some() {
        // Write the host configuration used by native MangoHud.
        PathBuf::from(&home).join(".config")
    } else {
        env::var("XDG_CONFIG_HOME")
            .ok()
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(&home).join(".config"))
    };
    let path = base.join("MangoHud/MangoHud.conf");
    let dir = path.parent().ok_or("Invalid config directory")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    // Refuse symlinks: don't follow a malicious or accidental redirect.
    if path.is_symlink() {
        return Err("Configuration is a symlink; refusing to overwrite it".into());
    }
    if path.exists() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs();
        let backup = dir.join(format!("MangoHud.conf.ugc-backup-{stamp}"));
        fs::copy(&path, backup).map_err(|e| format!("Backup failed: {e}"))?;
    }
    let staged = dir.join(format!(".MangoHud.conf.ugc-{}", std::process::id()));
    fs::write(&staged, content).map_err(|e| e.to_string())?;
    fs::rename(&staged, &path).map_err(|e| e.to_string())?;
    Ok(path)
}

// Locate optional external test utilities without invoking a shell.
fn available_program(name: &str) -> bool {
    env::var_os("PATH")
        .map(|paths| {
            env::split_paths(&paths).any(|dir| {
                let candidate = dir.join(name);
                candidate.is_file() && !candidate.is_symlink()
            })
        })
        .unwrap_or(false)
}

fn launch_osd_test() -> Result<&'static str, String> {
    // Flatpak cannot directly execute the host's MangoHud installation.
    // Use flatpak-spawn to launch the already-installed host utilities.
    if env::var_os("FLATPAK_ID").is_some() {
        if !available_program("flatpak-spawn") {
            return Err("flatpak-spawn is unavailable inside this Flatpak.".into());
        }

        let mut cmd = Command::new("flatpak-spawn");
        cmd.args([
            "--host",
            "/usr/bin/mangohud",
            "/usr/bin/vkcube",
            "--width",
            "3440",
            "--height",
            "1440",
        ]);

        cmd.spawn()
            .map_err(|e| format!("Could not launch host MangoHud/VKCUBE test: {e}"))?;

        return Ok("host MangoHud fullscreen Vulkan test (vkcube)");
    }

    // Preserve the original native-launch behavior outside Flatpak.
    if !available_program("mangohud") {
        return Err(
            "MangoHud launcher not found in PATH. Install MangoHud to test the actual overlay."
                .into(),
        );
    }

    let (program, description): (&str, &str) = if available_program("vkcube") {
        ("vkcube", "fullscreen Vulkan test (vkcube)")
    } else if available_program("glxgears") {
        ("glxgears", "OpenGL test window (glxgears)")
    } else {
        return Err("No graphics test program found. Install vkcube (recommended) or glxgears to use Test OSD.".into());
    };

    let mut cmd = Command::new("mangohud");
    if program == "glxgears" {
        cmd.arg("--dlsym");
    }
    cmd.arg(program);
    if program == "vkcube" {
        cmd.args(["--width", "3440", "--height", "1440"]);
    }

    // A test window must not change UGC, LACT, or MangoHud settings.
    cmd.spawn()
        .map_err(|e| format!("Could not start MangoHud test: {e}"))?;
    Ok(description)
}

pub fn make_mango_osd_page() -> gtk::Box {
    let root = gtk::Box::new(gtk::Orientation::Vertical, 14);
    root.set_margin_top(20);
    root.set_margin_bottom(20);
    root.set_margin_start(20);
    root.set_margin_end(20);
    let title = gtk::Label::new(Some("MangoHud OSD — Settings"));
    title.add_css_class("title-2");
    title.set_xalign(0.0);
    root.append(&title);
    let note = gtk::Label::new(Some(
        "Configure MangoHud metrics below. Changes are written only after you select Save; existing settings are backed up.",
    ));
    note.set_wrap(true);
    note.set_xalign(0.0);
    root.append(&note);
    let source = gtk::Label::new(Some("Checking configuration…"));
    source.set_xalign(0.0);
    source.set_wrap(true);
    root.append(&source);
    let editor_title = gtk::Label::new(Some("Metric visibility"));
    editor_title.add_css_class("title-3");
    editor_title.set_xalign(0.0);
    root.append(&editor_title);
    let editor_note = gtk::Label::new(Some(
        "Select metrics to show in MangoHud. Save creates a timestamped backup and preserves other configuration entries. Per-game overrides may take precedence.",
    ));
    editor_note.set_wrap(true);
    editor_note.set_xalign(0.0);
    root.append(&editor_note);
    let editor_grid = gtk::Grid::new();
    editor_grid.set_row_spacing(8);
    editor_grid.set_column_spacing(18);
    const METRICS: &[(&str, &str)] = &[
        ("fps", "FPS"),
        ("frame_timing", "Frame timing"),
        ("gpu_temp", "GPU temperature"),
        ("gpu_core_clock", "GPU core clock"),
        ("gpu_mem_clock", "GPU memory clock"),
        ("gpu_power", "GPU power"),
        ("gpu_fan", "GPU fan"),
        ("cpu_temp", "CPU temperature"),
        ("cpu_mhz", "CPU clock"),
        ("vram", "VRAM usage"),
        ("ram", "System RAM"),
        ("frametime", "Frametime graph"),
    ];
    let toggles: Rc<RefCell<Vec<(&'static str, gtk::CheckButton)>>> =
        Rc::new(RefCell::new(Vec::new()));
    let initial = read_config().map(|(_, c)| c).unwrap_or_default();
    for (i, (key, label)) in METRICS.iter().enumerate() {
        let toggle = gtk::CheckButton::with_label(label);
        toggle.set_active(metric_enabled(&initial, key));
        editor_grid.attach(&toggle, (i % 4) as i32, (i / 4) as i32, 1, 1);
        toggles.borrow_mut().push((key, toggle));
    }
    root.append(&editor_grid);

    // Native MangoHud FPS limiter. Zero means unlimited.
    let appearance = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    appearance.set_halign(gtk::Align::Start);
    appearance.set_hexpand(false);
    let limiter = gtk::Box::new(gtk::Orientation::Vertical, 4);
    limiter.append(&gtk::Label::new(Some("FPS Limiter")));
    let fps_limit_entry = gtk::Entry::new();
    fps_limit_entry.set_width_chars(9);
    fps_limit_entry.set_max_width_chars(12);
    fps_limit_entry.set_text(config_value(&initial, "fps_limit").unwrap_or("0"));
    fps_limit_entry.set_tooltip_text(Some("0 = unlimited; comma-separated limits supported."));
    limiter.append(&fps_limit_entry);
    appearance.append(&limiter);
    let colors_button = gtk::Button::with_label("Edit Colors");
    let popup = gtk::Window::builder()
        .title("OSD Text Colors")
        .hide_on_close(true)
        .resizable(false)
        .build();
    let color_grid = gtk::Grid::new();
    color_grid.set_row_spacing(6);
    color_grid.set_column_spacing(10);
    color_grid.set_margin_top(10);
    color_grid.set_margin_bottom(10);
    color_grid.set_margin_start(10);
    color_grid.set_margin_end(10);
    let (base_text, initial_dim) = text_dimmer_state(&initial);
    let mut color_entries = Vec::new();
    for (index, &(key, label)) in TEXT_COLORS.iter().enumerate() {
        let entry = gtk::Entry::new();
        entry.set_width_chars(9);
        entry.set_placeholder_text(Some("Default"));
        entry.set_text(&color_state(&initial, key).0);
        color_grid.attach(&gtk::Label::new(Some(label)), 0, index as i32, 1, 1);
        color_grid.attach(&entry, 1, index as i32, 1, 1);
        color_entries.push((key, entry));
    }
    let hint = gtk::Label::new(Some("RGB hex, e.g. FFFFFF. Save to apply."));
    color_grid.attach(&hint, 0, TEXT_COLORS.len() as i32, 2, 1);
    popup.set_child(Some(&color_grid));
    let done = gtk::Button::with_label("Done");
    color_grid.attach(&done, 1, TEXT_COLORS.len() as i32 + 1, 1, 1);
    {
        let popup = popup.downgrade();
        done.connect_clicked(move |_| {
            if let Some(popup) = popup.upgrade() { popup.set_visible(false); }
        });
    }
    colors_button.connect_clicked(move |button| {
        if let Some(parent) = button.root().and_then(|root| root.downcast::<gtk::Window>().ok()) {
            popup.set_transient_for(Some(&parent));
        }
        popup.present();
    });
    let dimmer_column = gtk::Box::new(gtk::Orientation::Vertical, 4);
    dimmer_column.append(&gtk::Label::new(Some("OSD HDR Dimmer")));
    let dimmer = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0);
    dimmer_column.set_hexpand(false);
    dimmer.set_hexpand(false);
    dimmer.set_size_request(200, -1);
    dimmer.set_draw_value(false);
    dimmer.set_value(initial_dim as f64);
    dimmer.set_tooltip_text(Some("Left = original colors, right = darker. Save to apply."));
    dimmer_column.append(&dimmer);
    let endpoints = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    let original = gtk::Label::new(Some("Original"));
    original.set_hexpand(true);
    original.set_xalign(0.0);
    endpoints.append(&original);
    endpoints.append(&gtk::Label::new(Some("Darker")));
    dimmer_column.append(&endpoints);
    appearance.append(&dimmer_column);
    let colors_column = gtk::Box::new(gtk::Orientation::Vertical, 4);
    colors_column.append(&gtk::Label::new(Some("OSD Text Colors")));
    colors_column.append(&colors_button);
    appearance.append(&colors_column);
    root.append(&appearance);
    let color_baseline = Rc::new(RefCell::new((base_text, initial_dim,
        color_entries.iter().map(|(_, e)| e.text().to_string()).collect::<Vec<_>>())));

    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let save = gtk::Button::with_label("Save MangoHud settings");
    save.add_css_class("suggested-action");
    let reload = gtk::Button::with_label("Reload saved settings");
    let test_osd = gtk::Button::with_label("▶ Test OSD");
    test_osd.set_tooltip_text(Some(
        "Launch a real MangoHud test window using your saved configuration",
    ));
    let feedback = gtk::Label::new(Some("No changes saved yet."));
    feedback.set_wrap(true);
    feedback.set_xalign(0.0);
    actions.append(&save);
    actions.append(&reload);
    actions.append(&test_osd);
    root.append(&actions);
    root.append(&feedback);
    {
        let feedback = feedback.clone();
        test_osd.connect_clicked(move |_| {
            match launch_osd_test() {
                Ok(description) => feedback.set_text(&format!("Started {description} with MangoHud. Close the test window when finished. Uses saved settings; unsaved edits are not included.")),
                Err(err) => feedback.set_text(&format!("Test OSD unavailable: {err}")),
            }
        });
    }
    let heading = gtk::Label::new(Some("Overlay placement"));
    heading.add_css_class("title-3");
    heading.set_xalign(0.0);
    root.append(&heading);
    // Four equally expanding columns: centered headings above centered read-only values.
    let grid = gtk::Grid::new();
    grid.set_column_spacing(12);
    grid.set_row_spacing(6);
    let mut placement_values = Vec::new();
    for (column, heading) in [
        "Position preset",
        "Horizontal offset",
        "Vertical offset",
        "Background opacity",
    ]
    .iter()
    .enumerate()
    {
        let heading_label = gtk::Label::new(Some(heading));
        heading_label.set_xalign(0.5);
        heading_label.set_hexpand(true);
        grid.attach(&heading_label, column as i32, 0, 1, 1);
        let value_label = gtk::Label::new(Some("Not loaded"));
        value_label.set_xalign(0.5);
        value_label.set_hexpand(true);
        value_label.set_wrap(true);
        value_label.add_css_class("dim-label");
        grid.attach(&value_label, column as i32, 1, 1, 1);
        placement_values.push(value_label);
    }
    let position = placement_values[0].clone();
    let offset_x = placement_values[1].clone();
    let offset_y = placement_values[2].clone();
    let alpha = placement_values[3].clone();
    root.append(&grid);
    let placement_editor = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let position_select = gtk::DropDown::from_strings(POSITIONS);
    placement_editor.append(&gtk::Label::new(Some("Position:")));
    placement_editor.append(&position_select);
    let opacity_spin = gtk::SpinButton::with_range(0.0, 1.0, 0.05);
    opacity_spin.set_digits(2);
    placement_editor.append(&gtk::Label::new(Some("Background opacity:")));
    placement_editor.append(&opacity_spin);
    root.append(&placement_editor);
    // v1.0: top-left-origin positioning sandbox, strictly preview-only.
    // Slider bounds follow a user-selected viewport size; exact coordinate entry
    // accepts values outside those bounds. Nothing is written to MangoHud.
    let preview_title = gtk::Label::new(Some("OSD positioning — X/Y offsets"));
    preview_title.add_css_class("title-3");
    preview_title.set_xalign(0.0);
    root.append(&preview_title);
    let preview_help = gtk::Label::new(Some(
        "X/Y are offsets from the selected MangoHud position preset. The small diagram is illustrative; Save writes these offsets to MangoHud. Some games require restarting the overlay to pick up changes.",
    ));
    preview_help.set_wrap(true);
    preview_help.set_xalign(0.0);
    root.append(&preview_help);

    let dimensions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    dimensions.append(&gtk::Label::new(Some("Preview resolution:")));
    let width_spin = gtk::SpinButton::with_range(320.0, 16384.0, 1.0);
    width_spin.set_value(3440.0);
    let height_spin = gtk::SpinButton::with_range(240.0, 8640.0, 1.0);
    height_spin.set_value(1440.0);
    // Broad convenience presets: handhelds, legacy PC, 16:9, 16:10,
    // ultrawide, super-ultrawide and high-resolution desktop displays.
    // These are not an exhaustive list of monitor modes. Custom entry always works.
    const RESOLUTIONS: &[(&str, u32, u32)] = &[
        ("Custom / manual", 0, 0),
        ("Handheld · 640 × 480", 640, 480),
        ("Handheld · 800 × 480", 800, 480),
        ("Handheld · 960 × 544", 960, 544),
        ("Handheld · 1024 × 600", 1024, 600),
        ("Handheld · 1280 × 720", 1280, 720),
        ("Handheld · 1280 × 800", 1280, 800),
        ("Handheld · 1600 × 900", 1600, 900),
        ("Handheld · 1920 × 1080", 1920, 1080),
        ("Handheld · 1920 × 1200", 1920, 1200),
        ("Legacy PC · 800 × 600", 800, 600),
        ("Legacy PC · 1024 × 768", 1024, 768),
        ("Legacy PC · 1152 × 864", 1152, 864),
        ("Legacy PC · 1280 × 1024", 1280, 1024),
        ("Legacy PC · 1360 × 768", 1360, 768),
        ("Legacy PC · 1366 × 768", 1366, 768),
        ("Standard · 1600 × 900", 1600, 900),
        ("Standard · 1920 × 1080", 1920, 1080),
        ("Standard · 2048 × 1152", 2048, 1152),
        ("Standard · 2560 × 1440", 2560, 1440),
        ("Standard · 3200 × 1800", 3200, 1800),
        ("Standard · 3840 × 2160", 3840, 2160),
        ("16:10 · 1280 × 800", 1280, 800),
        ("16:10 · 1440 × 900", 1440, 900),
        ("16:10 · 1680 × 1050", 1680, 1050),
        ("16:10 · 1920 × 1200", 1920, 1200),
        ("16:10 · 2560 × 1600", 2560, 1600),
        ("16:10 · 2880 × 1800", 2880, 1800),
        ("16:10 · 3200 × 2000", 3200, 2000),
        ("16:10 · 3840 × 2400", 3840, 2400),
        ("Ultrawide · 2560 × 1080", 2560, 1080),
        ("Ultrawide · 3440 × 1440", 3440, 1440),
        ("Ultrawide · 3840 × 1600", 3840, 1600),
        ("Ultrawide · 5120 × 2160", 5120, 2160),
        ("Super ultrawide · 3840 × 1080", 3840, 1080),
        ("Super ultrawide · 5120 × 1440", 5120, 1440),
        ("Super ultrawide · 7680 × 2160", 7680, 2160),
        ("High resolution · 4096 × 2160", 4096, 2160),
        ("High resolution · 5120 × 2880", 5120, 2880),
        ("High resolution · 6016 × 3384", 6016, 3384),
        ("High resolution · 7680 × 4320", 7680, 4320),
    ];
    let preset_names: Vec<&str> = RESOLUTIONS.iter().map(|(name, _, _)| *name).collect();
    let resolution_presets = gtk::DropDown::from_strings(&preset_names);
    // The preview defaults to 3440x1440, but presets are always optional.
    // Derive the preset index from its dimensions rather than relying on list order.
    let default_preset = RESOLUTIONS
        .iter()
        .position(|(_, w, h)| *w == 3440 && *h == 1440)
        .unwrap_or(0);
    resolution_presets.set_selected(default_preset as u32);
    dimensions.append(&gtk::Label::new(Some("Preset:")));
    dimensions.append(&resolution_presets);
    dimensions.append(&width_spin);
    dimensions.append(&gtk::Label::new(Some("×")));
    dimensions.append(&height_spin);
    root.append(&dimensions);
    let resolution_note = gtk::Label::new(Some(
        "Choose a handheld, standard, ultrawide or high-resolution preset, or enter any width and height manually. Presets do not restrict your coordinates. Display detection is not yet implemented.",
    ));
    resolution_note.set_wrap(true);
    resolution_note.set_xalign(0.0);
    root.append(&resolution_note);
    // Manual dimensions switch the dropdown to Custom so the UI never claims
    // that a preset is active when the entered resolution differs.
    // The guard prevents preset selection from immediately resetting to Custom.
    let applying_preset = std::rc::Rc::new(std::cell::Cell::new(false));
    {
        let guard = applying_preset.clone();
        let width_spin = width_spin.clone();
        let height_spin = height_spin.clone();
        let dropdown = resolution_presets.clone();
        dropdown.connect_selected_notify(move |dropdown| {
            if let Some((_, w, h)) = RESOLUTIONS.get(dropdown.selected() as usize) {
                if *w > 0 && *h > 0 {
                    guard.set(true);
                    width_spin.set_value(*w as f64);
                    height_spin.set_value(*h as f64);
                    guard.set(false);
                }
            }
        });
    }
    for dimension in [&width_spin, &height_spin] {
        let guard = applying_preset.clone();
        let dropdown = resolution_presets.clone();
        dimension.connect_value_changed(move |_| {
            if !guard.get() && dropdown.selected() != 0 {
                dropdown.set_selected(0);
            }
        });
    }

    let x_adjustment = gtk::Adjustment::new(0.0, 0.0, 3440.0, 1.0, 10.0, 0.0);
    let y_adjustment = gtk::Adjustment::new(0.0, 0.0, 1440.0, 1.0, 10.0, 0.0);
    let controls = gtk::Grid::new();
    controls.set_column_spacing(12);
    controls.set_row_spacing(8);
    let x_slider = gtk::Scale::new(gtk::Orientation::Horizontal, Some(&x_adjustment));
    let y_slider = gtk::Scale::new(gtk::Orientation::Horizontal, Some(&y_adjustment));
    x_slider.set_hexpand(true);
    y_slider.set_hexpand(true);
    x_slider.set_draw_value(false);
    y_slider.set_draw_value(false);
    // Exact entries can extend the slider range beyond the viewport when necessary.
    let x_spin = gtk::SpinButton::with_range(0.0, 1000000.0, 1.0);
    let y_spin = gtk::SpinButton::with_range(0.0, 1000000.0, 1.0);
    x_spin.set_numeric(true);
    y_spin.set_numeric(true);
    controls.attach(&gtk::Label::new(Some("X (px)")), 0, 0, 1, 1);
    controls.attach(&x_slider, 1, 0, 1, 1);
    controls.attach(&x_spin, 2, 0, 1, 1);
    controls.attach(&gtk::Label::new(Some("Y (px)")), 0, 1, 1, 1);
    controls.attach(&y_slider, 1, 1, 1, 1);
    controls.attach(&y_spin, 2, 1, 1, 1);
    root.append(&controls);

    let frame = gtk::Frame::new(Some(
        "Aspect-correct viewport preview (not actual game rendering)",
    ));
    let canvas = gtk::DrawingArea::new();
    canvas.set_content_width(310);
    canvas.set_content_height(130);
    canvas.set_hexpand(false);
    canvas.set_draw_func({
        let x_spin = x_spin.clone();
        let y_spin = y_spin.clone();
        let width_spin = width_spin.clone();
        let height_spin = height_spin.clone();
        let position_select = position_select.clone();
        move |_, cr, w, h| {
            let w = w as f64;
            let h = h as f64;
            cr.set_source_rgb(0.075, 0.095, 0.12);
            let _ = cr.paint();
            cr.set_source_rgb(0.25, 0.34, 0.40);
            cr.set_line_width(1.0);
            cr.move_to(0.0, 0.0);
            cr.line_to(w, 0.0);
            cr.move_to(0.0, 0.0);
            cr.line_to(0.0, h);
            let _ = cr.stroke();
            let vw = width_spin.value().max(1.0);
            let vh = height_spin.value().max(1.0);
            // Fit the actual selected aspect ratio inside the preview area.
            // The older prototype stretched every resolution into 620x260,
            // which misrepresented handheld and portrait-ish viewports.
            let scale = (w / vw).min(h / vh);
            let screen_w = vw * scale;
            let screen_h = vh * scale;
            let origin_x = (w - screen_w) / 2.0;
            let origin_y = (h - screen_h) / 2.0;
            cr.set_source_rgb(0.12, 0.16, 0.20);
            cr.rectangle(origin_x, origin_y, screen_w, screen_h);
            let _ = cr.fill();
            cr.set_source_rgb(0.32, 0.42, 0.50);
            cr.rectangle(
                origin_x + 0.5,
                origin_y + 0.5,
                screen_w - 1.0,
                screen_h - 1.0,
            );
            let _ = cr.stroke();
            // Clip the illustrative OSD to the selected screen, not the
            // entire widget; out-of-bounds coordinates stay unchanged.
            let _ = cr.save();
            cr.rectangle(origin_x, origin_y, screen_w, screen_h);
            cr.clip();
            let preset = POSITIONS
                .get(position_select.selected() as usize)
                .copied()
                .unwrap_or("top-left");
            let anchor_x = if preset.ends_with("right") {
                (screen_w - 92.0).max(0.0)
            } else if preset.ends_with("center") {
                (screen_w - 92.0).max(0.0) / 2.0
            } else {
                0.0
            };
            let anchor_y = if preset.starts_with("bottom") {
                (screen_h - 34.0).max(0.0)
            } else if preset.starts_with("middle") {
                (screen_h - 34.0).max(0.0) / 2.0
            } else {
                0.0
            };
            let px = origin_x + anchor_x + x_spin.value() * scale;
            let py = origin_y + anchor_y + y_spin.value() * scale;
            cr.set_source_rgb(0.20, 0.68, 0.49);
            cr.rectangle(px, py, 92.0, 34.0);
            let _ = cr.fill();
            cr.set_source_rgb(1.0, 1.0, 1.0);
            cr.move_to(px + 6.0, py + 20.0);
            let _ = cr.show_text("GPU | FPS");
            let _ = cr.restore();
        }
    });
    {
        let canvas = canvas.clone();
        position_select.connect_selected_notify(move |_| canvas.queue_draw());
    }
    frame.set_child(Some(&canvas));
    let preview_expander = gtk::Expander::new(Some("Viewport preview (show / hide)"));
    preview_expander.set_expanded(true);
    preview_expander.set_child(Some(&frame));
    root.append(&preview_expander);

    // Bidirectional slider / exact-value synchronization without recursive updates.
    {
        let x_spin = x_spin.clone();
        x_slider.connect_value_changed(move |slider| x_spin.set_value(slider.value()));
    }
    {
        let y_spin = y_spin.clone();
        y_slider.connect_value_changed(move |slider| y_spin.set_value(slider.value()));
    }
    {
        let x_slider = x_slider.clone();
        let canvas = canvas.clone();
        x_spin.connect_value_changed(move |spin| {
            // Keep the slider and exact input synchronized, even beyond the viewport.
            // GTK Scale clamps values to its adjustment upper bound.
            let upper = x_slider.adjustment().upper();
            if spin.value() > upper {
                x_slider.adjustment().set_upper(spin.value());
            }
            x_slider.set_value(spin.value());
            canvas.queue_draw();
        });
    }
    {
        let y_slider = y_slider.clone();
        let canvas = canvas.clone();
        y_spin.connect_value_changed(move |spin| {
            let upper = y_slider.adjustment().upper();
            if spin.value() > upper {
                y_slider.adjustment().set_upper(spin.value());
            }
            y_slider.set_value(spin.value());
            canvas.queue_draw();
        });
    }
    for (dimension, slider, spin) in [
        (&width_spin, &x_slider, &x_spin),
        (&height_spin, &y_slider, &y_spin),
    ] {
        let slider = slider.clone();
        let spin = spin.clone();
        let canvas = canvas.clone();
        dimension.connect_value_changed(move |dimension| {
            let extent = dimension.value();
            // Keep the full entered coordinate representable after resolution changes.
            slider.adjustment().set_upper(extent.max(spin.value()));
            slider.set_value(spin.value());
            canvas.queue_draw();
        });
    }
    let reset = gtk::Button::with_label("Reset offsets (X=0, Y=0)");
    {
        let x_spin = x_spin.clone();
        let y_spin = y_spin.clone();
        reset.connect_clicked(move |_| {
            x_spin.set_value(0.0);
            y_spin.set_value(0.0);
        });
    }
    root.append(&reset);

    // Load editable placement once. Periodic status refresh never discards unsaved edits.
    load_position(&initial, &position_select, &x_spin, &y_spin, &opacity_spin);
    {
        let toggles = toggles.clone();
        let feedback = feedback.clone();
        let position_select = position_select.clone();
        let x_spin = x_spin.clone();
        let y_spin = y_spin.clone();
        let opacity_spin = opacity_spin.clone();
        let fps_limit_entry = fps_limit_entry.clone();
        let color_entries = color_entries.clone();
        let dimmer = dimmer.clone();
        let color_baseline = color_baseline.clone();
        save.connect_clicked(move |_| {
            let mut content = read_config()
                .filter(|(p, _)| !p.starts_with("/etc/"))
                .map(|(_, c)| c)
                .unwrap_or_default();
            for (key, toggle) in toggles.borrow().iter() {
                content = set_option(&content, key, toggle.is_active());
            }
            let selected = POSITIONS
                .get(position_select.selected() as usize)
                .copied()
                .unwrap_or("top-left");
            content = set_value_option(&content, "position", selected);
            content = set_value_option(&content, "offset_x", &format!("{}", x_spin.value() as i64));
            content = set_value_option(&content, "offset_y", &format!("{}", y_spin.value() as i64));
            content = set_value_option(
                &content,
                "background_alpha",
                &format!("{:.2}", opacity_spin.value()),
            );
            let limits = fps_limit_entry.text();
            let limits = limits.trim();
            if !limits.is_empty() {
                let valid = limits.split(',').all(|part| {
                    let part = part.trim();
                    !part.is_empty()
                        && part.parse::<u32>().is_ok()
                });
                if !valid {
                    feedback.set_text(
                        "Invalid FPS limits. Use non-negative integers separated by commas, for example 60,120,144,0."
                    );
                    return;
                }
                let normalized = limits.split(',')
                    .map(str::trim)
                    .collect::<Vec<_>>()
                    .join(",");
                content = set_value_option(&content, "fps_limit", &normalized);
            }

            let mut values = color_entries.iter().map(|(_, e)| e.text().trim().to_owned()).collect::<Vec<_>>();
            let level = dimmer.value() as u32;
            let baseline = color_baseline.borrow();
            for (index, (key, _)) in color_entries.iter().enumerate() {
                if values[index] == baseline.2[index] && level == baseline.1
                    && (level == 0 || color_state(&content, key).1 == level) {
                    continue;
                }
                let base = if values[index] == baseline.2[index] { color_state(&content, key).0 } else { values[index].clone() };
                let Some(color) = rgb(&base) else {
                    feedback.set_text("Enter six hexadecimal RGB digits for each changed color.");
                    return;
                };
                content = write_color_dimmer(&content, key, color, level);
                values[index] = base;
            }
            drop(baseline);
            match save_mangohud(&content) {
                Ok(path) => {
                    for ((_, entry), value) in color_entries.iter().zip(&values) {
                        entry.set_text(value);
                    }
                    *color_baseline.borrow_mut() = (values[0].clone(), level, values);
                    feedback.set_text(&format!("Saved: {}. Restart or reload MangoHud in the game to see changes.", path.display()));
                },
                Err(err) => feedback.set_text(&format!("Save failed; check permissions: {err}")),
            }
        });
    }
    {
        let toggles = toggles.clone();
        let feedback = feedback.clone();
        let position_select = position_select.clone();
        let x_spin = x_spin.clone();
        let y_spin = y_spin.clone();
        let opacity_spin = opacity_spin.clone();
        let fps_limit_entry = fps_limit_entry.clone();
        let color_entries = color_entries.clone();
        let dimmer = dimmer.clone();
        let color_baseline = color_baseline.clone();
        reload.connect_clicked(move |_| {
            let content = read_config().map(|(_, c)| c).unwrap_or_default();
            for (key, toggle) in toggles.borrow().iter() {
                toggle.set_active(metric_enabled(&content, key));
            }
            load_position(&content, &position_select, &x_spin, &y_spin, &opacity_spin);
            fps_limit_entry.set_text(config_value(&content, "fps_limit").unwrap_or("0"));
            let (base, level) = text_dimmer_state(&content);
            for (key, entry) in &color_entries {
                entry.set_text(&color_state(&content, key).0);
            }
            dimmer.set_value(level as f64);
            *color_baseline.borrow_mut() = (base, level, color_entries.iter().map(|(_, e)| e.text().to_string()).collect());
            feedback.set_text("Settings reloaded from disk; no files changed.");
        });
    }

    let metrics_title = gtk::Label::new(Some("Metrics"));
    metrics_title.add_css_class("title-3");
    metrics_title.set_xalign(0.0);
    root.append(&metrics_title);
    let metrics = gtk::Grid::new();
    metrics.set_column_spacing(16);
    metrics.set_row_spacing(8);
    let keys = [
        "fps",
        "frame_timing",
        "gpu_stats",
        "gpu_temp",
        "cpu_stats",
        "cpu_temp",
        "vram",
        "ram",
    ];
    let mut labels: Vec<gtk::Label> = Vec::new();
    for (i, key) in keys.iter().enumerate() {
        let item = gtk::Box::new(gtk::Orientation::Vertical, 3);
        item.set_hexpand(true);
        let name = gtk::Label::new(Some(key));
        name.set_xalign(0.5);
        let status = gtk::Label::new(Some("Not loaded"));
        status.set_xalign(0.5);
        status.set_wrap(true);
        status.add_css_class("dim-label");
        item.append(&name);
        item.append(&status);
        metrics.attach(&item, (i % 4) as i32, (i / 4) as i32, 1, 1);
        labels.push(status);
    }
    root.append(&metrics);
    let caveat = gtk::Label::new(Some(
        "This preview reads only the first accessible global configuration file. MangoHud can also use per-game configs, environment overrides, and Flatpak-specific settings. Save writes the selected position, offsets and opacity to the global MangoHud configuration. The viewport diagram is illustrative, not an exact renderer. Per-game overrides may take precedence.",
    ));
    caveat.set_xalign(0.0);
    caveat.set_wrap(true);
    caveat.add_css_class("dim-label");
    root.append(&caveat);
    let refresh_page = root.downgrade();
    let refresh = move || {
        let Some(page) = refresh_page.upgrade() else {
            return glib::ControlFlow::Break;
        };
        if !page.is_mapped() {
            return glib::ControlFlow::Continue;
        }
        if let Some((path, content)) = read_config() {
            source.set_text(&format!("Global configuration: {}", path.display()));
            position.set_text(
                config_value(&content, "position").unwrap_or("default (not explicitly set)"),
            );
            offset_x.set_text(
                config_value(&content, "offset_x").unwrap_or("default (not explicitly set)"),
            );
            offset_y.set_text(
                config_value(&content, "offset_y").unwrap_or("default (not explicitly set)"),
            );
            alpha.set_text(
                config_value(&content, "background_alpha")
                    .unwrap_or("default (not explicitly set)"),
            );
            for (key, label) in keys.iter().zip(labels.iter()) {
                label.set_text(if metric_enabled(&content, key) {
                    "Enabled"
                } else {
                    "Not enabled"
                });
            }
        } else {
            source.set_text("No readable global MangoHud configuration found. The game may use defaults, a per-game file, or Flatpak settings.");
            for label in [&position, &offset_x, &offset_y, &alpha] {
                label.set_text("Not found");
            }
            for label in &labels {
                label.set_text("Unknown");
            }
        }
        glib::ControlFlow::Continue
    };
    let refresh = Rc::new(refresh);
    {
        let refresh = refresh.clone();
        root.connect_map(move |_| {
            refresh();
        });
    }
    glib::timeout_add_seconds_local(10, move || refresh());
    root
}
