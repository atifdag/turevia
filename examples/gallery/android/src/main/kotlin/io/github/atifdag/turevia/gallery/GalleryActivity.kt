package io.github.atifdag.turevia.gallery

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import io.github.atifdag.turevia.TextValue
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaButton
import io.github.atifdag.turevia.TureviaButtonKind
import io.github.atifdag.turevia.TureviaCard
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.TureviaIconButton
import io.github.atifdag.turevia.TureviaLook
import io.github.atifdag.turevia.TureviaScroll
import io.github.atifdag.turevia.TureviaSegments
import io.github.atifdag.turevia.TureviaSeparator
import io.github.atifdag.turevia.TureviaSize
import io.github.atifdag.turevia.TureviaTheme
import io.github.atifdag.turevia.chooseLanguage
import io.github.atifdag.turevia.fillText

class GalleryActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { Gallery() }
    }
}

@Composable
private fun Gallery() {
    // Kullanıcı seçene kadar telefonun dili kullanılır.
    // The phone's language is used until the user chooses one.
    var language by rememberSaveable { mutableStateOf<String?>(null) }
    var theme by rememberSaveable { mutableStateOf(TureviaTheme.Turevia) }
    var look by rememberSaveable { mutableStateOf(TureviaLook.System) }

    Turevia(theme, look, language?.let { chooseLanguage(it) }) {
        val texts = galleryTexts()
        TureviaScroll(
            texts.title,
            Modifier
                .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal))
                .imePadding()
                .padding(horizontal = TureviaSize.gap * 2),
            spacing = TureviaSize.gap * 2,
        ) {
            Heading(texts.title, large = true)
            val now = Turevia.language
            val words = Turevia.words
            TureviaCard(spacing = TureviaSize.gap * 2) {
                TureviaSegments(words.language, languageChoices().named(), now.id) { language = it }
                TureviaSegments(words.theme, themeChoices(now).named(), theme.id) { id ->
                    theme = TureviaTheme.entries.first { it.id == id }
                }
                TureviaSegments(words.look, lookChoices(now).named(), look.id) { id ->
                    look = TureviaLook.entries.first { it.id == id }
                }
            }
            Buttons(texts)
            TureviaCard {
                Heading(texts.icons)
                Wrap { for (icon in TureviaIcon.entries) TureviaIcon(icon) }
            }
            SampleForm(texts)
            Feedback(texts)
            Charts()
            Customers(texts)
            Prices(texts)
            Documents(texts)
            People(texts)
            Spacer(Modifier.navigationBarsPadding())
        }
    }
}

@Composable
private fun Buttons(texts: GalleryTexts) {
    val words = Turevia.words
    var busy by remember { mutableStateOf(false) }
    var count by rememberSaveable { mutableStateOf(0L) }
    val press = { count++; Unit }
    TureviaCard {
        Heading(texts.buttons)
        Wrap {
            TureviaButton(
                words.save,
                kind = TureviaButtonKind.Primary,
                icon = TureviaIcon.Save,
                busy = busy,
                onClick = press,
            )
            TureviaButton(words.cancel, onClick = press)
            TureviaButton(
                words.details,
                kind = TureviaButtonKind.Quiet,
                tip = texts.detailsTip,
                onClick = press,
            )
            TureviaButton(
                words.delete,
                kind = TureviaButtonKind.Danger,
                icon = TureviaIcon.Delete,
                onClick = press,
            )
            TureviaButton(texts.disabled, enabled = false, onClick = press)
            TureviaIconButton(TureviaIcon.Refresh, texts.wait) { busy = !busy }
        }
        val pressed = fillText(texts.pressed, Turevia.language, mapOf("count" to TextValue.Number(count)))
        Text(pressed, color = Turevia.colors.muted)
    }
}

@Composable
private fun People(texts: GalleryTexts) = TureviaCard {
    Heading(texts.people)
    for (person in people(Turevia.language)) {
        Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween) {
            Text(person.name, Modifier.weight(1f))
            Text(person.amount)
        }
    }
    TureviaSeparator()
    Text(texts.about, color = Turevia.colors.muted)
}

@Composable
internal fun Heading(text: String, large: Boolean = false) {
    val style = with(MaterialTheme.typography) { if (large) titleLarge else titleSmall }
    Text(text, Modifier.semantics { heading() }, style = style)
}

@Composable
internal fun Wrap(content: @Composable () -> Unit) = FlowRow(
    horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap),
    verticalArrangement = Arrangement.spacedBy(TureviaSize.gap),
    itemVerticalAlignment = Alignment.CenterVertically,
) { content() }

/**
 * Örnek uygulamanın kendi yazıları, ekranın dilinde.
 * The example app's own texts, in the language of the screen.
 */
@Composable
private fun galleryTexts(): GalleryTexts {
    val language = Turevia.language
    return remember(language) { GalleryTexts(galleryTexts(language)) }
}

internal fun List<Choice>.named() = map { it.id to it.name }
