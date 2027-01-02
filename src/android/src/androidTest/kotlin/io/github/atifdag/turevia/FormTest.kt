package io.github.atifdag.turevia

import android.content.ContentValues
import android.content.Intent
import android.net.Uri
import android.provider.MediaStore
import android.view.KeyEvent
import androidx.activity.compose.LocalActivityResultRegistryOwner
import androidx.activity.result.ActivityResultRegistry
import androidx.activity.result.ActivityResultRegistryOwner
import androidx.activity.result.contract.ActivityResultContract
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.core.app.ActivityOptionsCompat
import androidx.test.platform.app.InstrumentationRegistry
import io.github.atifdag.turevia.gallery.customerForm
import io.github.atifdag.turevia.gallery.customerTable
import io.github.atifdag.turevia.gallery.sampleFields
import io.github.atifdag.turevia.gallery.sampleForm
import io.github.atifdag.turevia.gallery.saveCustomer
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/**
 * Formun dokunma, klavye ve ekran okuyucuyla davranışı.
 * How the form behaves with touch, a keyboard and a screen reader.
 */
class FormTest {
    @get:Rule
    val screen = createComposeRule()

    private val turkish = chooseLanguage("tr")
    private lateinit var form: TureviaForm
    private var saves = 0
    private val sent = mutableListOf<Pair<Long, Uri>>()

    /**
     * Örnek formun bir adımını gösterir; önceki adımların zorunlu alanları doludur.
     * Shows one step of the example form; the required fields of the steps before are filled.
     */
    private fun show(step: Int = 0, language: () -> Language = { turkish }, around: @Composable (@Composable () -> Unit) -> Unit = { it() }) {
        val core = sampleForm(turkish)
        repeat(step) {
            for ((name, text) in listOf("name" to "Ada", "email" to "ada@example.com", "password" to PASSWORD, "again" to PASSWORD)) {
                core.write(name, text)
            }
            core.choose("city", "Ankara")
            assertEquals(Pressed.Next, core.pressSubmit())
        }
        screen.setContent {
            around {
                Turevia(language = language()) {
                    form = rememberTureviaForm { core }
                    Column(Modifier.verticalScroll(rememberScrollState())) {
                        TureviaFormView(form, onFiles = { sent += it }, onSave = { saves++ }) {
                            TureviaFields {
                                for (field in sampleFields(form.step, Turevia.language)) {
                                    TureviaField(
                                        field.name,
                                        field.label,
                                        help = field.help,
                                        options = field.options.map { it.id to it.name },
                                        widget = when (field.name) {
                                            "contact" -> TureviaWidget.Radios
                                            "city", "languages" -> TureviaWidget.Search
                                            "teams" -> TureviaWidget.Transfer
                                            else -> TureviaWidget.Auto
                                        },
                                    )
                                }
                            }
                            TureviaBack()
                            TureviaSubmit("Kaydet")
                        }
                    }
                }
            }
        }
    }

    private fun box(label: String) = screen.onNode(hasText(label, substring = true) and hasSetTextAction())

    private fun SemanticsNodeInteraction.error() =
        fetchSemanticsNode().config.getOrNull(SemanticsProperties.Error)

    /**
     * Neyi: telefon numarasının yazılırken biçimlenmesi. Niçin: kural Rust'tadır, telefon klavyesi
     * yazıyı kendi tutar; ikisi ayrılırsa harf kaybolur. Nasıl: numara parça parça yazılır.
     * What: a phone number takes its form while it is typed. Why: the rule is in Rust and the phone
     * keyboard keeps its own text; if the two part, letters are lost. How: the number is typed piece
     * by piece.
     */
    @Test
    fun aPhoneNumberTakesItsFormWhileTyping() {
        show()
        val phone = box("Telefon")
        phone.performScrollTo()
        for (piece in listOf("+90", "312", "000", "0000")) phone.performTextInput(piece)
        assertEquals("+90 312 000 00 00", form.read { field("phone").text })
        val shown = phone.fetchSemanticsNode().config.getOrNull(SemanticsProperties.EditableText)
        assertEquals("+90 312 000 00 00", shown?.text)
    }

    /**
     * Neyi: aranarak seçilen kutunun türü ve boş açıklama satırları. Niçin: TalkBack kutunun liste
     * açtığını söylemezse kullanıcı yazı bekler; boş satırda durursa hiçbir şey okumaz. Nasıl:
     * kutunun türüne bakılır, metni boş olan parça aranır.
     * What: the kind of a box chosen by searching, and the empty explanation lines. Why: if TalkBack
     * does not say that the box opens a list, the user expects to type; if it stops on an empty line
     * it reads nothing. How: the kind of the box is checked and a part with an empty text is looked
     * for.
     */
    @Test
    fun aPickedBoxTellsItsKindAndAnEmptyLineIsNotAStop() {
        show()
        screen.onNode(hasText("Şehir") and SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.DropdownList)).assertExists()
        val empty = SemanticsMatcher("boş yazı") { node ->
            node.config.getOrNull(SemanticsProperties.Text)?.all { it.text.isEmpty() } == true
        }
        screen.onAllNodes(empty, useUnmergedTree = true).assertCountEquals(0)
    }

    /**
     * Neyi: hatanın görünmesi ve odağın ilk hatalı alana gitmesi. Niçin: ekranı görmeyen kullanıcı
     * formun neden gitmediğini böyle öğrenir. Nasıl: boş form gönderilir, alan düzeltilir.
     * What: the error shows and the focus goes to the first wrong field. Why: this is how a user who
     * does not see the screen learns why the form was not sent. How: the empty form is sent and the
     * field is corrected.
     */
    @Test
    fun aWrongFieldTakesTheFocusAndTellsItsError() {
        show()
        screen.onNodeWithText("İleri").performScrollTo().performClick()
        val name = box("Ad").assertIsFocused()
        assertTrue(name.error()!!.isNotBlank())
        assertEquals(0, form.step)

        name.performTextReplacement("Ada Yılmaz")
        assertNull(name.error())
    }

    /**
     * Neyi: sunucunun bulduğu hatanın doğru alanda, kullanıcının dilinde söylenmesi. Niçin: yalnız
     * bildirim çıkarsa kullanıcı neyi düzelteceğini bilmez. Nasıl: bir müşterinin adı başka
     * birininkiyle değiştirilip kaydedilir, sonra düzeltilir.
     * What: an error found by the server is told at the right field in the language of the user. Why:
     * with only a notice the user does not know what to correct. How: the name of a customer is
     * replaced with that of another one and saved, then corrected.
     */
    @Test
    fun anErrorOfTheServerIsToldAtItsField() {
        val table = customerTable(turkish)
        val records = table.state().records
        screen.setContent {
            Turevia(language = turkish) {
                val form = rememberTureviaForm { customerForm(it, table, records[1].id) }
                TureviaFormView(form, onSave = {
                    saveCustomer(table, form.core, records[1].id)?.let(form::receive)
                }) {
                    TureviaFields { TureviaField("name", "Ad soyad") }
                    TureviaSubmit(Turevia.words.save)
                }
            }
        }
        val name = box("Ad soyad")
        name.performTextReplacement(records[0].title)
        screen.onNodeWithText("Kaydet").performClick()
        assertEquals("Bu adla kayıtlı bir müşteri var.", name.error())
        name.performTextReplacement("Ada Yılmaz")
        assertNull(name.error())
    }

    /**
     * Neyi: dil değişince hatanın ve yazılanların durumu. Niçin: yazılanlar kaybolmamalıdır. Nasıl:
     * hatası görünen formun dili Arapçaya çevrilir.
     * What: the error and the text after the language changes. Why: what was written must not be
     * lost. How: the language of a form that shows an error is changed to Arabic.
     */
    @Test
    fun theFormFollowsTheLanguageOfTheScreen() {
        var language by mutableStateOf(turkish)
        show(language = { language })
        box("Ad").performTextInput("Ada Yılmaz")
        screen.onNodeWithText("İleri").performScrollTo().performClick()
        val before = form.read { field("email").error }

        language = chooseLanguage("ar")
        screen.waitForIdle()
        val after = form.read { field("email").error }
        assertTrue(after != null && after != before)
        assertEquals("Ada Yılmaz", form.read { field("name").text })
    }

    /**
     * Neyi: aranan listede arama, seçim ve pencerenin kapanması. Niçin: Türkçe harfler telefonun
     * kendi aramasıyla eşleşmez. Nasıl: “istanbul” yazılır, bulunan satıra basılır.
     * What: searching, choosing and closing the window in a searched list. Why: Turkish letters do
     * not match with the phone's own search. How: “istanbul” is typed and the row found is pressed.
     */
    @Test
    fun aCityIsSearchedAndChosen() {
        show()
        screen.onNodeWithText("Şehir").performScrollTo().performClick()
        box("Ara").performTextInput("istanbul")
        screen.onNodeWithText("Ankara").assertDoesNotExist()
        screen.onNodeWithText("İstanbul").performClick()
        screen.waitForIdle()
        assertEquals(listOf("İstanbul"), form.read { field("city").chosen })
        box("Ara").assertDoesNotExist()
    }

    /**
     * Neyi: takvimden gün, ardından saat seçimi. Niçin: iki pencere art arda açılır; gün, saat
     * seçilince kaybolmamalıdır. Nasıl: yazılı tarihin takvimi açılır, başka gün ve saat seçilir.
     * What: choosing a day from the calendar and then a time. Why: two windows open one after the
     * other; the day must not be lost when the time is chosen. How: the calendar of a written date
     * is opened, another day and a time are chosen.
     */
    @Test
    fun aDayAndATimeAreChosenInTurn() {
        show(step = 1)
        form.change { write("meeting", "09.03.2026 14:30") }
        screen.onNodeWithContentDescription("Tarih seç", substring = true).performScrollTo().performClick()
        screen.onNode(hasText("17 Mart 2026", substring = true)).performClick()
        screen.onNodeWithText("Tamam").performClick()
        screen.waitForIdle()
        assertEquals("17.03.2026 14:30", form.read { field("meeting").text })
    }

    /**
     * Neyi: iki liste arasında taşıma ve sıra değiştirme. Niçin: dokunmatik ekranda bu iş yalnız
     * düğmelerle yapılır. Nasıl: iki seçenek işaretlenip taşınır, sonuncusu yukarı alınır.
     * What: moving between two lists and changing the order. Why: on a touch screen this is done
     * only with the buttons. How: two options are ticked and moved, the last one is moved up.
     */
    @Test
    fun optionsMoveBetweenTheListsWithButtons() {
        show(step = 1)
        // Kendi içinde kayan listenin satırı sayfayı kaydırmaz; önce altındaki düğmeye gidilir.
        // A row in a list that scrolls inside itself does not scroll the page; the button below it is
        // reached first.
        val add = screen.onNodeWithContentDescription("Ekle").performScrollTo()
        screen.onNodeWithText("Tasarım").performClick()
        screen.onNodeWithText("Satış").performClick()
        add.performClick()
        assertEquals(listOf("design", "sales"), form.read { field("teams").chosen })

        screen.onNodeWithText("İleri").performScrollTo()
        screen.onNodeWithText("Satış").performClick().assertIsOn()
        screen.onNodeWithContentDescription("Yukarı taşı").performClick()
        assertEquals(listOf("sales", "design"), form.read { field("teams").chosen })
        screen.onNodeWithContentDescription("Kaldır").performScrollTo().performClick()
        assertEquals(listOf("design"), form.read { field("teams").chosen })
    }

    /**
     * Neyi: telefonun dosya penceresinden gelen dosyanın listeye girmesi. Niçin: adı ve boyutu
     * telefondan okunur, kuralı Rust denetler. Nasıl: pencerenin yerine hazır yanıt konur;
     * telefonun kendi eklediği bir resim ve okunamayan bir yer verilir.
     * What: a file from the phone's file window enters the list. Why: its name and size are read
     * from the phone and Rust checks the rule. How: a ready answer is put in place of the window; a
     * picture added to the phone and a place that cannot be read are given.
     */
    @Test
    fun aChosenFileEntersTheListAndGoesToTheApp() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val asked = mutableListOf<List<String>>()
        var answer = emptyList<Uri>()
        val registry = object : ActivityResultRegistry() {
            override fun <I, O> onLaunch(code: Int, contract: ActivityResultContract<I, O>, input: I, options: ActivityOptionsCompat?) {
                asked += (input as Array<*>).map { it.toString() }
                val data = Intent().apply { clipData = clip(answer) }
                dispatchResult(code, android.app.Activity.RESULT_OK, data)
            }
        }
        val owner = object : ActivityResultRegistryOwner {
            override val activityResultRegistry = registry
        }
        show(step = 2, around = { CompositionLocalProvider(LocalActivityResultRegistryOwner provides owner, it) })
        val picture = ContentValues().apply {
            put(MediaStore.Images.Media.DISPLAY_NAME, "turevia-test.png")
            put(MediaStore.Images.Media.MIME_TYPE, "image/png")
        }
        val place = context.contentResolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, picture)!!
        try {
            context.contentResolver.openOutputStream(place)!!.use { it.write(ByteArray(2048)) }
            answer = listOf(Uri.parse("content://${context.packageName}.nothing/1"), place)
            screen.onNodeWithText("Dosya seç").performScrollTo().performClick()
            screen.waitForIdle()
            assertEquals(listOf("application/pdf", "image/png"), asked.single())
            val file = form.read { field("papers").files }.single()
            assertEquals("turevia-test.png", file.name)
            assertEquals(listOf(file.id to place), sent)
        } finally {
            context.contentResolver.delete(place, null, null)
        }
    }

    /**
     * Neyi: listedeki dosyanın durumu, yeniden deneme ve kaldırma. Niçin: gönderme ekranın dışında
     * sürer, ekran onu izlemelidir. Nasıl: dosyanın durumu dışarıdan değiştirilir.
     * What: the state of a file in the list, trying again and removing. Why: sending goes on outside
     * the screen and the screen must follow it. How: the state of the file is changed from outside.
     */
    @Test
    fun aFileShowsHowFarItHasBeenSent() {
        show(step = 2)
        val id = form.change { addFile("papers", "rapor.pdf", 2048) }!!
        form.change { setFile("papers", id, Sending.Going(40)) }
        screen.onNodeWithContentDescription("rapor.pdf, 2 KB, %40").assertExists()
        screen.onNodeWithContentDescription("Yeniden dene: rapor.pdf").assertDoesNotExist()
        form.change { setFile("papers", id, Sending.Failed) }
        screen.onNodeWithContentDescription("Yeniden dene: rapor.pdf").assertExists()
        screen.onNodeWithContentDescription("Kaldır: rapor.pdf").performScrollTo().performClick()
        assertTrue(form.read { field("papers").files }.isEmpty())
    }

    /**
     * Neyi: takılı klavyede Enter ile gönderme, kayıt sürerken kilit. Niçin: iki kez gönderilen form
     * iki kayıt açar. Nasıl: son adımda Enter'a basılır, düğmeye yeniden basılır.
     * What: sending with Enter on an attached keyboard and the lock while saving. Why: a form sent
     * twice opens two records. How: Enter is pressed on the last step and the button is pressed again.
     */
    @Test
    fun enterSendsOnceAndTheFormIsLockedWhileSaving() {
        show(step = 2)
        form.change { tick("terms", true) }
        box("Kartınızın rengi").performScrollTo().performTextInput("#1a2b3c")
        InstrumentationRegistry.getInstrumentation().sendKeyDownUpSync(KeyEvent.KEYCODE_ENTER)
        screen.waitForIdle()
        assertEquals(1, saves)
        screen.onNodeWithText("Kaydet").performScrollTo().assertIsNotEnabled().performClick()
        assertEquals(1, saves)
        form.finish(true)
        assertTrue(!form.isSending && !form.isChanged)
    }

    /**
     * Neyi: alanların genişliğe göre dizilişi. Niçin: dar telefonda tek, tablette yan yana durur.
     * Nasıl: aynı alanlar, ekran yoğunluğu küçültülerek iki genişlikte ölçülür.
     * What: how the fields are placed by the width. Why: on a narrow phone there is one column, on a
     * tablet they stand side by side. How: the same fields are measured at two widths by lowering
     * the density of the screen.
     */
    @Test
    fun fieldsTakeAsManyColumnsAsFit() {
        var width by mutableStateOf(320.dp)
        val names = listOf("Bir", "İki")
        screen.setContent {
            CompositionLocalProvider(LocalDensity provides Density(1f)) {
                Turevia(language = turkish) {
                    TureviaFields(Modifier.width(width)) {
                        for (name in names) TureviaCheckbox(TureviaNaming(name), false) {}
                    }
                }
            }
        }
        fun tops() = names.map { screen.onNodeWithText(it).getUnclippedBoundsInRoot().top }
        assertTrue(tops()[0] < tops()[1])
        width = 600.dp
        assertEquals(tops()[0], tops()[1])
    }

    /**
     * Neyi: yarım kalan formun saklanması, sorulması ve kaydedilince silinmesi. Niçin: uygulama
     * kapanınca yazılan kaybolmamalı, parola da telefonda kalmamalıdır. Nasıl: bellekteki bir
     * saklama yeriyle form doldurulur, aynı yerle ikinci bir form açılıp sürdürülür.
     * What: an unfinished form is kept, asked about and deleted once saved. Why: what was typed must
     * not be lost when the app closes, and the password must not stay on the phone. How: a form is
     * filled with a store in memory, and a second form is opened with the same store and continued.
     */
    @Test
    fun anUnfinishedFormIsAskedAboutAtTheNextStart() {
        val records = mutableMapOf<String, String>()
        val store = object : TureviaStore {
            override fun read(name: String) = records[name]
            override fun write(name: String, text: String?) {
                if (text == null) records.remove(name) else records[name] = text
            }
            override fun names() = records.keys.toList()
        }
        TureviaForm(sampleForm(turkish), "job", store).change {
            write("name", "Ada")
            write("password", PASSWORD)
        }
        assertTrue("Ada" in records.values.single() && PASSWORD !in records.values.single())

        val again = TureviaForm(sampleForm(turkish), "job", store)
        screen.setContent { Turevia(language = turkish) { TureviaFormView(again, onSave = {}) {} } }
        screen.onNodeWithText("Sürdür").performClick()
        assertEquals("Ada", again.core.field("name").text)
        screen.onNodeWithText("Sürdür").assertDoesNotExist()
        store.removeDrafts()
        assertTrue(records.isEmpty())
    }

    private fun clip(places: List<Uri>) = android.content.ClipData.newRawUri("", places.first()).apply {
        places.drop(1).forEach { addItem(android.content.ClipData.Item(it)) }
    }

    private companion object {
        const val PASSWORD = "gizli-parola"
    }
}
