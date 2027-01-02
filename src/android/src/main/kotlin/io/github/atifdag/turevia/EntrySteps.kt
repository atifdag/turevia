package io.github.atifdag.turevia

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.ui.autofill.ContentType
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.unit.dp
import java.util.TimeZone

/**
 * Giriş kartlarının ortak düzeni: başlık, açıklama, uyarı ve ortadaki bölüm.
 * The shared layout of the entry cards: the heading, the explanation, the warning and the part in the middle.
 */
@Composable
private fun EntryCard(
    title: String,
    modifier: Modifier,
    detail: String = "",
    error: String? = null,
    sent: String? = null,
    signInText: String = "",
    onSignIn: (() -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) = TureviaCard(modifier, TureviaSize.gap * 2) {
    val colors = Turevia.colors
    Column {
        Text(
            title,
            Modifier.semantics { heading() },
            color = colors.accent,
            fontSize = HEADING,
            style = MaterialTheme.typography.titleLarge,
        )
        if (detail.isNotEmpty()) Text(detail, color = colors.muted)
    }
    if (error != null) {
        TureviaAlert(error, tone = TureviaTone.Danger)
    } else if (sent != null) {
        TureviaAlert(sent, tone = TureviaTone.Info)
    }
    content()
    if (onSignIn != null) {
        FlowRow(Modifier.fillMaxWidth(), Arrangement.Center, itemVerticalAlignment = Alignment.CenterVertically) {
            if (signInText.isNotEmpty()) Text(signInText, color = colors.muted)
            TureviaButton(Turevia.words.signIn, kind = TureviaButtonKind.Quiet, onClick = onSignIn)
        }
    }
}

/**
 * Girişin ikinci adımı: doğrulama kodunu soran kart. Formu `rememberTureviaForm(::codeForm)` kurar; kod `code`
 * adıyla okunur.
 * The second step of signing in: the card that asks for the verification code. `rememberTureviaForm(::codeForm)`
 * builds the form; the code is read with the name `code`.
 *
 * @param ways kişinin kullanabileceği yollar; ilki açık gelir.
 * The ways the person can use; the first one is open at the start.
 * @param onSend kodun SMS veya e-postayla gönderilmesi isteğini alır; ilk yol böyleyse kart açılınca da çalışır.
 * Takes the request to send the code by SMS or email; if the first way is one of these it runs when the card opens
 * too.
 * @param sent kod gönderildi mi? Öyleyse kartta yazar.
 * Was the code sent? If so it is written on the card.
 * @param onSignIn verilirse baştan başlatan “Giriş yap” düğmesi çıkar.
 * If given, the “Sign in” button that starts again appears.
 * @param onSubmit kod yazılınca çalışır ve yolu alır; sonuç [TureviaForm.finish] ile bildirilir.
 * Runs when the code is written and takes the way; the result is told with [TureviaForm.finish].
 */
@Composable
fun TureviaCodeCard(
    form: TureviaForm,
    ways: List<CodeWay>,
    onSend: (CodeWay) -> Unit,
    modifier: Modifier = Modifier,
    sent: Boolean = false,
    error: String? = null,
    onSignIn: (() -> Unit)? = null,
    onSubmit: (CodeWay) -> Unit,
) {
    val (words, language) = Turevia.words to Turevia.language
    var way by rememberSaveable { mutableStateOf(ways.firstOrNull() ?: CodeWay.APP) }
    // Ekran döndürülünce kod ikinci kez istenmez.
    // The code is not asked for a second time when the screen is rotated.
    var asked by rememberSaveable { mutableStateOf(false) }
    val now = remember(language, way) { codeWayFacts(language, way) }
    LaunchedEffect(Unit) {
        if (!asked && now.isSent) onSend(way)
        asked = true
    }
    val told = if (sent && now.isSent) words.codeSent else null
    EntryCard(words.secondStep, modifier, now.detail, error, told, onSignIn = onSignIn) {
        TureviaFormView(form, onSave = { onSubmit(way) }) {
            TureviaField("code", words.oneTimeCode)
            TureviaSubmit(words.verify, Modifier.fillMaxWidth())
        }
        FlowRow(horizontalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
            if (now.isSent) {
                TureviaButton(words.sendCodeAgain, icon = TureviaIcon.Refresh, kind = TureviaButtonKind.Quiet) { onSend(way) }
            }
            for (other in ways) {
                if (other == way) continue
                val facts = codeWayFacts(language, other)
                TureviaButton(facts.switch, kind = TureviaButtonKind.Quiet) {
                    way = other
                    if (facts.isSent) onSend(other)
                }
            }
        }
    }
}

/**
 * Kişinin hangi kurumla devam edeceğini soran kart.
 * The card that asks which organization the person continues with.
 *
 * @param onChoose seçilen kurumun numarasını alır.
 * Takes the number of the chosen organization.
 */
@Composable
fun TureviaTenantChoice(
    tenants: List<PhoneTenant>,
    modifier: Modifier = Modifier,
    isSending: Boolean = false,
    error: String? = null,
    onChoose: (String) -> Unit,
) = EntryCard(Turevia.words.chooseTenant, modifier, Turevia.words.chooseTenantDetail, error) {
    Column(verticalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
        for (one in tenants) {
            TureviaButton(one.name, Modifier.fillMaxWidth(), icon = TureviaIcon.Building, enabled = !isSending) { onChoose(one.id) }
        }
    }
}

/**
 * Yazının karekodu. Zemini her temada beyazdır; telefonlar koyu zemindeki kodu okuyamayabilir.
 * The QR code of a text. Its ground is white in every theme; phones may not read a code on a dark ground.
 *
 * @param label ekran okuyucunun söylediği ad.
 * The name a screen reader says.
 */
@Composable
fun TureviaQrCode(text: String, label: String, modifier: Modifier = Modifier) {
    val squares = remember(text) { qrSquares(text) }
    val said = Modifier.semantics {
        role = Role.Image
        contentDescription = label
    }
    Canvas(modifier.size(208.dp).background(Color.White).then(said)) {
        if (squares == null) return@Canvas
        val count = squares.size.toInt()
        val side = size.width / (count + 8)
        // Tek parça çizilir; ayrı kareler arasında açık çizgiler kalırdı.
        // It is drawn as one piece; light lines would stay between separate squares.
        val path = Path()
        squares.dark.forEachIndexed { at, dark ->
            val place = Offset((at % count + 4) * side, (at / count + 4) * side)
            if (dark) path.addRect(androidx.compose.ui.geometry.Rect(place, Size(side, side)))
        }
        drawContext.canvas.drawPath(path, androidx.compose.ui.graphics.Paint().apply { isAntiAlias = false })
    }
}

/**
 * Doğrulama uygulamasını kuran kart: karekod, kopyalanacak anahtar ve ilk kod. Formu
 * `rememberTureviaForm(::codeForm)` kurar.
 * The card that sets up the authenticator app: the QR code, the key to be copied and the first code.
 * `rememberTureviaForm(::codeForm)` builds the form.
 *
 * @param link sunucunun verdiği kurulum bağlantısı.
 * The setup link given by the server.
 * @param key sunucunun verdiği kurulum anahtarı.
 * The setup key given by the server.
 */
@Composable
fun TureviaAuthenticatorSetup(
    form: TureviaForm,
    link: String,
    key: String,
    modifier: Modifier = Modifier,
    error: String? = null,
    onSubmit: () -> Unit,
) {
    val (words, context) = Turevia.words to LocalContext.current
    EntryCard(words.setUpApp, modifier, words.setUpAppDetail, error) {
        TureviaQrCode(link, words.qrCode, Modifier.align(Alignment.CenterHorizontally))
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(words.setupKey, color = Turevia.colors.muted, style = MaterialTheme.typography.bodySmall)
                val style = MaterialTheme.typography.bodyMedium
                Text(
                    spacedKey(key),
                    style = style.copy(fontFamily = FontFamily.Monospace, textDirection = TextDirection.Ltr),
                )
            }
            TureviaIconButton(TureviaIcon.Copy, words.copy) { copyText(context, key) }
        }
        TureviaFormView(form, onSave = onSubmit) {
            TureviaField("code", words.oneTimeCode)
            TureviaSubmit(words.verify, Modifier.fillMaxWidth())
        }
    }
}

/**
 * Parola yenileme bağlantısı isteyen kart. Formu `rememberTureviaForm(::resetForm)` kurar; adres `email` adıyla
 * okunur.
 * The card that asks for a link to reset the password. `rememberTureviaForm(::resetForm)` builds the form; the
 * address is read with the name `email`.
 *
 * @param sent istek gönderildiyse formun yerine bunu söyleyen yazı gelir. Adres kayıtlı olmasa da aynı yazı görünür.
 * If the request was sent, a text that says so takes the place of the form. The same text is seen even if the
 * address is not known.
 */
@Composable
fun TureviaResetCard(
    form: TureviaForm,
    onSignIn: () -> Unit,
    modifier: Modifier = Modifier,
    sent: Boolean = false,
    error: String? = null,
    onSubmit: () -> Unit,
) {
    val words = Turevia.words
    val (detail, told) = if (sent) "" to words.resetSent else words.resetDetail to null
    EntryCard(words.resetPassword, modifier, detail, error, told, words.rememberedPassword, onSignIn) {
        if (sent) return@EntryCard
        TureviaFormView(form, onSave = onSubmit) {
            TureviaField("email", words.email, autofill = ContentType.Username + ContentType.EmailAddress)
            TureviaSubmit(words.sendLink, Modifier.fillMaxWidth())
        }
    }
}

/**
 * E-postadaki bağlantıdan gelen kişinin yeni parolasını yazdığı kart. Formu
 * `rememberTureviaForm(::newPasswordForm)` kurar; parola `password` adıyla okunur.
 * The card where a person who came from the link in an email writes the new password.
 * `rememberTureviaForm(::newPasswordForm)` builds the form; the password is read with the name `password`.
 */
@Composable
fun TureviaNewPasswordCard(
    form: TureviaForm,
    onSignIn: () -> Unit,
    modifier: Modifier = Modifier,
    error: String? = null,
    onSubmit: () -> Unit,
) {
    val words = Turevia.words
    EntryCard(
        words.newPassword,
        modifier,
        words.newPasswordDetail,
        error,
        signInText = words.rememberedPassword,
        onSignIn = onSignIn,
    ) {
        TureviaFormView(form, onSave = onSubmit) {
            TureviaField("password", words.newPassword, help = passwordHelp(Turevia.language), autofill = ContentType.NewPassword)
            TureviaSubmit(words.save, Modifier.fillMaxWidth())
        }
    }
}

/**
 * Davet bağlantısından gelen kişinin kartı. Formu `rememberTureviaForm { invitationForm(it, hasAccount) }` kurar;
 * hesabı olan yalnız kabul eder, olmayanın yazdıkları `name` ve `password` adlarıyla okunur.
 * The card of a person who came from an invitation link. `rememberTureviaForm { invitationForm(it, hasAccount) }`
 * builds the form; a person who has an account only accepts, and what the others wrote is read with the names `name`
 * and `password`.
 */
@Composable
fun TureviaInvitationCard(
    form: TureviaForm,
    email: String,
    modifier: Modifier = Modifier,
    tenant: String? = null,
    hasAccount: Boolean = false,
    error: String? = null,
    onSubmit: () -> Unit,
) {
    val (words, language) = Turevia.words to Turevia.language
    EntryCard(words.acceptInvite, modifier, invitationDetail(language, tenant, hasAccount), error) {
        Row(
            Modifier.semantics(mergeDescendants = true) {},
            Arrangement.spacedBy(TureviaSize.gap),
            Alignment.CenterVertically,
        ) {
            TureviaIcon(TureviaIcon.Mail, color = Turevia.colors.muted)
            Text(email)
        }
        TureviaFormView(form, onSave = onSubmit) {
            if (!hasAccount) {
                TureviaField("name", words.fullName, autofill = ContentType.PersonFullName)
                TureviaField("password", words.password, help = passwordHelp(language), autofill = ContentType.NewPassword)
            }
            TureviaSubmit(words.acceptInvite, Modifier.fillMaxWidth())
        }
    }
}

/**
 * Kişinin girdiği cihazlar. Tanımadığı cihazı tek tek veya hepsini birden çıkarır.
 * The devices the person is signed in on. One that is not recognized is signed out alone, or all at once.
 *
 * @param sessions sunucunun `/account/sessions` yanıtı, [readOpenSessions] ile okunur.
 * The response of the server to `/account/sessions`, read with [readOpenSessions].
 * @param onClose kapatılacak oturumun numarasını alır.
 * Takes the number of the session to close.
 */
@Composable
fun TureviaDevices(
    sessions: List<PhoneSession>,
    onClose: (String) -> Unit,
    modifier: Modifier = Modifier,
    isSending: Boolean = false,
    onCloseOthers: () -> Unit,
) = TureviaCard(modifier) {
    val words = Turevia.words
    Text(
        words.openSessions,
        Modifier.semantics { heading() },
        fontWeight = FontWeight.SemiBold,
        style = MaterialTheme.typography.titleMedium,
    )
    sessions.forEachIndexed { at, session ->
        if (at > 0) TureviaSeparator()
        Device(session, !isSending) { onClose(session.id) }
    }
    if (sessions.any { !it.isOwn }) {
        TureviaButton(words.closeOtherSessions, icon = TureviaIcon.SignOut, enabled = !isSending, onClick = onCloseOthers)
    }
}

@Composable
private fun Device(session: PhoneSession, enabled: Boolean, close: () -> Unit) {
    val (language, colors) = Turevia.language to Turevia.colors
    val row = remember(language, session) {
        deviceRow(language, session, TimeZone.getDefault().getOffset(session.seen) / 60_000)
    }
    Row(
        Modifier.fillMaxWidth(),
        Arrangement.spacedBy(TureviaSize.gap * 1.5f),
        Alignment.CenterVertically,
    ) {
        TureviaIcon(if (row.isPhone) TureviaIcon.Phone else TureviaIcon.Computer, color = colors.muted)
        Column(Modifier.weight(1f).semantics(mergeDescendants = true) {}) {
            Text(row.title, fontWeight = FontWeight.SemiBold)
            for (fact in listOf(session.address, row.lastUsed)) {
                if (!fact.isNullOrEmpty()) Text(fact, color = colors.muted, style = MaterialTheme.typography.bodySmall)
            }
        }
        if (session.isOwn) {
            TureviaBadge(Turevia.words.thisDevice, active = true)
        } else {
            TureviaIconButton(TureviaIcon.SignOut, row.close, enabled = enabled, onClick = close)
        }
    }
}
