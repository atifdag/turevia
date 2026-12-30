package io.github.atifdag.turevia

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.autofill.ContentType
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp

/**
 * Uygulamanın dışındaki ekranların düzeni: üstte çubuk, ortada kart, geniş ekranda yanda tanıtım
 * yazısı.
 * The layout of the screens outside the app: a bar on top, a card in the middle and, on a wide
 * screen, an introduction beside it.
 *
 * @param aside tanıtımın başlığı ve cümlesi.
 * The heading and the sentence of the introduction.
 * @param content ortadaki bölüm, örneğin [TureviaSignIn].
 * The part in the middle, for example [TureviaSignIn].
 */
@Composable
fun TureviaEntryScreen(
    name: String,
    modifier: Modifier = Modifier,
    logo: (@Composable () -> Unit)? = null,
    tools: @Composable RowScope.() -> Unit = {},
    aside: Pair<String, String>? = null,
    content: @Composable () -> Unit,
) = Column(modifier.fillMaxSize().imePadding()) {
    TopBar(name, logo, tools)
    BoxWithConstraints {
        val wide = maxWidth >= 840.dp
        Row {
            Box(
                Modifier
                    .weight(1.27f)
                    .fillMaxHeight()
                    .windowInsetsPadding(WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal)),
                Alignment.Center,
            ) {
                Box(
                    Modifier.verticalScroll(rememberScrollState()).navigationBarsPadding().padding(TureviaSize.gap * 2),
                ) { Box(Modifier.widthIn(max = 416.dp)) { content() } }
            }
            if (aside == null || !wide) return@Row
            val colors = Turevia.colors
            Column(
                Modifier.weight(1f).fillMaxHeight().background(colors.selected).padding(TureviaSize.gap * 6),
                Arrangement.spacedBy(TureviaSize.gap * 2, Alignment.CenterVertically),
            ) {
                Text(aside.first, color = colors.accent, fontSize = HEADING, style = MaterialTheme.typography.titleLarge)
                Text(aside.second)
            }
        }
    }
}

/**
 * Giriş kartı. Formu `rememberTureviaForm(::signInForm)` kurar; yazılanlar `email`, `password` ve
 * `stay` adlarıyla okunur. Telefonun parola yöneticisi kutuları doldurur.
 * The sign-in card. `rememberTureviaForm(::signInForm)` builds the form; what was written is read with
 * the names `email`, `password` and `stay`. The password manager of the phone fills the boxes.
 *
 * @param onSignIn alanlar doluysa çalışır; sonuç [TureviaForm.finish] ile bildirilir.
 * Runs if the fields are filled; the result is told with [TureviaForm.finish].
 * @param error girişin neden olmadığı. Adresin kayıtlı olup olmadığını belli etmeyen bir cümle yazın.
 * Why signing in failed. Write a sentence that does not reveal whether the address is known.
 * @param onForgot verilirse “Parolamı unuttum” düğmesi çıkar.
 * If given, the “I forgot my password” button appears.
 * @param onSignUp verilirse kartın altında kayıt düğmesi çıkar.
 * If given, the sign-up button appears below the card.
 * @param others başka giriş yollarının düğmeleri, örneğin kurum hesabı.
 * The buttons of other ways to sign in, for example a company account.
 */
@Composable
fun TureviaSignIn(
    form: TureviaForm,
    onSignIn: () -> Unit,
    modifier: Modifier = Modifier,
    error: String? = null,
    onForgot: (() -> Unit)? = null,
    onSignUp: (() -> Unit)? = null,
    others: (@Composable () -> Unit)? = null,
) = TureviaCard(modifier, TureviaSize.gap * 2) {
    val (words, colors) = Turevia.words to Turevia.colors
    Column {
        Text(
            words.signIn,
            Modifier.semantics { heading() },
            color = colors.accent,
            fontSize = HEADING,
            style = MaterialTheme.typography.titleLarge,
        )
        Text(words.signInDetail, color = colors.muted)
    }
    if (error != null) TureviaAlert(error, tone = TureviaTone.Danger)
    TureviaFormView(form, onSave = onSignIn) {
        TureviaField("email", words.email, autofill = ContentType.Username + ContentType.EmailAddress)
        TureviaField("password", words.password)
        FlowRow(
            Modifier.fillMaxWidth(),
            Arrangement.SpaceBetween,
            itemVerticalAlignment = Alignment.Top,
        ) {
            TureviaField("stay", words.staySignedIn, wide = false, marked = false)
            if (onForgot != null) {
                TureviaButton(words.forgotPassword, kind = TureviaButtonKind.Quiet, onClick = onForgot)
            }
        }
        TureviaSubmit(words.signIn, Modifier.fillMaxWidth())
    }
    if (others != null) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
            TureviaSeparator(Modifier.weight(1f))
            Text(words.or, color = colors.muted, style = MaterialTheme.typography.bodySmall)
            TureviaSeparator(Modifier.weight(1f))
        }
        Column(Modifier.fillMaxWidth(), Arrangement.spacedBy(TureviaSize.gap), Alignment.CenterHorizontally) { others() }
    }
    if (onSignUp != null) {
        FlowRow(
            Modifier.fillMaxWidth(),
            Arrangement.Center,
            itemVerticalAlignment = Alignment.CenterVertically,
        ) {
            Text(words.noAccount, color = colors.muted)
            TureviaButton(words.signUp, kind = TureviaButtonKind.Quiet, onClick = onSignUp)
        }
    }
}

/**
 * Uygulama hazırlanırken görünen ekran: logo, ad ve ilerleme. Hazırlanamazsa nedeni ve “Yeniden dene”
 * düğmesi çıkar.
 * The screen seen while the app gets ready: the logo, the name and the progress. If it cannot get
 * ready, the reason and the “Try again” button appear.
 *
 * @param percent bilinmiyorsa verilmez; çizgi hareket eder.
 * It is not given if unknown; the line moves.
 * @param error hazırlanamamanın nedeni.
 * The reason it could not get ready.
 * @param note en altta duran yazı, örneğin sürüm.
 * The text at the very bottom, for example the version.
 */
@Composable
fun TureviaSplash(
    name: String,
    modifier: Modifier = Modifier,
    logo: (@Composable () -> Unit)? = null,
    percent: Int? = null,
    error: String? = null,
    note: String? = null,
    onRetry: () -> Unit = {},
) = Column(
    modifier.fillMaxSize().safeDrawingPadding().padding(TureviaSize.gap * 3),
    horizontalAlignment = Alignment.CenterHorizontally,
) {
    val (words, colors) = Turevia.words to Turevia.colors
    Column(
        Modifier.weight(1f).widthIn(max = 320.dp).verticalScroll(rememberScrollState()),
        Arrangement.spacedBy(TureviaSize.gap * 2, Alignment.CenterVertically),
        Alignment.CenterHorizontally,
    ) {
        logo?.invoke()
        Text(
            name,
            Modifier.semantics { heading() },
            color = colors.accent,
            fontSize = HEADING,
            style = MaterialTheme.typography.titleLarge.copy(textAlign = TextAlign.Center),
        )
        if (error == null) {
            TureviaProgress(words.loading, percent = percent)
        } else {
            TureviaAlert(error, tone = TureviaTone.Danger)
            TureviaButton(words.retry, onClick = onRetry)
        }
    }
    if (note != null) Text(note, color = colors.muted, style = MaterialTheme.typography.bodySmall)
}
