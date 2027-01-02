import SwiftUI
import Turevia

/// Müşteriler: aranan, süzülen ve sıralanan liste ile kaydın düzenlendiği pencere.
/// Customers: the list that is searched, filtered and sorted, and the window where a record is
/// edited.
struct Customers: View {
    @Environment(\.turevia) private var turevia
    @State private var table = TureviaTable(name: "customers") { customerTable(language: $0) }
    @State private var editing: Editing?
    @State private var deleting: TableRecord?
    let texts: GalleryTexts

    /// Penceredeki kayıt; kısa adı olmayan yeni müşteridir.
    /// The record in the window; the one without a short name is a new customer.
    struct Editing {
        let id: String?
        let form: TureviaForm
    }

    var body: some View {
        let words = turevia.words
        TureviaFilterBar(table)
        TureviaTableView(
            texts.customers,
            table: table,
            actions: [
                TureviaRowAction(words.edit, icon: .edit) { edit($0) },
                TureviaRowAction(words.delete, icon: .delete, danger: true) { id in
                    deleting = table.state.records.first { $0.id == id }
                },
            ],
            pickable: true,
            onOpen: { edit($0) },
            draw: { value in
                guard value.column == "state" else { return nil }
                return AnyView(TureviaBadge(value.text, active: value.choice == "active"))
            }
        ) {
            TureviaExport { table.core.report(title: texts.customers) }
            TureviaIconButton(.add, label: texts.addCustomer) { edit(nil) }
        }
        .tureviaDialog(
            editing?.id == nil ? texts.addCustomer : texts.editCustomer,
            isPresented: Binding(get: { editing != nil }, set: { if !$0 { editing = nil } })
        ) {
            if let editing { fields(editing) }
        }
        .tureviaConfirmDelete(
            deleting?.title ?? "",
            isPresented: Binding(get: { deleting != nil }, set: { if !$0 { deleting = nil } })
        ) {
            if let id = deleting?.id { table.change { deleteCustomer(table: $0, id: id) } }
            deleting = nil
        }
    }

    private func edit(_ id: String?) {
        let table = table.core
        editing = Editing(id: id, form: TureviaForm { customerForm(language: $0, table: table, id: id) })
    }

    private func fields(_ editing: Editing) -> some View {
        TureviaFormView(editing.form, onSave: {
            if let fault = table.change({ saveCustomer(table: $0, form: editing.form.core, id: editing.id) }) {
                // Alanın hatası kutunun altına yazılır.
                // The error of the field is written below the box.
                _ = editing.form.receive(fault)
            } else {
                editing.form.finish(true)
                self.editing = nil
            }
        }) {
            TureviaFields {
                ForEach(customerFields(language: turevia.language), id: \.name) { field in
                    TureviaField(
                        field.name,
                        label: field.label,
                        options: named(field.options),
                        widget: field.name == "active" ? .switch : .auto
                    )
                }
            }
            TureviaSubmit(turevia.words.save)
        }
    }
}

/// Kayıtlarını sunucudan isteyen büyük liste.
/// The large list that asks a server for its records.
struct LargeList: View {
    @State private var table = TureviaTable { largeTable(language: $0) }
    let texts: GalleryTexts

    var body: some View {
        TureviaFilterBar(table)
        TureviaTableView(
            texts.largeList, table: table, pickable: true,
            tools: { TureviaExport(texts.largeList, table: table) }
        )
    }
}
