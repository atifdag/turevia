use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::line::day;
use crate::{Format, Line, Place};

/// Dönen dosya: her gün ve dosya dolunca yenisi açılır, eskiler silinir. Dosyalar
/// `shop.2027-01-02.0.log` diye adlanır.\
/// Rolling files: a new one is opened every day and when the file is full, and the old ones are
/// deleted. The files are named like `shop.2027-01-02.0.log`.
#[derive(Debug)]
pub struct RollingFile {
    folder: PathBuf,
    name: String,
    format: Format,
    size: u64,
    keep: usize,
    open: Option<Open>,
}

#[derive(Debug)]
struct Open {
    file: BufWriter<File>,
    day: String,
    written: u64,
}

impl RollingFile {
    /// `folder` klasöründe, adı `name` ile başlayan dosyalar. Bir dosya en çok 10 MB olur ve son 14
    /// dosya kalır.\
    /// Files in `folder` whose names start with `name`. A file is at most 10 MB and the last 14 files
    /// stay.
    #[must_use]
    pub fn new(folder: impl Into<PathBuf>, name: impl Into<String>) -> Self {
        Self {
            folder: folder.into(),
            name: name.into(),
            format: Format::Plain,
            size: 10 * 1024 * 1024,
            keep: 14,
            open: None,
        }
    }

    /// Satırların biçimi.\
    /// The format of the lines.
    #[must_use]
    pub const fn format(mut self, format: Format) -> Self {
        self.format = format;
        self
    }

    /// Bir dosyanın en büyük boyu, bayt olarak.\
    /// The largest size of a file, in bytes.
    #[must_use]
    pub const fn size(mut self, bytes: u64) -> Self {
        self.size = bytes;
        self
    }

    /// Yazılanla birlikte kalan dosya sayısı; en az 1.\
    /// The number of files that stay, including the one being written; at least 1.
    #[must_use]
    pub const fn keep(mut self, files: usize) -> Self {
        self.keep = if files == 0 { 1 } else { files };
        self
    }

    /// Bu yerin yazdığı dosyalar, eskiden yeniye: gün ve günün kaçıncı dosyası olduğu. Klasördeki
    /// başka dosyalara dokunulmaz.\
    /// The files written by this place from old to new: the day and the number of the file in that
    /// day. Other files in the folder are not touched.
    fn own(&self) -> io::Result<Vec<(String, u32)>> {
        let start = format!("{}.", self.name);
        let mut all = Vec::new();
        for entry in fs::read_dir(&self.folder)? {
            let name = entry?.file_name();
            let parts = name.to_str().and_then(|name| {
                let (day, number) = name
                    .strip_prefix(&start)?
                    .strip_suffix(".log")?
                    .split_once('.')?;
                let digits = |sign: u8| sign.is_ascii_digit() || sign == b'-';
                (day.len() == 10 && day.bytes().all(digits))
                    .then(|| Some((day.to_owned(), number.parse().ok()?)))?
            });
            all.extend(parts);
        }
        all.sort();
        Ok(all)
    }

    fn place(&self, day: &str, number: u32) -> PathBuf {
        self.folder
            .join(format!("{}.{day}.{number}.log", self.name))
    }

    /// Yazılacak dosyayı açar; program yeniden başladıysa günün son dosyası sürer.\
    /// Opens the file to write; if the program was restarted, the last file of the day goes on.
    fn ready(&mut self, today: &str) -> io::Result<&mut Open> {
        let size = self.size;
        let goes_on = |open: &Open| open.day == today && open.written < size;
        if !self.open.as_ref().is_some_and(goes_on) {
            if let Some(mut old) = self.open.take() {
                old.file.flush()?;
            }
            make_folder(&self.folder)?;
            let own = self.own()?;
            let last = own.iter().rev().find(|(day, _)| day == today);
            let mut number = last.map_or(0, |(_, number)| *number);
            let mut file = open(&self.place(today, number))?;
            let mut written = file.metadata()?.len();
            if written >= size {
                number += 1;
                file = open(&self.place(today, number))?;
                written = file.metadata()?.len();
            }
            self.open = Some(Open {
                file: BufWriter::new(file),
                day: today.to_owned(),
                written,
            });
            let own = self.own()?;
            let extra = own.len().saturating_sub(self.keep);
            for (day, number) in &own[..extra] {
                fs::remove_file(self.place(day, *number))?;
            }
        }
        self.open.as_mut().ok_or(io::ErrorKind::NotFound.into())
    }
}

impl Place for RollingFile {
    fn write(&mut self, lines: &[Line]) -> io::Result<()> {
        let today = day(SystemTime::now());
        for line in lines {
            let text = line.text(self.format);
            let open = self.ready(&today)?;
            writeln!(open.file, "{text}")?;
            open.written += text.len() as u64 + 1;
        }
        match &mut self.open {
            Some(open) => open.file.flush(),
            None => Ok(()),
        }
    }
}

/// Dosyayı yalnız uygulamanın kullanıcısı okur; günlükte kişilerin numaraları bulunur.\
/// Only the user of the app reads the file; there are numbers of people in the log.
fn open(place: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.append(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(place)
}

fn make_folder(place: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(place)
}
