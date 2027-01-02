package io.github.atifdag.turevia

import android.content.Context
import androidx.test.platform.app.InstrumentationRegistry
import java.io.IOException
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

private const val FILE = "turevia-vault-test"

/**
 * Şifreli kasanın ve oturum yenilemenin davranışı.
 * How the encrypted vault and the renewal of the session behave.
 */
class SessionTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val vault = TureviaVault(context, FILE)
    private val records = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    @After
    fun clean() {
        records.edit().clear().commit()
    }

    private fun keys(number: Int, left: Int) = PhoneKeys("access-$number", "renewal-$number", left.toULong())

    /**
     * Neyi: kasadaki kaydın şifreli durmasını. Niçin: telefonun dosyalarını okuyan biri oturumu çalamamalıdır.
     * Nasıl: yazılır, dosyada açık hâli aranır, geri okunur; bozulan ve başka ada taşınan kayıt okunamaz.
     * What: a record in the vault is kept encrypted. Why: someone who reads the files of the phone must not be able
     * to steal the session. How: it is written, its plain form is looked for in the file and it is read back; a
     * record that was damaged or moved to another name cannot be read.
     */
    @Test
    fun theVaultKeepsRecordsEncrypted() {
        assertTrue(vault.write("one", "gizli"))
        assertEquals("gizli", vault.read("one"))
        val kept = records.getString("one", null)!!
        assertFalse(kept.contains("gizli"))
        records.edit().putString("two", kept).putString("three", "bozuk").commit()
        assertNull(vault.read("two"))
        assertNull(vault.read("three"))
        assertTrue(vault.write("one", null))
        assertNull(vault.read("one"))
    }

    /**
     * Neyi: aynı anda gelen isteklerin tek yenilemeyle yetinmesini. Niçin: yenileme anahtarı ikinci kez gönderilirse
     * sunucu onu çalınmış sayar ve oturumu kapatır. Nasıl: süresi dolmuş anahtarla beş istek birlikte başlar,
     * yenilemeler sayılır.
     * What: requests that come together settle for a single renewal. Why: if a renewal key is sent a second time the
     * server takes it as stolen and closes the session. How: five requests start together with a key that has ended
     * and the renewals are counted.
     */
    @Test
    fun requestsTogetherRenewOnce() = runBlocking {
        val sent = mutableListOf<String>()
        val session = TureviaSession(vault) { renewal ->
            sent += renewal
            delay(100)
            keys(2, 900)
        }
        session.open(keys(1, 0))
        val all = List(5) { async { session.access() } }.awaitAll()
        assertEquals(List(5) { "access-2" }, all)
        assertEquals(listOf("renewal-1"), sent)
        // Yeni anahtar kasadadır; uygulama yeniden açılınca oturum sürer.
        // The new key is in the vault; the session goes on when the app opens again.
        assertEquals("renewal-2", vault.read("turevia-session"))
    }

    /**
     * Neyi: bağlantı yokken oturumun durmasını, sunucu reddedince kapanmasını. Niçin: tünelden geçen kişi
     * oturumundan olmamalı, kapatılan oturum da telefonda kalmamalıdır. Nasıl: yenileme önce hata atar, sonra boş
     * verir.
     * What: the session stays while there is no connection and closes when the server refuses. Why: a person in a
     * tunnel must not lose the session, and a session that was closed must not stay on the phone. How: the renewal
     * first throws and then gives nothing.
     */
    @Test
    fun theSessionStaysOfflineAndClosesWhenRefused() {
        var offline = true
        val session = TureviaSession(vault) { if (offline) throw IOException() else null }
        runBlocking { session.open(keys(1, 0)) }
        assertThrows(IOException::class.java) { runBlocking { session.access() } }
        assertTrue(session.isOpen)
        offline = false
        assertNull(runBlocking { session.access() })
        assertFalse(session.isOpen)
    }
}
