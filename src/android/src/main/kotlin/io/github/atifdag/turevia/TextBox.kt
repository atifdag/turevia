package io.github.atifdag.turevia

import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.autofill.ContentType
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentType
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDirection

/**
 * Tek satırlık yazı kutusu.
 * Text box with a single line.
 *
 * @param keyboard açılan ekran klavyesi.
 * The on-screen keyboard that opens.
 * @param number sayı kutusu mu? Sayı sona yaslanır.
 * Is it a number box? The number leans to the end.
 * @param sign paranın birimi; kutunun başında yazar.
 * The unit of money; it is written at the start of the box.
 * @param unit ölçü birimi; yazının yanında durur.
 * The unit of measure; it stands next to the text.
 * @param autofill telefonda kayıtlı bilgiden neyin önerileceği.
 * What is suggested from the information stored on the phone.
 * @param onSubmit takılı klavyede Enter'a basılınca çalışır.
 * Runs when Enter is pressed on an attached keyboard.
 */
@Composable
fun TureviaTextBox(
    naming: TureviaNaming,
    value: TextFieldValue,
    onEdit: (TextFieldValue) -> Unit,
    modifier: Modifier = Modifier,
    keyboard: FieldKeyboard = FieldKeyboard.TEXT,
    leftToRight: Boolean = keyboard == FieldKeyboard.EMAIL || keyboard == FieldKeyboard.PHONE,
    number: Boolean = false,
    sign: String? = null,
    unit: String? = null,
    autofill: ContentType? = null,
    onSubmit: (() -> Unit)? = null,
) = EntryBox(
    naming,
    value,
    onEdit,
    modifier.filledWith(autofill),
    keyboardOf(keyboard),
    style = boxText(leftToRight || number, number),
    prefix = sign?.let { { Text(it, color = Turevia.colors.muted) } },
    suffix = unit?.let { { Text(it, color = Turevia.colors.muted) } },
    onSubmit = onSubmit,
)

/**
 * Parola kutusu; yanındaki düğme yazılanı gösterir ve gizler.
 * Password box; the button next to it shows and hides what was typed.
 */
@Composable
fun TureviaPasswordBox(
    naming: TureviaNaming,
    value: TextFieldValue,
    onEdit: (TextFieldValue) -> Unit,
    modifier: Modifier = Modifier,
    autofill: ContentType? = ContentType.Password,
    onSubmit: (() -> Unit)? = null,
) {
    val words = Turevia.words
    var shown by remember { mutableStateOf(false) }
    EntryBox(
        naming,
        value,
        onEdit,
        modifier.filledWith(autofill),
        KeyboardOptions(autoCorrectEnabled = false, keyboardType = KeyboardType.Password, imeAction = ImeAction.Next),
        style = boxText(leftToRight = true),
        trailing = {
            val icon = if (shown) TureviaIcon.Hide else TureviaIcon.Show
            TureviaIconButton(icon, if (shown) words.hidePassword else words.showPassword) { shown = !shown }
        },
        look = if (shown) VisualTransformation.None else PasswordVisualTransformation(),
        onSubmit = onSubmit,
    )
}

/**
 * Çok satırlı yazı kutusu. Yazdıkça büyür, sonra kendi içinde kayar.
 * Text box with several lines. It grows while typing, then scrolls inside itself.
 */
@Composable
fun TureviaLongText(
    naming: TureviaNaming,
    value: TextFieldValue,
    onEdit: (TextFieldValue) -> Unit,
    modifier: Modifier = Modifier,
) {
    val focus = LocalFocusManager.current
    EntryBox(
        naming,
        value,
        onEdit,
        // Takılı klavyede Tab yazıya girmez, öteki kutulardaki gibi odağı ilerletir.
        // On an attached keyboard Tab does not go into the text; it moves the focus as in the other
        // boxes.
        modifier.onPreviewKeyEvent {
            val tab = it.key == Key.Tab
            if (tab && it.type == KeyEventType.KeyDown) {
                focus.moveFocus(if (it.isShiftPressed) FocusDirection.Previous else FocusDirection.Next)
            }
            tab
        },
        KeyboardOptions(KeyboardCapitalization.Sentences),
        lines = 3..8,
    )
}

/**
 * Basınca bir pencere açan kutu; içine yazı yazılmaz.
 * A box that opens a window when pressed; no text is typed into it.
 */
@Composable
internal fun PickBox(
    naming: TureviaNaming,
    text: String,
    icon: TureviaIcon,
    modifier: Modifier = Modifier,
    open: () -> Unit,
) {
    val source = remember { MutableInteractionSource() }
    val now by rememberUpdatedState { if (!naming.locked) open() }
    LaunchedEffect(source) {
        source.interactions.collect { if (it is PressInteraction.Release) now() }
    }
    EntryBox(
        naming,
        TextFieldValue(text),
        {},
        modifier
            .onPreviewKeyEvent {
                val opens = it.key == Key.Enter || it.key == Key.DirectionDown || it.key == Key.Spacebar
                if (opens && it.type == KeyEventType.KeyDown) now()
                opens
            }
            .semantics {
                role = Role.DropdownList
                onClick {
                    now()
                    true
                }
            },
        KeyboardOptions.Default,
        placeholder = { Text(Turevia.words.choose, color = Turevia.colors.muted) },
        trailing = { TureviaIcon(icon, color = Turevia.colors.muted) },
        readOnly = true,
        source = source,
    )
}

/**
 * Bütün kutuların ortak çizimi.
 * The drawing shared by all the boxes.
 *
 * @param noted altında açıklama veya hatanın yeri dursun mu?
 * Should the place of the explanation or the error be kept below?
 */
@Composable
internal fun EntryBox(
    naming: TureviaNaming,
    value: TextFieldValue,
    onEdit: (TextFieldValue) -> Unit,
    modifier: Modifier,
    keyboard: KeyboardOptions,
    style: TextStyle = LocalTextStyle.current,
    leading: (@Composable () -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
    prefix: (@Composable () -> Unit)? = null,
    suffix: (@Composable () -> Unit)? = null,
    placeholder: (@Composable () -> Unit)? = null,
    look: VisualTransformation = VisualTransformation.None,
    lines: IntRange = 1..1,
    readOnly: Boolean = false,
    noted: Boolean = true,
    source: MutableInteractionSource? = null,
    onSubmit: (() -> Unit)? = null,
) {
    val colors = Turevia.colors
    OutlinedTextField(
        value,
        onEdit,
        modifier.fillMaxWidth().telling(naming).onEnter(onSubmit),
        readOnly = readOnly || naming.locked,
        textStyle = style,
        label = { Text(naming.title) },
        placeholder = placeholder,
        leadingIcon = leading,
        trailingIcon = trailing,
        prefix = prefix,
        suffix = suffix,
        supportingText = if (noted) ({ Note(naming) }) else null,
        isError = naming.error != null,
        visualTransformation = look,
        keyboardOptions = keyboard,
        singleLine = lines.last == 1,
        minLines = lines.first,
        maxLines = lines.last,
        interactionSource = source,
        shape = RoundedCornerShape(TureviaSize.controlRadius),
        colors = OutlinedTextFieldDefaults.colors(
            focusedContainerColor = colors.field,
            unfocusedContainerColor = colors.field,
            errorContainerColor = colors.field,
        ),
    )
}

private fun Modifier.onEnter(act: (() -> Unit)?) = if (act == null) this else onPreviewKeyEvent {
    val enter = it.key == Key.Enter || it.key == Key.NumPadEnter
    if (enter && it.type == KeyEventType.KeyDown) act()
    enter
}

private fun Modifier.filledWith(type: ContentType?) =
    if (type == null) this else semantics { contentType = type }

/**
 * Soldan sağa yazılan bilgi, sağdan sola dilde de kutunun başladığı yanda durur; sayı sondadır.
 * Information written left to right stands on the side where the box starts in a right-to-left
 * language too; a number stands at the end.
 */
@Composable
internal fun boxText(leftToRight: Boolean, atEnd: Boolean = false): TextStyle {
    val style = LocalTextStyle.current
    val right = Turevia.language.rightToLeft != atEnd
    return style.copy(
        textDirection = if (leftToRight) TextDirection.Ltr else style.textDirection,
        textAlign = if (right) TextAlign.Right else TextAlign.Left,
    )
}

private fun keyboardOf(keyboard: FieldKeyboard) = when (keyboard) {
    FieldKeyboard.TEXT -> KeyboardOptions(KeyboardCapitalization.Sentences, imeAction = ImeAction.Next)
    FieldKeyboard.EMAIL -> plain(KeyboardType.Email)
    FieldKeyboard.PHONE -> plain(KeyboardType.Phone)
    FieldKeyboard.DIGITS -> plain(KeyboardType.Number)
    FieldKeyboard.DECIMAL -> plain(KeyboardType.Decimal)
    FieldKeyboard.CAPITALS -> plain(KeyboardType.Ascii).copy(capitalization = KeyboardCapitalization.Characters)
    FieldKeyboard.CODE -> plain(KeyboardType.Number)
}

/**
 * Telefonun yazılanı düzeltmediği klavye.
 * A keyboard on which the phone does not correct what is typed.
 */
internal fun plain(type: KeyboardType) =
    KeyboardOptions(autoCorrectEnabled = false, keyboardType = type, imeAction = ImeAction.Next)
