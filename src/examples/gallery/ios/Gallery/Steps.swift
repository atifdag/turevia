import SwiftUI
import Turevia

/// Girişin sonraki adımlarının kartları. Hiçbiri sunucuya gitmez; cihazlar yalnız ekrandan kalkar.
/// The cards of the later steps of signing in. None of them goes to a server; the devices only leave the screen.
struct Steps: View {
    @Environment(\.turevia) private var turevia
    @State private var sessions = sampleSessions()
    @State private var code = TureviaForm { codeForm(language: $0) }
    @State private var setUp = TureviaForm { codeForm(language: $0) }
    @State private var password = TureviaForm { newPasswordForm(language: $0) }
    @State private var invitation = TureviaForm { invitationForm(language: $0, hasAccount: false) }
    @State private var sent = false
    let texts: GalleryTexts

    var body: some View {
        let setup = sampleSetup()
        VStack(alignment: .leading, spacing: TureviaSize.gap * 3) {
            TureviaDevices(sessions) { id in
                sessions.removeAll { $0.id == id }
            } onCloseOthers: {
                sessions.removeAll { !$0.isOwn }
            }
            TureviaCodeCard(code, ways: [.app, .sms, .email], sent: sent) { _ in
                sent = true
            } onSubmit: { _ in
                saved(code)
            }
            TureviaAuthenticatorSetup(setUp, link: setup.link, key: setup.key) { saved(setUp) }
            TureviaTenantChoice(sampleTenants()) { _ in turevia.notices.show(texts.noticeSaved) }
            TureviaNewPasswordCard(password, onSignIn: {}) { saved(password) }
            TureviaInvitationCard(invitation, email: "ada@example.com", tenant: "North Ltd.") { saved(invitation) }
        }
    }

    private func saved(_ form: TureviaForm) {
        form.finish(true)
        turevia.notices.show(texts.noticeSaved)
    }
}
