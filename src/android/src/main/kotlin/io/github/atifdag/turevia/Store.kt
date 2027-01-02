package io.github.atifdag.turevia

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.platform.LocalContext

private const val LANGUAGE = "turevia-language"
private const val THEME = "turevia-theme"
private const val LOOK = "turevia-look"
private const val DRAFT = "turevia-draft-"
private val URGENT = setOf(CRASHES, LAST_CRASH)

internal val LocalStore = staticCompositionLocalOf<TureviaStore> { error("Saklama yeri Turevia { } içinde kullanılır.") }

/**
 * Kısa adla yazı saklayan yer; tercihler, düzenler ve yarım kalan formlar burada durur. Hazırı
 * [TureviaPhoneStore]; uygulama kendininkini de verebilir. Çağrılar hemen döner; sunucuya yazan bir
 * yer, kayıtları önceden elinde tutar ve değişikliği arkada gönderir.
 * A place that keeps text under a short name; preferences, layouts and unfinished forms are here.
 * The ready one is [TureviaPhoneStore]; the app can also give its own. The calls return at once; a
 * place that writes to a server holds the records beforehand and sends a change in the background.
 */
interface TureviaStore {
    /**
     * Bu adla saklanan yazı; yoksa `null`.
     * The text kept under this name; `null` if there is none.
     */
    fun read(name: String): String?

    /**
     * Yazıyı bu adla saklar; `null` kaydı siler.
     * Keeps the text under this name; `null` deletes the record.
     */
    fun write(name: String, text: String?)

    /**
     * Saklanan bütün kayıtların adları.
     * The names of all the records kept.
     */
    fun names(): List<String>

    /**
     * Yarım kalan bütün formları siler. Uygulama, kullanıcı oturumu kapatınca çağırır.
     * Deletes all the unfinished forms. The app calls it when the user signs out.
     */
    fun removeDrafts() = names().filter { it.startsWith(DRAFT) }.forEach { write(it, null) }
}

internal fun TureviaStore.readDraft(form: String) = read(DRAFT + form)

internal fun TureviaStore.writeDraft(form: String, text: String?) = write(DRAFT + form, text)

/**
 * Uygulamanın telefondaki ayar deposu. Kayıtlar uygulama silinene kadar kalır.
 * The settings store of the app on the phone. The records stay until the app is removed.
 *
 * @param file deponun adı.
 * The name of the store.
 */
class TureviaPhoneStore(context: Context, file: String = "turevia") : TureviaStore {
    private val settings = context.applicationContext.getSharedPreferences(file, Context.MODE_PRIVATE)

    // Aynı adla başka türde bir kayıt durabilir; yazı olmayan kayıt yok sayılır.
    // A record of another type may stand under the same name; a record that is not text is ignored.
    override fun read(name: String) = settings.all[name] as? String

    // Uygulama kapanırken yazılan hata, arkada yazmaya kalırsa kaybolur; hemen yazılır.
    // An error written while the app closes would be lost if it were left to the background; it is
    // written at once.
    override fun write(name: String, text: String?) {
        val edit = settings.edit().putString(name, text)
        if (name in URGENT) edit.commit() else edit.apply()
    }

    override fun names() = settings.all.keys.toList()
}

/**
 * Kullanıcının dili, teması ve görünümü. Saklananla başlar, değişince kendiliğinden saklanır;
 * `Turevia(preferences) { }` ile ekrana verilir.
 * The user's language, theme and look. It starts with what was kept and is kept by itself when it
 * changes; it is given to the screen with `Turevia(preferences) { }`.
 *
 * @param first seçim yapılmamışsa kullanılan tema.
 * The theme used when no choice was made.
 */
@Stable
class TureviaPreferences(val store: TureviaStore, first: TureviaTheme = TureviaTheme.entries.first()) {
    private var ownTheme by mutableStateOf(store.read(THEME).let { id -> TureviaTheme.entries.find { it.id == id } } ?: first)
    private var ownLook by mutableStateOf(store.read(LOOK).let { id -> TureviaLook.entries.find { it.id == id } } ?: TureviaLook.System)
    private var ownLanguage by mutableStateOf(store.read(LANGUAGE).let { id -> languages().find { it.id == id } })

    /**
     * Seçilen tema.
     * The chosen theme.
     */
    var theme: TureviaTheme
        get() = ownTheme
        set(value) {
            ownTheme = value
            store.write(THEME, value.id)
        }

    /**
     * Açık, koyu veya telefonun seçimi.
     * Light, dark or the phone's choice.
     */
    var look: TureviaLook
        get() = ownLook
        set(value) {
            ownLook = value
            store.write(LOOK, value.id)
        }

    /**
     * Seçilen dil; `null` ise telefonun dili kullanılır.
     * The chosen language; if it is `null` the phone's language is used.
     */
    var language: Language?
        get() = ownLanguage
        set(value) {
            ownLanguage = value
            store.write(LANGUAGE, value?.id)
        }
}

/**
 * Tercihleri bir kez okur ve ekran döndürülünce de korur.
 * Reads the preferences once and keeps them when the screen is rotated too.
 *
 * @param store saklama yeri; verilmezse uygulamanın telefondaki ayar deposu.
 * The store; the settings store of the app on the phone if it is not given.
 */
@Composable
fun rememberTureviaPreferences(
    first: TureviaTheme = TureviaTheme.entries.first(),
    store: TureviaStore? = null,
): TureviaPreferences {
    val context = LocalContext.current
    return retain { TureviaPreferences(store ?: TureviaPhoneStore(context), first) }
}

@Composable
internal fun storeOr(store: TureviaStore?): TureviaStore {
    val context = LocalContext.current
    return store ?: remember(context) { TureviaPhoneStore(context) }
}
