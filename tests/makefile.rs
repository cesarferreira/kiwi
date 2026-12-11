use std::process::Command;

#[test]
fn make_install_restores_signature_and_launch_agent_after_cargo_install() {
    let output = Command::new("make")
        .args(["--dry-run", "install"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let commands = String::from_utf8(output.stdout).unwrap();
    let cargo_install = commands
        .find("cargo install --path . --locked --bins --force")
        .expect("`make install` must install the release binary");
    let kiwi_install = commands
        .find("kiwi install")
        .expect("`make install` must restore the stable signature after Cargo replaces it");
    assert!(kiwi_install > cargo_install);
}
