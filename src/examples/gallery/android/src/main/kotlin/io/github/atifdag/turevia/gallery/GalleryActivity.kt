package io.github.atifdag.turevia.gallery

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import io.github.atifdag.turevia.NavItem
import io.github.atifdag.turevia.TextValue
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaApp
import io.github.atifdag.turevia.TureviaButton
import io.github.atifdag.turevia.TureviaButtonKind
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.TureviaIconButton
import io.github.atifdag.turevia.TureviaLook
import io.github.atifdag.turevia.TureviaMenuItem
import io.github.atifdag.turevia.TureviaPageHeader
import io.github.atifdag.turevia.TureviaPersonMenu
import io.github.atifdag.turevia.TureviaSeparator
import io.github.atifdag.turevia.TureviaSize
import io.github.atifdag.turevia.TureviaTabs
import io.github.atifdag.turevia.TureviaTheme
import io.github.atifdag.turevia.chooseLanguage
import io.github.atifdag.turevia.fillText
import io.github.atifdag.turevia.rememberTureviaPreferences

class GalleryActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { Gallery() }
    }
}

/**
 * Kullanıcının seçtikleri ve bulunduğu sayfa.
 * What the user has chosen and the page they are on.
 */
internal class Choices(
    val theme: TureviaTheme,
    val look: TureviaLook,
    val onLanguage: (String) -> Unit,
    val onTheme: (TureviaTheme) -> Unit,
    val onLook: (TureviaLook) -> Unit,
)

@Composable
private fun Gallery() {
    // Seçilenler telefonda saklanır; kullanıcı seçene kadar telefonun dili kullanılır.
    // The choices are kept on the phone; the phone's language is used until the user chooses one.
    val chosen = rememberTureviaPreferences(TureviaTheme.Plain)
    var page by rememberSaveable { mutableStateOf("overview") }
    val choices = Choices(chosen.theme, chosen.look, { chosen.language = chooseLanguage(it) }, { chosen.theme = it }, { chosen.look = it })

    Turevia(chosen) {
        val texts = galleryTexts()
        when (page) {
            "sign-in" -> SignIn(texts, choices) { page = "overview" }
            "splash" -> Splash(texts) { page = "overview" }
            else -> Framed(texts, choices, page) { page = it }
        }
    }
}

@Composable
private fun Framed(texts: GalleryTexts, choices: Choices, page: String, go: (String) -> Unit) {
    val words = Turevia.words
    val items = listOf(
        NavItem("overview", texts.board),
        NavItem(
            "components",
            texts.components,
            listOf(
                NavItem("parts", texts.parts),
                NavItem("form", texts.form),
                NavItem("data", texts.data),
                NavItem("frame", texts.frame),
            ),
        ),
        NavItem(
            "screens",
            texts.screens,
            listOf(
                NavItem("work", texts.work),
                NavItem("calendar", texts.calendar),
                NavItem("stream", texts.stream),
                NavItem("flows", texts.flows),
                NavItem("chat", texts.chat),
                NavItem("mail", texts.mail),
                NavItem("notes", words.notes),
                NavItem("cards", texts.cards),
                NavItem("sign-in", words.signIn),
                NavItem("splash", texts.splash),
            ),
        ),
    )
    val settings = NavItem("settings", words.settings)
    val icon = { id: String ->
        when (id) {
            "components" -> TureviaIcon.Columns
            "screens" -> TureviaIcon.File
            "settings" -> TureviaIcon.Settings
            else -> TureviaIcon.Home
        }
    }
    TureviaApp(
        texts.title,
        items,
        page,
        icon,
        go,
        pinned = listOf(settings),
        logo = { Logo() },
        tools = {
            ChoiceMenus(choices)
            TureviaPersonMenu(
                "Ada Brook",
                listOf(
                    TureviaMenuItem.heading("Ada Brook", "ada@example.com"),
                    TureviaMenuItem(words.settings, TureviaIcon.Settings, separated = true) { go("settings") },
                    TureviaMenuItem(words.signOut, TureviaIcon.SignOut, separated = true) { go("sign-in") },
                ),
            )
        },
        fixed = page == "chat" || page == "mail",
    ) {
        val names = (items.flatMap { listOf(it) + it.items } + settings).associate { it.id to it.label }
        TureviaPageHeader(names.getValue(page))
        when (page) {
            "parts" -> Tabbed(texts.parts, texts.buttons, texts.feedback, texts.icons, texts.people) { tab ->
                when (tab) {
                    0 -> Buttons(texts)
                    1 -> Feedback(texts)
                    2 -> Wrap { for (one in TureviaIcon.entries) TureviaIcon(one) }
                    else -> People(texts)
                }
            }
            "form" -> SampleForm(texts)
            "data" -> Tabbed(
                texts.data,
                texts.customers,
                texts.prices,
                texts.documents,
                texts.largeList,
                texts.streamChanges,
                texts.orgSettings,
                texts.entrySteps,
            ) { tab ->
                when (tab) {
                    0 -> Customers(texts)
                    1 -> Prices(texts)
                    2 -> Documents(texts)
                    3 -> LargeList(texts)
                    4 -> Changes()
                    5 -> Rules(texts)
                    else -> Steps(texts)
                }
            }
            "frame" -> Menus(texts)
            "settings" -> Tabbed(words.settings, words.general, words.about) { tab ->
                if (tab == 0) Settings(texts, choices) else About(texts)
            }
            "work" -> Work(texts)
            "calendar" -> Calendar()
            "stream" -> Stream(texts)
            "flows" -> Approval(texts)
            "chat" -> Chatting()
            "mail" -> Mailing()
            "notes" -> Notes()
            "cards" -> Cards(texts)
            else -> Charts()
        }
    }
}

/**
 * Sayfayı bölümlere ayırır; açık sekme, sayfadan çıkıp dönünce de aynıdır.
 * Divides the page into sections; the open tab stays the same after leaving the page and coming back.
 */
@Composable
private fun Tabbed(label: String, vararg names: String, content: @Composable (Int) -> Unit) {
    var tab by rememberSaveable { mutableIntStateOf(0) }
    TureviaTabs(label, names.mapIndexed { at, name -> at to name }, tab, { tab = it }) { content(tab) }
}

@Composable
private fun Buttons(texts: GalleryTexts) {
    val words = Turevia.words
    var busy by remember { mutableStateOf(false) }
    var count by rememberSaveable { mutableStateOf(0L) }
    val press = { count++; Unit }
    Column(verticalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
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
private fun People(texts: GalleryTexts) = Column(verticalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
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
