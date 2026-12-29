package io.github.atifdag.turevia

import android.content.res.AssetManager
import android.content.res.Configuration
import android.view.ContextThemeWrapper
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ProvideTextStyle
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.intl.LocaleList
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.core.view.WindowCompat
import java.util.Locale

private const val OUTSIDE = "Parçalar Turevia { } içinde kullanılır."
private val LocalColors = staticCompositionLocalOf<TureviaColors> { error(OUTSIDE) }
private val LocalSeries = staticCompositionLocalOf<List<Color>> { error(OUTSIDE) }
private val LocalLanguage = staticCompositionLocalOf<Language> { error(OUTSIDE) }
private val LocalWords = staticCompositionLocalOf<Words> { error(OUTSIDE) }
private val LocalNotices = staticCompositionLocalOf<TureviaNotices> { error(OUTSIDE) }

/**
 * Ekranın o anda kullandığı renkler, dil ve hazır sözler.
 * The colors, language and ready words the screen is using at the moment.
 */
object Turevia {
    val colors: TureviaColors
        @Composable @ReadOnlyComposable get() = LocalColors.current

    /**
     * Grafikteki serilerin renkleri, sırasıyla. Bütün temalarda aynıdır.
     * The colors of the series in a chart, in order. They are the same in all themes.
     */
    val series: List<Color>
        @Composable @ReadOnlyComposable get() = LocalSeries.current

    val language: Language
        @Composable @ReadOnlyComposable get() = LocalLanguage.current

    /**
     * “Kaydet” ve “Vazgeç” gibi ortak sözler, ekranın dilinde.
     * Common words such as “Save” and “Cancel”, in the language of the screen.
     */
    val words: Words
        @Composable @ReadOnlyComposable get() = LocalWords.current

    /**
     * Biten işi ve hatayı ekranın altında gösterir.
     * Shows finished work and errors at the bottom of the screen.
     */
    val notices: TureviaNotices
        @Composable @ReadOnlyComposable get() = LocalNotices.current
}

/**
 * Uygulamanın kökü: temayı, görünümü ve dili içindeki bütün parçalara verir, zemini boyar.
 * The root of the app: gives the theme, look and language to every part inside and paints the
 * ground.
 *
 * Tema verilmezse ilk tema, görünüm verilmezse telefonun açık veya koyu seçimi, dil verilmezse
 * telefonun dili kullanılır. Material parçaları da aynı renkleri ve yazı tipini alır.
 * Without a theme the first theme is used, without a look the phone's light or dark choice, and
 * without a language the phone's language. Material parts get the same colors and font too.
 */
@Composable
fun Turevia(
    theme: TureviaTheme = TureviaTheme.entries.first(),
    look: TureviaLook = TureviaLook.System,
    language: Language? = null,
    modifier: Modifier = Modifier.fillMaxSize(),
    content: @Composable () -> Unit,
) {
    val dark = when (look) {
        TureviaLook.System -> isSystemInDarkTheme()
        TureviaLook.Light -> false
        TureviaLook.Dark -> true
    }
    val colors = if (dark) theme.dark else theme.light
    val phone = LocalConfiguration.current.locales.toLanguageTags()
    val chosen = language ?: remember(phone) { chooseLanguage(phone) }
    val words = remember(chosen) { Words(readyWords(chosen)) }
    val notices = retain { TureviaNotices() }
    val assets = LocalContext.current.assets
    val font = remember(theme, assets) { fontOf(theme, assets) }
    val text = remember(font, chosen) { textStyle(font, chosen) }

    BarIcons(dark)
    InLanguage(chosen) {
        CompositionLocalProvider(
            LocalColors provides colors,
            LocalSeries provides if (dark) seriesDark else seriesLight,
            LocalLanguage provides chosen,
            LocalWords provides words,
            LocalNotices provides notices,
            LocalContentColor provides colors.text,
        ) {
            MaterialTheme(materialColors(colors, dark), shapes = shapes, typography = typography(text)) {
                ProvideTextStyle(MaterialTheme.typography.bodyMedium) {
                    Box(modifier.background(colors.background)) {
                        content()
                        NoticeCorner(notices)
                    }
                }
            }
        }
    }
}

/**
 * Yönü ve Android'in kendi yazılarını seçilen dile getirir. Kendi penceresinde açılan parçada
 * yeniden kullanılır, çünkü pencere telefonun ayarıyla başlar.
 * Brings the direction and Android's own texts to the chosen language. It is used again in a part
 * that opens in its own window, because a window starts with the phone's settings.
 */
@Composable
internal fun InLanguage(language: Language, content: @Composable () -> Unit) {
    val context = LocalContext.current
    val phone = LocalConfiguration.current
    val settings = remember(phone, language) {
        Configuration(phone).apply { setLocale(Locale.forLanguageTag(language.phoneId)) }
    }
    val own = remember(context, settings) {
        ContextThemeWrapper(context, 0).apply { applyOverrideConfiguration(settings) }
    }
    val density = LocalDensity.current
    CompositionLocalProvider(
        LocalContext provides own,
        LocalConfiguration provides settings,
        LocalLayoutDirection provides if (language.rightToLeft) LayoutDirection.Rtl else LayoutDirection.Ltr,
        // Yazı olağan boyutun altına inmez.
        // Text never gets smaller than its normal size.
        LocalDensity provides if (density.fontScale < 1f) Density(density.density, 1f) else density,
        content = content,
    )
}

/**
 * Saat ve pil gibi simgeler, uygulamanın seçtiği görünümde de okunur kalır.
 * Icons such as the clock and the battery stay readable in the look the app has chosen too.
 */
@Composable
private fun BarIcons(dark: Boolean) {
    val window = LocalActivity.current?.window ?: return
    val view = LocalView.current
    SideEffect {
        WindowCompat.getInsetsController(window, view).apply {
            isAppearanceLightStatusBars = !dark
            isAppearanceLightNavigationBars = !dark
        }
    }
}

/**
 * Yazı tipinin dosyaları `assets/fonts` klasöründedir: `Turevia Sans`, `TureviaSans-Regular.ttf`.
 * The font files are in the `assets/fonts` folder: `Turevia Sans`, `TureviaSans-Regular.ttf`.
 */
private fun fontOf(theme: TureviaTheme, assets: AssetManager): FontFamily {
    val name = theme.font?.replace(" ", "") ?: return FontFamily.Default
    return FontFamily(
        Font("fonts/$name-Regular.ttf", assets, FontWeight.Normal),
        Font("fonts/$name-SemiBold.ttf", assets, FontWeight.SemiBold),
    )
}

/**
 * Her yazı kendi yönünde okunur ama ekranın başladığı yana yaslanır.
 * Every text reads in its own direction but leans on the side where the screen starts.
 */
private fun textStyle(font: FontFamily, language: Language) = TextStyle(
    fontFamily = font,
    fontWeight = FontWeight.Normal,
    lineHeight = 1.5.em,
    localeList = LocaleList(language.id),
    textDirection = if (language.rightToLeft) TextDirection.ContentOrRtl else TextDirection.ContentOrLtr,
    textAlign = if (language.rightToLeft) TextAlign.Right else TextAlign.Left,
)

private fun typography(text: TextStyle): Typography {
    fun style(size: Dp, weight: FontWeight = FontWeight.Normal) =
        text.copy(fontSize = size.value.sp, fontWeight = weight)
    val title = style(TureviaSize.title, FontWeight.SemiBold)
    val strong = style(TureviaSize.textSize, FontWeight.SemiBold)
    val usual = style(TureviaSize.textSize)
    val small = style(TureviaSize.smallText)
    return Typography(
        displayLarge = title,
        displayMedium = title,
        displaySmall = title,
        headlineLarge = title,
        headlineMedium = title,
        headlineSmall = title,
        titleLarge = title,
        titleMedium = strong,
        titleSmall = strong,
        bodyLarge = usual,
        bodyMedium = usual,
        bodySmall = small,
        labelLarge = strong,
        labelMedium = small,
        labelSmall = small,
    )
}

private val shapes = Shapes(
    extraSmall = RoundedCornerShape(TureviaSize.smallRadius),
    small = RoundedCornerShape(TureviaSize.controlRadius),
    medium = RoundedCornerShape(TureviaSize.panelRadius),
    large = RoundedCornerShape(TureviaSize.panelRadius),
    extraLarge = RoundedCornerShape(TureviaSize.panelRadius),
)

private fun materialColors(colors: TureviaColors, dark: Boolean) =
    (if (dark) darkColorScheme() else lightColorScheme()).copy(
        primary = colors.accent,
        onPrimary = colors.onAccent,
        primaryContainer = colors.selected,
        onPrimaryContainer = colors.text,
        secondary = colors.accent,
        onSecondary = colors.onAccent,
        secondaryContainer = colors.selected,
        onSecondaryContainer = colors.text,
        tertiary = colors.info,
        onTertiary = colors.background,
        tertiaryContainer = colors.selected,
        onTertiaryContainer = colors.text,
        error = colors.danger,
        onError = colors.onDanger,
        background = colors.background,
        onBackground = colors.text,
        surface = colors.surface,
        onSurface = colors.text,
        surfaceVariant = colors.field,
        onSurfaceVariant = colors.muted,
        surfaceTint = colors.surface,
        surfaceBright = colors.surface,
        surfaceDim = colors.background,
        surfaceContainerLowest = colors.surface,
        surfaceContainerLow = colors.surface,
        surfaceContainer = colors.surface,
        surfaceContainerHigh = colors.surface,
        surfaceContainerHighest = colors.field,
        inverseSurface = colors.text,
        inverseOnSurface = colors.background,
        outline = colors.control,
        outlineVariant = colors.line,
    )

/**
 * Rengi `share` kadar ötekine yaklaştırır.
 * Moves the color towards the other one by `share`.
 */
internal fun Color.mix(other: Color, share: Float) = Color(
    red + (other.red - red) * share,
    green + (other.green - green) * share,
    blue + (other.blue - blue) * share,
)
