//! Raporu kullanıcının bilgisayarına verme: İndirilenler klasörü ve yazdırma sayfası.\
//! Giving the report to the user's computer: the Downloads folder and the page to print.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
#[cfg(not(target_os = "windows"))]
use std::process::Command;
use std::time::{Duration, SystemTime};
use std::{env, fs, process, thread};

use turevia_export::Report;
use turevia_locale::Locale;

/// Yazdırma sayfasının diskte kaldığı süre; tarayıcı onu bu sürede açar.\
/// How long the page to print stays on the disk; the browser opens it in this time.
const KEPT: Duration = Duration::from_mins(1);

/// Raporun verileceği biçim.\
/// The form the report is given in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Export {
    /// Excel dosyası.\
    /// An Excel file.
    Excel,
    /// Tarayıcının yazdırma penceresinden saklanan PDF.\
    /// A PDF kept from the print window of the browser.
    Pdf,
}

impl Export {
    /// Excel dosyasını kullanıcının İndirilenler klasörüne yazar ve yerini verir; aynı adda dosya
    /// varsa ada sayı ekler. PDF için yazdırma sayfasını tarayıcıda açar ve `None` verir; sayfa
    /// diskten bir dakika sonra silinir.\
    /// Writes the Excel file into the user's Downloads folder and gives its place; if there is a
    /// file with the same name, a number is added to the name. For a PDF it opens the page to print
    /// in the browser and gives `None`; the page is deleted from the disk after a minute.
    ///
    /// # Errors
    ///
    /// Dosya yazılamazsa veya tarayıcı açılamazsa.\
    /// If the file cannot be written or the browser cannot be opened.
    pub fn give(self, report: &Report, locale: &Locale) -> io::Result<Option<PathBuf>> {
        match self {
            Self::Excel => {
                let folder = downloads()?;
                let bytes = report.xlsx(locale);
                save(&folder, &report.file_name("xlsx"), &bytes).map(Some)
            }
            Self::Pdf => {
                let path = page(report.page(locale).as_bytes())?;
                open(&path)?;
                thread::spawn(move || {
                    thread::sleep(KEPT);
                    // Silinemeyen sayfayı sistem geçici klasörle birlikte temizler.
                    // A page that cannot be deleted is cleaned by the system with the temporary
                    // folder.
                    let _ = fs::remove_file(path);
                });
                Ok(None)
            }
        }
    }
}

/// Var olan dosyanın üstüne yazmaz; `Stok (1).xlsx` gibi boş bir ad bulur.\
/// Does not write over an existing file; it finds a free name such as `Stok (1).xlsx`.
fn save(folder: &Path, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    let (stem, extension) = name.rsplit_once('.').unwrap_or((name, ""));
    let mut count = 0_u32;
    loop {
        let path = folder.join(if count == 0 {
            name.to_owned()
        } else {
            format!("{stem} ({count}).{extension}")
        });
        match File::create_new(&path) {
            Ok(mut file) => return file.write_all(bytes).map(|()| path),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => count += 1,
            Err(error) => return Err(error),
        }
    }
}

/// Yazdırma sayfasını, yalnız kullanıcının okuyabildiği geçici bir dosyaya yazar.\
/// Writes the page to print into a temporary file only the user can read.
fn page(bytes: &[u8]) -> io::Result<PathBuf> {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let now = now.map_or(0, |now| now.as_nanos());
    let path = env::temp_dir().join(format!("turevia-{}-{now}.html", process::id()));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(&path)?.write_all(bytes)?;
    Ok(path)
}

/// Kullanıcının İndirilenler klasörü; bulunamazsa ev klasörü.\
/// The user's Downloads folder; if it is not found, the home folder.
fn downloads() -> io::Result<PathBuf> {
    let home = env::home_dir();
    let own = known().or_else(|| home.as_ref().map(|home| home.join("Downloads")));
    let own = own.filter(|folder| folder.is_dir()).or(home);
    own.ok_or_else(|| io::ErrorKind::NotFound.into())
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn known() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;

    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::{FOLDERID_Downloads, SHGetKnownFolderPath};

    let mut text = std::ptr::null_mut();
    // SAFETY: Klasörün kimliği sabittir; Windows yazdığı yazının adresini, çağrı boyunca duran
    // `text` değişkenine koyar.
    // SAFETY: The identity of the folder is constant; Windows puts the address of the text it wrote
    // into the variable `text`, which lives through the call.
    let result = unsafe {
        SHGetKnownFolderPath(&FOLDERID_Downloads, 0, std::ptr::null_mut(), &raw mut text)
    };
    let own = (result == 0 && !text.is_null()).then(|| {
        // SAFETY: Başarılı çağrının verdiği yazı sıfırla biter; uzunluğu o sıfıra kadar sayılır.
        // SAFETY: The text given by a successful call ends in zero; its length is counted up to
        // that zero.
        let own = unsafe {
            let length = (0..).take_while(|&at| *text.add(at) != 0).count();
            std::slice::from_raw_parts(text, length)
        };
        PathBuf::from(std::ffi::OsString::from_wide(own))
    });
    // SAFETY: Yazıyı Windows ayırdı ve bir daha kullanılmıyor; boş adres de verilebilir.
    // SAFETY: Windows set the text aside and it is not used again; an empty address may be given
    // too.
    unsafe { CoTaskMemFree(text.cast()) };
    own
}

#[cfg(target_os = "macos")]
fn known() -> Option<PathBuf> {
    None
}

/// Klasörün adı dile göre değişir; yerini masaüstü bilir.\
/// The name of the folder changes with the language; the desktop knows where it is.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn known() -> Option<PathBuf> {
    let output = Command::new("xdg-user-dir").arg("DOWNLOAD").output().ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    Some(text.trim_end())
        .filter(|text| !text.is_empty())
        .map(PathBuf::from)
}

/// Dosyayı, onu açan programa verir.\
/// Gives the file to the program that opens it.
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn open(path: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows_sys::core::w;

    let place: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: İki yazı da sıfırla biter ve çağrı boyunca durur; öteki adresler boş verilebilir.
    // SAFETY: Both texts end in zero and live through the call; the other addresses may be empty.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            w!("open"),
            place.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // Windows başarıyı 32'den büyük bir sayıyla bildirir.
    // Windows reports success with a number greater than 32.
    if result as usize > 32 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(not(target_os = "windows"))]
fn open(path: &Path) -> io::Result<()> {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let status = Command::new(program).arg(path).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(program))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Aynı adla iki kez verilen dosyanın öncekini ezmediğini sınar: geçici klasöre iki kez
    /// yazılır, ikisinin de yerinde durduğuna bakılır.
    /// Tests that a file given twice under the same name does not overwrite the first: it is
    /// written twice into the temporary folder and both are looked for.
    #[test]
    fn a_file_is_not_written_over() {
        let folder = env::temp_dir().join(format!("turevia-export-{}", process::id()));
        fs::create_dir_all(&folder).unwrap();
        let first = save(&folder, "Stok.xlsx", b"1").unwrap();
        let second = save(&folder, "Stok.xlsx", b"2").unwrap();
        assert_eq!(second.file_name().unwrap(), "Stok (1).xlsx");
        assert_eq!(fs::read(&first).unwrap(), b"1");
        for path in [first, second] {
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(folder).unwrap();
    }

    /// Klasör kullanıcının ayarına bağlıdır; çağrının bu sistemde çalıştığı denenir.
    /// The folder depends on the user's setting; this checks that the call works on this system.
    #[test]
    fn the_downloads_folder_is_found() {
        assert!(downloads().unwrap().is_dir());
    }
}
