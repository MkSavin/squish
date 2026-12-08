use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn project_file(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

#[test]
fn installer_scripts_have_valid_syntax() {
    let unix = "packaging/context-menu/install.sh";
    let status = Command::new("bash")
        .args(["-n", unix])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("bash parses the Unix installer");
    assert!(status.success());

    #[cfg(target_os = "windows")]
    {
        let script = project_file("packaging/context-menu/install.ps1");
        let expression = format!(
            "$errors = $null; [void][System.Management.Automation.Language.Parser]::ParseFile('{}', [ref]$null, [ref]$errors); if ($errors.Count) {{ $errors; exit 1 }}",
            script.to_string_lossy().replace('\'', "''")
        );
        let output = Command::new("powershell.exe")
            .args(["-NoProfile", "-Command"])
            .arg(expression)
            .output()
            .expect("PowerShell parses the Windows installer");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn linux_installer_creates_and_removes_file_manager_entries() {
    let fixture = tempfile::tempdir().unwrap();
    let data = fixture.path().join("data");
    let installer = project_file("packaging/context-menu/install.sh");
    let binary = std::env::current_exe().unwrap();

    let install = Command::new("bash")
        .arg(&installer)
        .arg(&binary)
        .env("HOME", fixture.path())
        .env("XDG_DATA_HOME", &data)
        .status()
        .unwrap();
    assert!(install.success());

    let nautilus = data.join("nautilus/scripts/Squish");
    let nemo = data.join("nemo/scripts/Squish");
    let dolphin = data.join("kio/servicemenus/squish.desktop");
    let legacy_dolphin = data.join("kservices5/ServiceMenus/squish.desktop");
    for path in [&nautilus, &nemo, &dolphin, &legacy_dolphin] {
        assert!(path.is_file(), "{} was not installed", path.display());
    }
    assert!(
        fs::read_to_string(&nautilus)
            .unwrap()
            .contains(" -- \"$@\"")
    );
    let desktop = fs::read_to_string(&dolphin).unwrap();
    assert!(desktop.contains("MimeType=video/*;"));
    assert!(desktop.contains(" %F"));

    let uninstall = Command::new("bash")
        .arg(&installer)
        .arg("--uninstall")
        .env("HOME", fixture.path())
        .env("XDG_DATA_HOME", &data)
        .status()
        .unwrap();
    assert!(uninstall.success());
    for path in [&nautilus, &nemo, &dolphin, &legacy_dolphin] {
        assert!(!path.exists(), "{} was not removed", path.display());
    }
}

#[test]
fn macos_quick_action_accepts_movies_and_preserves_arguments() {
    let workflow = project_file("packaging/context-menu/macos/Squish.workflow/Contents");
    let info = fs::read_to_string(workflow.join("Info.plist")).unwrap();
    let document = fs::read_to_string(workflow.join("document.wflow")).unwrap();
    assert!(info.contains("public.movie"));
    assert!(document.contains("squish --"));
    assert!(document.contains("\"$@\""));
}

#[cfg(target_os = "macos")]
#[test]
fn macos_installer_copies_a_valid_quick_action_and_removes_it() {
    let fixture = tempfile::tempdir().unwrap();
    let installer = project_file("packaging/context-menu/install.sh");
    let binary = std::env::current_exe().unwrap();

    let install = Command::new("bash")
        .arg(&installer)
        .arg(&binary)
        .env("HOME", fixture.path())
        .status()
        .unwrap();
    assert!(install.success());

    let workflow = fixture
        .path()
        .join("Library/Services/Squish.workflow/Contents");
    for plist in [workflow.join("Info.plist"), workflow.join("document.wflow")] {
        let valid = Command::new("plutil")
            .arg("-lint")
            .arg(&plist)
            .status()
            .unwrap();
        assert!(valid.success(), "{} is not a valid plist", plist.display());
    }

    let uninstall = Command::new("bash")
        .arg(&installer)
        .arg("--uninstall")
        .env("HOME", fixture.path())
        .status()
        .unwrap();
    assert!(uninstall.success());
    assert!(!workflow.exists());
}
