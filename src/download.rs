use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;
use zed_extension_api::{
    self as zed, Architecture, DownloadedFileType, GithubRelease, GithubReleaseOptions, LanguageServerId,
    LanguageServerInstallationStatus as Status, Os, Result,
};

const REPOSITORY: &str = "java-package-manager/jpm";
const CHECKSUMS: &str = "SHA256SUMS";
const PREFIX: &str = "jpm-";
const INSTALL: &str = "Install jpm from https://github.com/java-package-manager/jpm and start Zed \
    again, or set `lsp.jpm.binary.path`";

/// The newest released jpm, or, without a connection, the one downloaded before.
pub fn jpm(id: &LanguageServerId) -> Result<String> {
    zed::set_language_server_installation_status(id, &Status::CheckingForUpdate);
    let (os, architecture) = zed::current_platform();
    let found = newest(id, os, architecture).or_else(|e| earlier(os).ok_or(e));
    let status = match &found {
        Ok(_) => Status::None,
        Err(e) => Status::Failed(e.clone()),
    };
    zed::set_language_server_installation_status(id, &status);
    found.map_err(|e| format!("jpm is not on PATH and could not be downloaded: {e}. {INSTALL}"))
}

fn newest(id: &LanguageServerId, os: Os, architecture: Architecture) -> Result<String> {
    let asset = asset(os, architecture).ok_or("there is none for this platform")?;
    let release = zed::latest_github_release(
        REPOSITORY,
        GithubReleaseOptions {
            require_assets: true,
            pre_release: false,
        },
    )?;
    let folder = format!("{PREFIX}{}", release.version);
    let program = program(&folder, os);
    if Path::new(&program).is_file() {
        return Ok(program);
    }
    zed::set_language_server_installation_status(id, &Status::Downloading);
    let partial = format!("{PREFIX}partial");
    let (file, sums) = (format!("{partial}/{asset}"), format!("{partial}/{CHECKSUMS}"));
    fs::remove_dir_all(&partial).ok();
    fs::create_dir_all(&partial).map_err(|e| e.to_string())?;
    download(&release, CHECKSUMS, &sums)?;
    download(&release, asset, &file)?;
    let sums = fs::read_to_string(&sums).map_err(|e| e.to_string())?;
    let expected = expected(&sums, asset).ok_or(format!("{CHECKSUMS} does not name {asset}"))?;
    let actual = hex(&fs::read(&file).map_err(|e| e.to_string())?);
    if !actual.eq_ignore_ascii_case(expected) {
        fs::remove_dir_all(&partial).ok();
        return Err(format!(
            "{asset} has the wrong checksum (expected {expected}, got {actual})"
        ));
    }
    zed::make_file_executable(&file)?;
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    fs::rename(&file, &program).map_err(|e| e.to_string())?;
    for old in folders().into_iter().filter(|f| *f != folder) {
        fs::remove_dir_all(old).ok();
    }
    Ok(program)
}

fn download(release: &GithubRelease, name: &str, to: &str) -> Result<()> {
    let asset = release
        .assets
        .iter()
        .find(|a| a.name == name)
        .ok_or(format!("jpm {} has no {name}", release.version))?;
    zed::download_file(&asset.download_url, to, DownloadedFileType::Uncompressed)
}

fn earlier(os: Os) -> Option<String> {
    folders()
        .iter()
        .map(|folder| program(folder, os))
        .find(|program| Path::new(program).is_file())
}

fn folders() -> Vec<String> {
    fs::read_dir(".")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.starts_with(PREFIX))
        .collect()
}

fn program(folder: &str, os: Os) -> String {
    let extension = if os == Os::Windows { ".exe" } else { "" };
    format!("{folder}/jpm{extension}")
}

fn asset(os: Os, architecture: Architecture) -> Option<&'static str> {
    match (os, architecture) {
        (Os::Mac, Architecture::Aarch64) => Some("jpm-macos-arm64"),
        (Os::Mac, Architecture::X8664) => Some("jpm-macos-x64"),
        (Os::Linux, Architecture::Aarch64) => Some("jpm-linux-arm64"),
        (Os::Linux, Architecture::X8664) => Some("jpm-linux-x64"),
        (Os::Windows, Architecture::Aarch64 | Architecture::X8664) => Some("jpm-windows-x64.exe"),
        (_, Architecture::X86) => None,
    }
}

fn expected<'a>(sums: &'a str, asset: &str) -> Option<&'a str> {
    sums.lines().find_map(|line| {
        let (sum, name) = line.split_once(char::is_whitespace)?;
        (name.trim_start().trim_start_matches('*') == asset).then_some(sum)
    })
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksums_are_found_by_the_whole_name() {
        let sums = "aa  jpm-linux-x64\nbb *jpm-windows-x64.exe\ncc  jpm-linux-x64.old\n";
        assert_eq!(expected(sums, "jpm-linux-x64"), Some("aa"));
        assert_eq!(expected(sums, "jpm-windows-x64.exe"), Some("bb"));
        assert_eq!(expected(sums, "jpm-linux"), None);
    }

    #[test]
    fn a_checksum_is_written_as_sha256sum_does() {
        let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(hex(b""), empty);
    }

    #[test]
    fn programs_are_named_for_their_platform() {
        assert_eq!(asset(Os::Mac, Architecture::Aarch64), Some("jpm-macos-arm64"));
        assert_eq!(asset(Os::Linux, Architecture::X86), None);
        assert_eq!(program("jpm-1.0.0", Os::Windows), "jpm-1.0.0/jpm.exe");
        assert_eq!(program("jpm-1.0.0", Os::Linux), "jpm-1.0.0/jpm");
    }
}
