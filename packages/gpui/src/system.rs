use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::PathBuf, time::Duration};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: usize,
    pub actual: bool,
    pub grid: bool,
    pub outline: bool,
    pub info: bool,
    pub close: bool,
    pub confirm: bool,
    pub multi: bool,
    pub provider: usize,
    pub amap: String,
    pub baidu: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: 0,
            actual: false,
            grid: true,
            outline: false,
            info: false,
            close: false,
            confirm: true,
            multi: false,
            provider: 0,
            amap: String::new(),
            baidu: String::new(),
        }
    }
}
pub fn dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("SViewer")
}
impl Settings {
    pub fn load() -> Self {
        fs::read(dir().join("settings.json"))
            .ok()
            .and_then(|v| serde_json::from_slice(&v).ok())
            .unwrap_or_default()
    }
    pub fn save(&self) -> std::io::Result<()> {
        fs::create_dir_all(dir())?;
        fs::write(
            dir().join("settings.json"),
            serde_json::to_vec_pretty(self)?,
        )
    }
}

// 本地配置目录内用文件锁选出主进程，按请求独立落盘，避免并发打开时覆盖。
pub fn instance(path: Option<&PathBuf>) -> std::io::Result<fs::File> {
    fs::create_dir_all(dir())?;
    let lock = fs::File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir().join("viewer.lock"))?;
    match lock.try_lock() {
        Ok(()) => Ok(lock),
        Err(fs::TryLockError::WouldBlock) => {
            let mut request = tempfile::NamedTempFile::new_in(dir())?;
            request.write_all(&serde_json::to_vec(&path)?)?;
            request.persist(dir().join(format!("{}.open", std::process::id())))?;
            std::process::exit(0);
        }
        Err(fs::TryLockError::Error(e)) => Err(e),
    }
}
pub fn incoming() -> Option<Option<PathBuf>> {
    for file in fs::read_dir(dir()).ok()?.flatten() {
        let p = file.path();
        if p.extension().is_some_and(|v| v == "open") {
            let request = serde_json::from_slice(&fs::read(&p).ok()?).ok();
            fs::remove_file(p).ok()?;
            return request;
        }
    }
    None
}

pub const RELEASES: &str = "https://github.com/while-coder/sviewer/releases";

fn release_version(location: &str) -> Result<semver::Version, &'static str> {
    let tag = location
        .rsplit_once("/releases/tag/")
        .map(|(_, tag)| tag)
        .ok_or("未找到最新发布版本。")?;
    semver::Version::parse(tag.strip_prefix('v').unwrap_or(tag)).map_err(|_| "无法识别发布版本号。")
}

fn network_message(error: &reqwest::Error) -> &'static str {
    match error.status() {
        Some(reqwest::StatusCode::FORBIDDEN | reqwest::StatusCode::TOO_MANY_REQUESTS) => {
            "GitHub 暂时限制了访问，请稍后再试。"
        }
        Some(reqwest::StatusCode::NOT_FOUND) => "未找到对应的发布版本或更新文件。",
        _ if error.is_timeout() => "连接 GitHub 超时，请稍后重试。",
        _ => "无法访问 GitHub，请检查网络连接。",
    }
}

// 只读发布页的重定向头，无需 GitHub REST API 配额或下载页面正文。
pub fn check_update() -> Result<Option<String>, &'static str> {
    let response = reqwest::blocking::Client::builder()
        .user_agent("sviewer")
        .timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .and_then(|client| client.head(format!("{RELEASES}/latest")).send())
        .and_then(reqwest::blocking::Response::error_for_status)
        .map_err(|e| network_message(&e))?;
    let location = response
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .ok_or("未找到最新发布版本。")?;
    let latest = release_version(location)?;
    let current = semver::Version::parse(env!("CARGO_PKG_VERSION")).expect("Cargo 版本号");
    Ok((latest > current).then(|| latest.to_string()))
}

pub fn install_update(version: &str) -> Result<(), &'static str> {
    install_signed_release(version).map_err(|error| {
        if let Some(e) = error.downcast_ref::<reqwest::Error>() {
            network_message(e)
        } else if error.is::<std::io::Error>() {
            "无法写入更新，请检查安装目录权限。"
        } else {
            "更新签名验证失败，已停止安装。"
        }
    })
}

fn install_signed_release(version: &str) -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("sviewer")
        .timeout(Duration::from_secs(120))
        .build()?;
    let name = format!(
        "SViewer-{}-{}{}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::env::consts::EXE_SUFFIX
    );
    let url = format!("{RELEASES}/download/v{version}/{name}");
    let signature = client
        .get(format!("{url}.minisig"))
        .send()?
        .error_for_status()?
        .text()?;
    let bytes = client.get(url).send()?.error_for_status()?.bytes()?;
    let key = minisign_verify::PublicKey::from_base64(
        "RWTGrQ48snZ8jVxuTBPrszBOQH0PoRiWIOhCs+gA+AvF6RLa7Qa1Lo7P",
    )?;
    let sig = minisign_verify::Signature::decode(&signature)?;
    key.verify(&bytes, &sig, false)?;
    if sig.trusted_comment() != format!("SViewer {version} {name}") {
        return Err("签名版本或平台不一致".into());
    }
    let tmp = tempfile::tempdir()?;
    let file = tmp.path().join(name);
    fs::write(&file, bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755))?;
    }
    self_replace::self_replace(&file)?;
    Ok(())
}

#[cfg(test)]
mod update_tests {
    use super::*;
    #[test]
    fn release_redirects() {
        assert_eq!(
            release_version("https://github.com/while-coder/sviewer/releases/tag/v0.0.6")
                .unwrap()
                .to_string(),
            "0.0.6"
        );
        assert_eq!(
            release_version("/while-coder/sviewer/releases/tag/v0.10.0")
                .unwrap()
                .minor,
            10
        );
        assert!(release_version("/while-coder/sviewer/releases").is_err());
        assert!(release_version("/login").is_err());
        assert!(release_version("/while-coder/sviewer/releases/tag/updater").is_err());
    }
    #[test]
    #[ignore = "需要访问 GitHub Releases"]
    fn live_release_check() {
        println!("可更新版本: {:?}", check_update().unwrap());
    }
}
