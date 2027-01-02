package io.github.atifdag.turevia

import android.content.Context
import android.os.SystemClock
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.GeneralSecurityException
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

private const val CHEST = "AndroidKeyStore"
private const val CIPHER = "AES/GCM/NoPadding"

/**
 * Telefonun şifreli kasası. Oturum anahtarları burada durur; [TureviaPhoneStore] şifrelemez ve yalnız tercihler
 * içindir. Kayıtlar, telefonun dışarı vermediği bir anahtarla şifrelenir; yedekle başka telefona geçen kayıt
 * okunamaz ve kişi yeniden giriş yapar.
 * The encrypted vault of the phone. Session keys are kept here; [TureviaPhoneStore] does not encrypt and is only for
 * preferences. The records are encrypted with a key the phone does not give out; a record that goes to another phone
 * with a backup cannot be read and the person signs in again.
 *
 * @param name kasanın adı.
 * The name of the vault.
 */
class TureviaVault(context: Context, private val name: String = "turevia-vault") {
    private val records = context.applicationContext.getSharedPreferences(name, Context.MODE_PRIVATE)

    private fun key(): SecretKey {
        val chest = KeyStore.getInstance(CHEST).apply { load(null) }
        (chest.getKey(name, null) as? SecretKey)?.let { return it }
        val purposes = KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
        val facts = KeyGenParameterSpec.Builder(name, purposes)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .build()
        val maker = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, CHEST)
        return maker.apply { init(facts) }.generateKey()
    }

    /**
     * Kayıt yoksa veya çözülemezse `null`.
     * `null` if there is no such record or it cannot be decrypted.
     */
    @Synchronized
    fun read(record: String): String? {
        val kept = records.getString(record, null) ?: return null
        return try {
            val (start, sealed) = kept.split(' ').map { Base64.decode(it, Base64.NO_WRAP) }
            val cipher = Cipher.getInstance(CIPHER)
            cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, start))
            cipher.updateAAD(record.toByteArray())
            String(cipher.doFinal(sealed))
        } catch (_: GeneralSecurityException) {
            null
        } catch (_: RuntimeException) {
            null
        }
    }

    /**
     * Kaydı yazar, `null` verilirse siler. Yapılamazsa `false` verir.
     * Writes the record, or deletes it if `null` is given. Gives `false` if it could not be done.
     */
    @Synchronized
    fun write(record: String, text: String?): Boolean {
        val sealed = try {
            text?.let {
                val cipher = Cipher.getInstance(CIPHER)
                cipher.init(Cipher.ENCRYPT_MODE, key())
                // Kaydın adı da mühürlenir; bir kaydın değeri ötekinin yerine konamaz.
                // The name of the record is sealed too; the value of one record cannot be put in place of another.
                cipher.updateAAD(record.toByteArray())
                val sealed = cipher.doFinal(it.toByteArray())
                listOf(cipher.iv, sealed).joinToString(" ") { part -> Base64.encodeToString(part, Base64.NO_WRAP) }
            }
        } catch (_: GeneralSecurityException) {
            return false
        }
        // Uygulama hemen kapanırsa yeni anahtar kaybolmasın diye diske yazılması beklenir.
        // It waits until it is on the disk, so that the new key is not lost if the app closes at once.
        return records.edit().putString(record, sealed).commit()
    }
}

/**
 * Açık oturum: anahtarları şifreli kasada tutar ve giriş anahtarını süresi dolmadan yeniler. Yenileme anahtarı bir
 * kez geçtiği için aynı anda gelen istekler tek yenilemeyi bekler. Uygulamada tek [TureviaSession] bulunur.
 * The open session: it keeps the keys in the encrypted vault and renews the access key before it ends. Since a
 * renewal key is accepted once, requests that come together wait for a single renewal. An app has one
 * [TureviaSession].
 *
 * ```kotlin
 * val session = TureviaSession(TureviaVault(context)) { renewal ->
 *     // `/account/renew` istenir; başlıkta `x-turevia-keys` bulunur.
 *     // `/account/renew` is asked for with the `x-turevia-keys` header.
 *     server.renew(renewal)
 * }
 *
 * // Girişten sonra.
 * // After signing in.
 * session.open(keys)
 *
 * // Her istekten önce; `null` ise giriş ekranı açılır.
 * // Before every request; if it is `null` the sign-in screen opens.
 * val access = session.access() ?: return
 * request.header("Authorization", "Bearer $access")
 * ```
 *
 * @param renew yenileme anahtarını sunucuya gönderir ve yeni anahtarları verir. Sunucu “giriş gerekli” derse `null`
 * verir, sunucuya ulaşılamazsa hata atar.
 * Sends the renewal key to the server and gives the new keys. It gives `null` if the server says “sign-in required”
 * and throws if the server cannot be reached.
 */
class TureviaSession(
    private val vault: TureviaVault,
    private val name: String = "turevia-session",
    private val renew: suspend (String) -> PhoneKeys?,
) {
    private class Held(val access: String, val due: Long, val end: Long)

    private val turn = Mutex()

    @Volatile
    private var held: Held? = null

    /**
     * Kasada bir oturum var mı? Uygulama açılırken hangi ekranın geleceğini söyler.
     * Is there a session in the vault? It tells which screen comes when the app opens.
     */
    val isOpen: Boolean get() = vault.read(name) != null

    /**
     * Girişten sonra anahtarları saklar.
     * Keeps the keys after signing in.
     */
    suspend fun open(keys: PhoneKeys) = withContext(NonCancellable) { turn.withLock { keep(keys) } }

    /**
     * Çıkıştan sonra anahtarları siler.
     * Deletes the keys after signing out.
     */
    suspend fun close() = withContext(NonCancellable) { turn.withLock { drop() } }

    /**
     * Geçerli giriş anahtarı; gerekirse önce yeniler. Oturum kapandıysa `null`. Sunucuya ulaşılamıyorsa ve eldeki
     * anahtarın süresi dolduysa hata atar; oturum durur.
     * The valid access key; it is renewed first if needed. `null` if the session was closed. It throws if the server
     * cannot be reached and the key at hand has ended; the session stays.
     */
    suspend fun access(): String? {
        fresh()?.let { return it }
        // İsteyen ekran kapansa da yenileme biter; yoksa yeni anahtar kaybolurdu.
        // The renewal ends even if the screen that asked closes; otherwise the new key would be lost.
        return withContext(NonCancellable) {
            turn.withLock {
                fresh() ?: vault.read(name)?.let { renewed(it) }
            }
        }
    }

    private suspend fun renewed(renewal: String): String? {
        val keys = try {
            renew(renewal)
        } catch (error: Exception) {
            val last = held ?: throw error
            if (now() < last.end) return last.access
            throw error
        }
        if (keys == null) drop() else keep(keys)
        return keys?.access
    }

    private fun fresh() = held?.takeIf { now() < it.due }?.access

    private fun keep(keys: PhoneKeys) {
        vault.write(name, keys.renewal)
        val left = keys.left.toLong() * 1000
        val due = renewAfter(keys.left).toLong() * 1000
        held = Held(keys.access, now() + due, now() + left)
    }

    private fun drop() {
        held = null
        vault.write(name, null)
    }

    /**
     * Telefon uyurken de işleyen ve saat değişince kaymayan sayaç.
     * A counter that runs while the phone sleeps too and does not shift when the clock is changed.
     */
    private fun now() = SystemClock.elapsedRealtime()
}
