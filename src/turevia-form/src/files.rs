//! Seçilen dosyalar ve gönderilme durumları.\
//! The chosen files and how far they have been sent.

use std::fmt;

/// Seçilen bir dosya. İçeriğini uygulama tutar ve gönderir. Adı hata ayıklama çıktısında görünmez.\
/// A chosen file. The app holds and sends its content. Its name does not appear in debug output.
#[derive(Clone, PartialEq, Eq)]
pub struct File {
    /// Formdaki sırası; aynı adlı iki dosyayı ayırır.\
    /// Its number in the form; it tells apart two files with the same name.
    pub id: u64,
    /// Adı.\
    /// Its name.
    pub name: String,
    /// Boyutu, bayt olarak.\
    /// Its size, in bytes.
    pub size: u64,
    /// Gönderilme durumu.\
    /// How far it has been sent.
    pub state: FileState,
}

impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("File")
            .field("id", &self.id)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

/// Dosyanın gönderilme durumu.\
/// How far a file has been sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FileState {
    /// Sırasını bekliyor.\
    /// It is waiting for its turn.
    #[default]
    Waiting,
    /// Gönderiliyor; değer yüzdedir.\
    /// It is being sent; the value is a percentage.
    Sending(u8),
    /// Gönderildi.\
    /// It was sent.
    Done,
    /// Gönderilemedi; yeniden denenebilir.\
    /// It could not be sent; it can be tried again.
    Failed,
}
