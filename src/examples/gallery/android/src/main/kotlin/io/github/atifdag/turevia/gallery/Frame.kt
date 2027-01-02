package io.github.atifdag.turevia.gallery

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaAbout
import io.github.atifdag.turevia.TureviaButton
import io.github.atifdag.turevia.TureviaCard
import io.github.atifdag.turevia.TureviaCollapse
import io.github.atifdag.turevia.TureviaContextMenu
import io.github.atifdag.turevia.TureviaEntryScreen
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.TureviaLanguageMenu
import io.github.atifdag.turevia.TureviaLook
import io.github.atifdag.turevia.TureviaLookMenu
import io.github.atifdag.turevia.TureviaMenuButton
import io.github.atifdag.turevia.TureviaMenuItem
import io.github.atifdag.turevia.TureviaSegments
import io.github.atifdag.turevia.TureviaSetting
import io.github.atifdag.turevia.TureviaSettingsCard
import io.github.atifdag.turevia.TureviaSignIn
import io.github.atifdag.turevia.TureviaSize
import io.github.atifdag.turevia.TureviaSplash
import io.github.atifdag.turevia.TureviaSplitButton
import io.github.atifdag.turevia.TureviaTheme
import io.github.atifdag.turevia.rememberTureviaForm
import io.github.atifdag.turevia.signInForm
import kotlinx.coroutines.delay

/**
 * Örnek uygulamanın logosu.
 * The logo of the example app.
 */
@Composable
internal fun Logo(side: Dp = 32.dp) {
    val (ground, ink) = Turevia.colors.accent to Turevia.colors.onAccent
    Canvas(Modifier.size(side)) {
        scale(size.width / 32f, Offset.Zero) {
            val (place, box, round) = Triple(Offset(.5f, .5f), Size(31f, 31f), CornerRadius(8f))
            drawRoundRect(ground, place, box, round)
            drawRoundRect(ink.copy(alpha = .35f), place, box, round, Stroke(1f))
            val letter = Path().apply {
                moveTo(9f, 11f)
                lineTo(23f, 11f)
                moveTo(16f, 11f)
                lineTo(16f, 22f)
            }
            drawPath(letter, ink, style = Stroke(3.5f, cap = StrokeCap.Round))
        }
    }
}

/**
 * Dil, görünüm ve tema menüleri.
 * The menus of the language, the look and the theme.
 */
@Composable
internal fun ChoiceMenus(choices: Choices) {
    TureviaLanguageMenu(languageChoices().named(), onLanguage = choices.onLanguage)
    TureviaLookMenu(choices.look, choices.onLook, themes(), choices.onTheme)
}

@Composable
private fun themes(): List<Pair<TureviaTheme, String>> =
    themeChoices(Turevia.language).map { (id, name) -> TureviaTheme.entries.first { it.id == id } to name }

/**
 * Menüler, ikili düğme, basılı tutunca açılan menü ve açılıp kapanan bölüm.
 * The menus, the split button, the menu that opens on a long press and the section that opens and
 * closes.
 */
@Composable
internal fun Menus(texts: GalleryTexts) {
    val (words, colors) = Turevia.words to Turevia.colors
    var chosen by rememberSaveable { mutableStateOf("") }
    val item = { label: String, icon: TureviaIcon -> TureviaMenuItem(label, icon) { chosen = label } }
    val items = listOf(
        item(words.open, TureviaIcon.Folder),
        item(words.edit, TureviaIcon.Edit),
        item(words.copy, TureviaIcon.Copy),
        TureviaMenuItem(words.upload, TureviaIcon.Upload, enabled = false) {},
        TureviaMenuItem(words.delete, TureviaIcon.Delete, danger = true, separated = true) { chosen = words.delete },
    )
    Wrap {
        TureviaMenuButton(words.options, items, icon = TureviaIcon.More)
        TureviaSplitButton(words.save, items, icon = TureviaIcon.Save) { chosen = words.save }
        Text(chosen, color = colors.muted)
    }
    TureviaContextMenu(items) {
        TureviaCard {
            Box(Modifier.fillMaxWidth().padding(vertical = TureviaSize.gap * 6), Alignment.Center) {
                Text(texts.rightClick, color = colors.muted)
            }
        }
    }
    TureviaCollapse(texts.moreAbout) { Text(texts.about) }
}

/**
 * Seçilir seçilmez uygulanan ayarlar.
 * Settings that are applied as soon as they are chosen.
 */
@Composable
internal fun Settings(texts: GalleryTexts, choices: Choices) {
    val (words, now) = Turevia.words to Turevia.language
    TureviaSettingsCard(
        {
            TureviaSetting(words.look, texts.lookHelp) {
                TureviaSegments(words.look, lookChoices(now).named(), choices.look.id) { id ->
                    choices.onLook(TureviaLook.entries.first { it.id == id })
                }
            }
        },
        {
            TureviaSetting(words.theme, texts.themeHelp) {
                TureviaSegments(words.theme, themes(), choices.theme, onSelect = choices.onTheme)
            }
        },
        {
            TureviaSetting(words.language, texts.languageHelp) {
                TureviaSegments(words.language, languageChoices().named(), now.id, onSelect = choices.onLanguage)
            }
        },
    )
}

@Composable
internal fun About(texts: GalleryTexts) = TureviaAbout(
    texts.title,
    copyright = "© 2026 Atıf DAĞ",
    logo = { Logo(72.dp) },
    licenses = listOf("Turevia, MIT" to remember { licenseText() }),
)

/**
 * Giriş ekranı. Sunucunun yanıtı taklittir; “yanlış” parolası girişi durdurur.
 * The sign-in screen. The answer of the server is imitated; the Turkish word for “wrong”
 * as the password stops the sign-in.
 */
@Composable
internal fun SignIn(texts: GalleryTexts, choices: Choices, enter: () -> Unit) {
    val form = rememberTureviaForm(::signInForm)
    var wrong by rememberSaveable { mutableStateOf(false) }
    if (form.isSending) {
        LaunchedEffect(Unit) {
            delay(800)
            wrong = form.read { field("password").text } == "yanlış"
            form.finish(!wrong)
            if (!wrong) enter()
        }
    }
    TureviaEntryScreen(
        texts.title,
        logo = { Logo() },
        tools = { ChoiceMenus(choices) },
        aside = texts.slogan to texts.sloganDetail,
    ) {
        TureviaSignIn(
            form,
            onSignIn = { wrong = false },
            error = if (wrong) texts.signInFailed else null,
            others = { TureviaButton(texts.companyAccount, icon = TureviaIcon.User, onClick = enter) },
        )
    }
}

/**
 * Açılış ekranı. İlk deneme bağlanamaz, “Yeniden dene” uygulamayı açar.
 * The starting screen. The first try cannot connect, “Try again” opens the app.
 */
@Composable
internal fun Splash(texts: GalleryTexts, enter: () -> Unit) {
    var failed by rememberSaveable { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        delay(1500)
        failed = true
    }
    TureviaSplash(
        texts.title,
        logo = { Logo(72.dp) },
        error = if (failed) texts.splashFailed else null,
        note = "0.1.4",
        onRetry = enter,
    )
}
