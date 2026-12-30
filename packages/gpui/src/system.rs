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

const PROJECT: &str = "https://github.com/while-coder/sviewer";
pub fn update(install: Option<String>) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("sviewer")
        .timeout(Duration::from_secs(120))
        .build()?;
    let Some(version) = install else {
        let data: serde_json::Value = client
            .get("https://api.github.com/repos/while-coder/sviewer/releases/latest")
            .send()?
            .error_for_status()?
            .json()?;
        let version = semver::Version::parse(
            data["tag_name"]
                .as_str()
                .ok_or("未找到版本")?
                .trim_start_matches('v'),
        )?;
        return Ok(
            (version > semver::Version::parse(env!("CARGO_PKG_VERSION"))?)
                .then(|| version.to_string()),
        );
    };
    let name = format!(
        "SViewer-{}-{}{}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::env::consts::EXE_SUFFIX
    );
    let url = format!("{PROJECT}/releases/download/v{version}/{name}");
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
    Ok(None)
}
