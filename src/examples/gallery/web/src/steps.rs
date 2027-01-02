//! Girişin sonraki adımlarının kartları. Hiçbiri sunucuya gitmez; cihazlar yalnız ekrandan kalkar.
//! The cards of the later steps of signing in. None of them goes to a server; the devices only leave the screen.

use gallery_common::{GalleryTexts, SETUP_KEY, devices, setup_link, tenants};
use leptos::prelude::*;
use turevia::screens::{CodeWay, SignedDevice};
use turevia::web::{
    Accepted, AuthenticatorSetup, CodeForm, DeviceList, InvitationForm, NewPasswordForm, Notice,
    TenantChoice, use_locale, use_notices,
};

#[component]
pub fn EntrySteps() -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let all = RwSignal::new(devices());
    let sent = RwSignal::new(false);
    let done = Callback::new(move |()| {
        let text = GalleryTexts::of(&locale.get_untracked()).notice_saved;
        notices.show(Notice::success(text));
    });
    let close = move |id: String| all.update(|all| all.retain(|one| one.id != id));
    let others = move || all.update(|all: &mut Vec<SignedDevice>| all.retain(|one| one.is_own));
    view! {
        <DeviceList devices=all on_close=close on_close_others=others />
        <div style="display: flex; flex-wrap: wrap; align-items: start; gap: 1.5rem; margin-block-start: 1.5rem">
            <CodeForm
                ways=vec![CodeWay::App, CodeWay::Sms, CodeWay::Email]
                on_send=move |_| sent.set(true)
                on_submit=move |_| done.run(())
                sent
            />
            <AuthenticatorSetup
                link=setup_link()
                setup_key=SETUP_KEY
                on_submit=move |_| done.run(())
            />
            <TenantChoice tenants=tenants() on_choose=move |_| done.run(()) />
            <NewPasswordForm on_submit=move |_| done.run(()) sign_in="#" />
            <InvitationForm
                email="ada@example.com"
                tenant="North Ltd.".to_owned()
                on_submit=move |_: Accepted| done.run(())
            />
        </div>
    }
}
