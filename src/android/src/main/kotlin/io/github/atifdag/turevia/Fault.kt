package io.github.atifdag.turevia

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics

internal const val CRASHES = "turevia-reports"
internal const val LAST_CRASH = "turevia-last-crash"

/**
 * Yapılamayan işin ekrandaki anlatımı: sade cümlesi, hata kodu ve “Yeniden dene” düğmesi. Sayfa
 * yüklenemediğinde içeriğin yerinde durur.
 * How work that could not be done is told on the screen: its plain sentence, the error code and a
 * “Retry” button. It stands in place of the content when a page could not be loaded.
 *
 * @param text hazır cümlenin yerine geçer; uygulamanın kendi türünde verilir.
 * Takes the place of the ready sentence; it is given for the app's own kind.
 * @param onRetry işi yeniden yapar; verilmezse düğme görünmez.
 * Does the work again; if it is not given the button is not seen.
 * @param action başka bir düğme, örneğin “Giriş yap”.
 * Another button, for example “Sign in”.
 */
@Composable
fun TureviaFault(
    fault: PhoneFault,
    modifier: Modifier = Modifier,
    text: String? = null,
    onRetry: (() -> Unit)? = null,
    action: (@Composable () -> Unit)? = null,
) {
    val icon = when (fault.kind()) {
        "sign_in_required", "not_allowed" -> TureviaIcon.Lock
        "not_found" -> TureviaIcon.Search
        else -> TureviaIcon.Warning
    }
    val words = Turevia.words
    TureviaEmpty(
        text ?: fault.text(Turevia.language),
        modifier.semantics { liveRegion = LiveRegionMode.Assertive },
        text = fault.codeLine(Turevia.language),
        icon = icon,
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(TureviaSize.gap), horizontalAlignment = Alignment.CenterHorizontally) {
            onRetry?.let { TureviaButton(words.retry, icon = TureviaIcon.Refresh, onClick = it) }
            action?.invoke()
        }
    }
}

/**
 * Yapılamayan işin bildirimini, hata koduyla gösterir; kullanıcı kapatana kadar kalır.
 * Shows the notice of work that could not be done, with its error code; it stays until the user
 * closes it.
 */
fun TureviaNotices.show(fault: PhoneFault, language: Language) =
    show(listOfNotNull(fault.text(language), fault.codeLine(language)).joinToString(" "), TureviaTone.Danger)

/**
 * Telefonda oluşan hataları saklar; uygulama bekleyenleri sunucuya gönderir. Uygulamanın başında bir
 * kez kurulur.
 * Keeps the errors on the phone; the app sends the waiting ones to the server. It is set up once at
 * the start of the app.
 *
 * @param app uygulamanın adı ve sürümü, örneğin `shop 1.2 android`.
 * The name and version of the app, for example `shop 1.2 android`.
 */
class TureviaCrashes(private val store: TureviaStore, private val app: String) {
    /**
     * Önceki çalışmada uygulamayı kapatan hatanın kodu; yoksa `null`. Ekran açılınca kullanıcıya
     * söylenebilir.
     * The code of the error that closed the app the last time it ran; `null` if there is none. The user
     * can be told when the screen opens.
     */
    val last: String? = store.read(LAST_CRASH).also { store.write(LAST_CRASH, null) }

    /**
     * Uygulamayı kapatacak hatayı, kapanmadan önce saklar. Telefon uygulamayı yine kapatır.
     * Keeps an error that will close the app before it closes. The phone still closes the app.
     */
    fun watch() {
        val before = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { thread, error ->
            runCatching { store.write(LAST_CRASH, keep(error)) }
            before?.uncaughtException(thread, error)
        }
    }

    /**
     * Uygulamanın yakaladığı hatayı saklar ve kullanıcıya gösterilecek kodu verir.
     * Keeps an error the app caught and gives the code to show the user.
     */
    fun keep(error: Throwable): String {
        val place = error.stackTrace.firstOrNull()?.toString().orEmpty()
        val kept = keepCrash(store.read(CRASHES), app, error.stackTraceToString(), place)
        store.write(CRASHES, kept.text)
        return kept.code
    }

    /**
     * Sunucuya gönderilecek yazı; bekleyen hata yoksa `null`.
     * The text to send to the server; `null` if no error is waiting.
     */
    fun waiting(): String? = store.read(CRASHES)

    /**
     * Gönderilen hataları siler; bu sırada eklenenler kalır.
     * Deletes the errors that were sent; the ones added meanwhile stay.
     */
    fun sent(text: String) = store.write(CRASHES, store.read(CRASHES)?.let { dropCrashes(it, text) })
}
