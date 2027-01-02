package io.github.atifdag.turevia.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.github.atifdag.turevia.CodeWay
import io.github.atifdag.turevia.TureviaAuthenticatorSetup
import io.github.atifdag.turevia.TureviaCodeCard
import io.github.atifdag.turevia.TureviaDevices
import io.github.atifdag.turevia.TureviaForm
import io.github.atifdag.turevia.TureviaInvitationCard
import io.github.atifdag.turevia.TureviaNewPasswordCard
import io.github.atifdag.turevia.TureviaSize
import io.github.atifdag.turevia.TureviaTenantChoice
import io.github.atifdag.turevia.codeForm
import io.github.atifdag.turevia.invitationForm
import io.github.atifdag.turevia.newPasswordForm
import io.github.atifdag.turevia.rememberTureviaForm

/**
 * Girişin sonraki adımlarının kartları. Hiçbiri sunucuya gitmez; cihazlar yalnız ekrandan kalkar.
 * The cards of the later steps of signing in. None of them goes to a server; the devices only leave the screen.
 */
@Composable
internal fun Steps(texts: GalleryTexts) {
    val say = say()
    val saved = { form: TureviaForm ->
        form.finish(true)
        say(texts.noticeSaved)
    }
    var sessions by remember { mutableStateOf(sampleSessions()) }
    var sent by rememberSaveable { mutableStateOf(false) }
    val code = rememberTureviaForm(::codeForm)
    val setUp = rememberTureviaForm(::codeForm)
    val password = rememberTureviaForm(::newPasswordForm)
    val invitation = rememberTureviaForm { invitationForm(it, false) }
    val setup = remember { sampleSetup() }
    Column(verticalArrangement = Arrangement.spacedBy(TureviaSize.gap * 3)) {
        TureviaDevices(sessions, { id -> sessions = sessions.filter { it.id != id } }) {
            sessions = sessions.filter { it.isOwn }
        }
        TureviaCodeCard(code, CodeWay.entries, { sent = true }, sent = sent) { saved(code) }
        TureviaAuthenticatorSetup(setUp, setup.link, setup.key) { saved(setUp) }
        TureviaTenantChoice(remember { sampleTenants() }) { say(texts.noticeSaved) }
        TureviaNewPasswordCard(password, {}) { saved(password) }
        TureviaInvitationCard(invitation, "ada@example.com", tenant = "North Ltd.") { saved(invitation) }
    }
}
