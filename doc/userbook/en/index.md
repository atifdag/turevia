# Turevia user guide

[Türkçe](../tr/index.md) | English | [العربية](../ar/index.md)

- [Starting from scratch](start.md): build a web page, a desktop app and a phone app from an empty folder, command by command
- [Language, numbers and dates](locale.md): write numbers and dates in the user's language, search in every language
- [Appearance](appearance.md): themes, icons and the typeface
- [Web components](web.md): use buttons, choices, tooltips and layout components with Leptos
- [Desktop components](desktop.md): use the same components on Windows, macOS and Linux with Iced
- [Android components](android.md): use the same components on phones with Jetpack Compose
- [iPhone components](ios.md): use the same components on iPhone with SwiftUI
- [Validation](validation.md): read and correct what users type, and show error messages
- [Form](form.md): managing fields, errors, submitting and steps
- [Data](data.md): searching, filtering, sorting and showing records in a table and in charts
- [Preferences and drafts](store.md): carrying the language, theme, layouts and an unfinished form to the next start
- [Application frame](shell.md): navigation menu, menus, command search, panels, sign in and splash screens
- [Ready screens](screens.md): the task board, calendar, timeline, chat, email, notes and sliding cards
- [Startup settings](config.md): the values the app reads when it starts, secret values and the sample settings file
- [Keeping a log](log.md): writing what the app does with a request number, protecting secret values, choosing where to write
- [Handling errors](faults.md): showing errors with the same kinds in four environments, finding their code in the log, catching unexpected errors, trying again
- [Database](database.md): defining a table, adding, searching and listing records, changing a table in a new version; PostgreSQL, SQL Server and SQLite
- [Keeping tenants apart](tenants.md): not showing a record of one organization to another, shared tables or separate databases, finding the tenant from the address, an app with a single tenant
- [Record of changes](audit.md): writing who changed what from what to what together with the change, the app's own events, finding an entry that was tampered with
- [Settings](settings.md): rules that change while the app runs, the values of the tenant and the system, limits, a form that comes from the definitions by itself
- [Encrypted fields and personal data](privacy.md): encrypted columns, the key and changing it, secret settings, giving and erasing the data of a person, consent
- [Accounts and signing in](account.md): signing in with a password or an external service, the second step, invitations, open sessions, the sign-in rules of an organization, the sign-in screens in four environments
- [Connecting the table and the form to a server](records.md): a list that comes page by page, a form checked on the server, recognizing a repeated request, Axum
- [Testing the app](testing.md): made-up data, a temporary database, a clock moved by hand, a fake mailbox, opening a screen in memory
