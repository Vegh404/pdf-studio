//! Dokumen Office ke PDF lewat LibreOffice tanpa tampilan.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

use pdf_studio_core::errors::AppError;

use super::Run;

/// Makro, konten aktif, dan tautan ke luar dokumen tidak pernah dijalankan.
const LOCKED_SETTINGS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<oor:items xmlns:oor="http://openoffice.org/2001/registry" xmlns:xs="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
<item oor:path="/org.openoffice.Office.Common/Security/Scripting"><prop oor:name="DisableMacrosExecution" oor:op="fuse"><value>true</value></prop><prop oor:name="DisableActiveContent" oor:op="fuse"><value>true</value></prop><prop oor:name="BlockUntrustedRefererLinks" oor:op="fuse"><value>true</value></prop></item>
</oor:items>
"#;
/// LibreOffice meminta dijalankan ulang setelah menyiapkan profil baru.
const RESTART: [i32; 2] = [79, 81];
/// Dibedakan dari kegagalan menulis hasil, yang bukan salah dokumennya.
const UNREADABLE: &str = "source file could not be loaded";
const ATTEMPTS: usize = 3;

impl Run<'_> {
    /// `extension` menentukan pembaca yang dipakai LibreOffice.
    pub async fn office_to_pdf(&self, input: &Path, extension: &str) -> Result<PathBuf, AppError> {
        let failed = |error: std::io::Error| {
            AppError::Internal(format!("office workspace: {:?}", error.kind()))
        };
        // Profil dan folder sementara hanya hidup selama satu dokumen, jadi tidak ada jejak yang
        // terbawa ke dokumen berikutnya. Namanya pendek karena profil LibreOffice berlapis dalam,
        // sementara path di Windows dibatasi 260 karakter.
        let folder = self.scratch.path("o");
        let profile = folder.join("p");
        let temp = folder.join("t");
        let source = folder.join(format!("i.{extension}"));
        let result = folder.join("i.pdf");
        for path in [&profile.join("user"), &temp] {
            tokio::fs::create_dir_all(path).await.map_err(failed)?;
        }
        tokio::fs::write(
            profile.join("user/registrymodifications.xcu"),
            LOCKED_SETTINGS,
        )
        .await
        .map_err(failed)?;
        tokio::fs::copy(input, &source).await.map_err(failed)?;

        let mut home = OsString::from("-env:UserInstallation=");
        home.push(file_url(&profile)?);
        let args: Vec<OsString> = vec![
            "--headless".into(),
            "--norestore".into(),
            "--nolockcheck".into(),
            "--nologo".into(),
            home,
            "--convert-to".into(),
            "pdf".into(),
            "--outdir".into(),
            folder.clone().into(),
            source.into(),
        ];
        let (mut code, mut unreadable) = (None, false);
        for _ in 0..ATTEMPTS {
            let finished = self.exec_in(&temp, &self.engine.soffice, &args).await?;
            code = finished.status.code();
            unreadable = finished.stderr.contains(UNREADABLE);
            if !code.is_some_and(|code| RESTART.contains(&code)) {
                break;
            }
        }
        if tokio::fs::try_exists(&result).await.map_err(failed)? {
            return Ok(result);
        }
        if unreadable {
            return Err(AppError::CorruptFile);
        }
        Err(AppError::ProcessingFailed(format!("office: {code:?}")))
    }
}

/// URL `file:` dengan karakter khusus ter-escape, karena path bisa memuat spasi.
fn file_url(path: &Path) -> Result<String, AppError> {
    let text = path
        .to_str()
        .ok_or_else(|| AppError::Internal("office profile path is not UTF-8".into()))?;
    let mut url = String::from("file://");
    // Path Windows diawali huruf drive, bukan garis miring.
    if !text.starts_with('/') {
        url.push('/');
    }
    for byte in text.bytes() {
        match byte {
            b'\\' => url.push('/'),
            b'/' | b':' | b'-' | b'_' | b'.' | b'~' => url.push(char::from(byte)),
            byte if byte.is_ascii_alphanumeric() => url.push(char::from(byte)),
            byte => url.push_str(&format!("%{byte:02X}")),
        }
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_url_is_escaped() {
        assert_eq!(
            file_url(Path::new("D:\\DATA IT\\a")).unwrap(),
            "file:///D:/DATA%20IT/a"
        );
        assert_eq!(
            file_url(Path::new("/data/é")).unwrap(),
            "file:///data/%C3%A9"
        );
    }
}
