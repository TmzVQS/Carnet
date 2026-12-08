//! Ce qui touche au système : mises à jour depuis GitHub, ouvrir un fichier ou une adresse.

use std::path::{Path, PathBuf};

pub const REPO: &str = "TmzVQS/Carnet";

// ------------------------------------------------------------------ mises à jour

#[derive(Clone, Debug)]
pub struct Update {
    pub version: String,
    /// Page de la version (repli si l'installation automatique est impossible)
    pub url: String,
    pub notes: String,
    /// Fichier à télécharger pour ce système (zip Mac, .exe Windows, AppImage Linux)
    pub asset: Option<String>,
}

/// « 1.0.10 » > « 1.0.9 »
pub fn newer(remote: &str, local: &str) -> bool {
    let parse = |s: &str| s.trim_start_matches('v').split('.').map(|x| x.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>();
    parse(remote) > parse(local)
}

/// Fin du nom du fichier publié pour ce système.
fn asset_suffix() -> &'static str {
    if cfg!(target_os = "macos") { "-Mac.zip" } else if cfg!(target_os = "windows") { ".exe" } else { "x86_64.AppImage" }
}

const USER_AGENT: &str = concat!("Carnet/", env!("CARGO_PKG_VERSION"));

/// Dernière version publiée sur GitHub, si elle est plus récente que celle-ci.
pub fn check_update() -> Option<Update> {
    let mut res = ureq::get(format!("https://api.github.com/repos/{REPO}/releases/latest"))
        .header("User-Agent", USER_AGENT)
        .header("Accept", "application/vnd.github+json")
        .call()
        .ok()?;
    let text = res.body_mut().read_to_string().ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let tag = v["tag_name"].as_str()?.trim_start_matches('v').to_string();
    if !newer(&tag, env!("CARGO_PKG_VERSION")) {
        return None;
    }
    let asset = v["assets"].as_array().and_then(|a| {
        a.iter().filter_map(|x| x["browser_download_url"].as_str()).find(|u| u.ends_with(asset_suffix())).map(str::to_string)
    });
    // Le paquet de ce système n'est pas (encore) joint à la version : rien à installer pour l'instant
    asset.as_ref()?;
    Some(Update { version: tag, url: v["html_url"].as_str().unwrap_or("").to_string(), notes: v["body"].as_str().unwrap_or("").to_string(), asset })
}

/// Télécharge [url] dans [dest], en signalant l'avancement (octets reçus, total).
fn download(url: &str, dest: &std::path::Path, mut progress: impl FnMut(u64, u64)) -> anyhow::Result<()> {
    use std::io::{Read, Write};
    let mut res = ureq::get(url).header("User-Agent", USER_AGENT).call()?;
    let total = res.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut reader = res.body_mut().with_config().limit(2 << 30).reader();
    let mut f = std::fs::File::create(dest)?;
    let mut buf = vec![0u8; 1 << 16];
    let mut done = 0u64;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 { break; }
        f.write_all(&buf[..n])?;
        done += n as u64;
        progress(done, total);
    }
    f.sync_all()?;
    if total > 0 && done != total { anyhow::bail!("téléchargement incomplet"); }
    Ok(())
}

/// Les fichiers d'une ancienne version laissés par la mise à jour (Windows) : effacés au démarrage.
pub fn clean_after_update() {
    #[cfg(target_os = "windows")]
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(exe.with_extension("ancien.exe"));
    }
}

/// Installe la mise à jour, puis relance l'appli (cette fonction ne revient pas si tout s'est bien passé).
pub fn install_update(u: &Update, progress: impl FnMut(u64, u64)) -> anyhow::Result<()> {
    let url = u.asset.as_deref().ok_or_else(|| anyhow::anyhow!("pas de fichier pour ce système dans cette version"))?;
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::os::unix::fs::PermissionsExt;
        // Linux : on remplace l'AppImage elle-même (Linux permet de remplacer un fichier en cours d'utilisation)
        let target = PathBuf::from(std::env::var("APPIMAGE").map_err(|_| anyhow::anyhow!("pas lancée depuis une AppImage"))?);
        let tmp = target.with_extension("nouvelle");
        download(url, &tmp, progress)?;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))?;
        std::fs::rename(&tmp, &target)?;
        std::process::Command::new(&target).spawn()?;
        std::process::exit(0);
    }
    #[cfg(target_os = "windows")]
    {
        // Windows : un .exe en cours d'utilisation peut être renommé (pas effacé) ; le nouveau prend sa place
        let exe = std::env::current_exe()?;
        let tmp = exe.with_extension("nouveau.exe");
        download(url, &tmp, progress)?;
        let old = exe.with_extension("ancien.exe");
        let _ = std::fs::remove_file(&old);
        std::fs::rename(&exe, &old)?;
        std::fs::rename(&tmp, &exe)?;
        std::process::Command::new(&exe).spawn()?;
        std::process::exit(0);
    }
    #[cfg(target_os = "macos")]
    {
        // Mac : le zip contient « Carnet.app » ; il remplace l'appli actuelle dans le même dossier
        let exe = std::env::current_exe()?;
        let bundle = exe.ancestors().find(|p| p.extension().is_some_and(|e| e == "app")).ok_or_else(|| anyhow::anyhow!("pas lancée depuis une appli .app"))?.to_path_buf();
        let dir = bundle.parent().ok_or_else(|| anyhow::anyhow!("dossier de l'appli introuvable"))?.to_path_buf();
        let work = dir.join(".carnet-maj");
        let _ = std::fs::remove_dir_all(&work);
        std::fs::create_dir_all(&work)?;
        let zip_path = work.join("maj.zip");
        download(url, &zip_path, progress)?;
        let new_app = unzip_app(&zip_path, &work)?;
        let target = dir.join(new_app.file_name().unwrap());
        let parked = work.join("ancienne.app");
        std::fs::rename(&bundle, &parked)?;
        if let Err(e) = std::fs::rename(&new_app, &target) {
            let _ = std::fs::rename(&parked, &bundle);
            return Err(e.into());
        }
        // Relance une fois cette appli fermée, puis rangement
        std::process::Command::new("sh").arg("-c")
            .arg(format!("sleep 1; open -n \"{}\"; rm -rf \"{}\"", target.display(), work.display())).spawn()?;
        std::process::exit(0);
    }
    #[allow(unreachable_code)]
    Ok(())
}

/// Sort l'appli .app d'un zip (droits d'exécution compris) ; renvoie son chemin.
#[cfg(target_os = "macos")]
fn unzip_app(zip_path: &std::path::Path, into: &std::path::Path) -> anyhow::Result<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let mut z = zip::ZipArchive::new(std::fs::File::open(zip_path)?)?;
    let mut app = None;
    for i in 0..z.len() {
        let mut e = z.by_index(i)?;
        let Some(rel) = e.enclosed_name() else { continue };
        if rel.starts_with("__MACOSX") { continue; }
        let out = into.join("extrait").join(&rel);
        if e.is_dir() { std::fs::create_dir_all(&out)?; continue; }
        if let Some(p) = out.parent() { std::fs::create_dir_all(p)?; }
        let mut f = std::fs::File::create(&out)?;
        std::io::copy(&mut e, &mut f)?;
        if let Some(mode) = e.unix_mode() { std::fs::set_permissions(&out, std::fs::Permissions::from_mode(mode & 0o777))?; }
        if app.is_none() && let Some(first) = rel.components().next() {
            let first = PathBuf::from(first.as_os_str());
            if first.extension().is_some_and(|x| x == "app") { app = Some(into.join("extrait").join(first)); }
        }
    }
    app.ok_or_else(|| anyhow::anyhow!("pas d'appli dans le fichier téléchargé"))
}

pub fn open_url(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}


/// Ouvre un fichier ou un dossier avec l'appli par défaut du système.
pub fn open_path(p: &Path) {
    open_url(&p.to_string_lossy());
}

/// Montre un fichier dans le Finder / l'Explorateur.
pub fn reveal(p: &Path) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg("-R").arg(p).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(format!("/select,{}", p.display())).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(p.parent().unwrap_or(p)).spawn();
}

/// Nom de l'ordinateur, tel que l'utilisateur l'a choisi (« MacBook de Camille », « CABINET-PC »).
pub fn computer_name() -> String {
    #[cfg(target_os = "macos")]
    if let Ok(out) = std::process::Command::new("scutil").args(["--get", "ComputerName"]).output() {
        let n = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !n.is_empty() { return n; }
    }
    #[cfg(target_os = "windows")]
    if let Ok(n) = std::env::var("COMPUTERNAME") && !n.is_empty() { return n; }
    let h = gethostname::gethostname().to_string_lossy().into_owned();
    let h = h.split('.').next().unwrap_or("").replace('-', " ");
    if h.trim().is_empty() { "Ordinateur".into() } else { h }
}

pub fn local_ip() -> Option<String> {
    local_ip_address::local_ip().ok().map(|ip| ip.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn versions() {
        assert!(super::newer("1.0.10", "1.0.9"));
        assert!(super::newer("v1.1.0", "1.0.9"));
        assert!(!super::newer("1.0.0", "1.0.0"));
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests_maj {
    /// Le zip publié (fait par packaging/macos.sh) redonne une appli lançable : exécutable avec ses droits.
    #[test]
    fn unzips_the_published_app() {
        let zip = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("dist/Carnet-Mac.zip");
        if !zip.exists() { return; }
        let tmp = tempfile::tempdir().unwrap();
        let app = super::unzip_app(&zip, tmp.path()).unwrap();
        assert_eq!(app.file_name().unwrap(), "Carnet.app");
        use std::os::unix::fs::PermissionsExt;
        let exe = app.join("Contents/MacOS/carnet");
        assert!(std::fs::metadata(&exe).unwrap().permissions().mode() & 0o111 != 0, "exécutable sans droit d'exécution");
        let out = std::process::Command::new("codesign").args(["--verify", "--deep"]).arg(&app).output().unwrap();
        assert!(out.status.success(), "signature abîmée : {}", String::from_utf8_lossy(&out.stderr));
    }
}
