package io.github.atifdag.turevia

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

/**
 * Hazır bir ekranın verisi. Kurallarını Rust'taki [core] taşır; [change] ile yapılan değişikliği ekran
 * görür.
 * The data of a ready screen. Its rules are in [core], in Rust; the screen sees a change made with
 * [change].
 */
@Stable
class TureviaScreen<T>(val core: T, private var written: Language) {
    private var version by mutableIntStateOf(0)

    /**
     * Veriyi okur; veri değişince okuyan yer yenilenir.
     * Reads the data; the place that reads is refreshed when the data changes.
     */
    fun <R> read(ask: T.() -> R): R {
        version
        return core.ask()
    }

    /**
     * Veriyi değiştirir ve ekranı yeniler.
     * Changes the data and refreshes the screen.
     */
    fun <R> change(act: T.() -> R): R = core.act().also { version++ }

    internal fun follow(language: Language, write: T.(Language) -> Unit) {
        if (language == written) return
        written = language
        change { write(language) }
    }
}

/**
 * Veriyi bir kez kurar ve ekran döndürülünce de korur.
 * Builds the data once and keeps it when the screen is rotated too.
 *
 * @param rewrite ekranın dili değişince uygulamanın yazılarını yeniden yazar.
 * Writes the app's texts again when the language of the screen changes.
 * @param make uygulamanın Rust paketindeki, veriyi kuran işlev.
 * The function in the app's Rust package that builds the data.
 */
@Composable
fun <T> rememberTureviaScreen(rewrite: T.(Language) -> Unit = {}, make: (Language) -> T): TureviaScreen<T> {
    val language = Turevia.language
    val screen = retain { TureviaScreen(make(language), language) }
    remember(screen, language) { screen.follow(language, rewrite) }
    return screen
}

/**
 * Verinin ekranın dilindeki, değiştikçe yenilenen görünümü.
 * A view of the data in the language of the screen, refreshed as it changes.
 */
@Composable
internal fun <T, R> TureviaScreen<T>.seen(vararg keys: Any?, ask: T.(Language) -> R): R {
    val language = Turevia.language
    val view by remember(this, language, *keys) { derivedStateOf { read { ask(language) } } }
    return view
}

/**
 * Metnin yerlerini sayı ve yazıyla doldurur.
 * Fills the places in the text with numbers and texts.
 */
@Composable
internal fun filled(text: String, vararg values: Pair<String, Any>): String =
    fillText(text, Turevia.language, values.associate { (name, value) ->
        name to if (value is Int) TextValue.Number(value.toLong()) else TextValue.Text("$value")
    })

/**
 * Yalnız ekran okuyucunun duyduğu söz; değişince okunur.
 * Words that only the screen reader hears; they are read when they change.
 */
@Composable
internal fun Spoken(text: String) = Box(
    Modifier.size(1.dp).semantics {
        liveRegion = LiveRegionMode.Polite
        contentDescription = text
    },
)

internal fun iconOf(id: String) = TureviaIcon.entries.firstOrNull { it.id == id } ?: TureviaIcon.Info

internal fun markTone(id: String) = TureviaTone.entries.firstOrNull { it.id == id } ?: TureviaTone.Plain
