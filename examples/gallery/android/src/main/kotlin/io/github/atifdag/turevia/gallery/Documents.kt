package io.github.atifdag.turevia.gallery

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaDetails
import io.github.atifdag.turevia.TureviaPath
import io.github.atifdag.turevia.TureviaSize
import io.github.atifdag.turevia.TureviaTreeView
import io.github.atifdag.turevia.rememberTureviaTree
import kotlinx.coroutines.delay

/**
 * Belgelerin ağacı ve seçilen belgenin yeri. Yedeklerin yüklenmesi taklittir.
 * The tree of documents and the place of the chosen one. Loading the backups is imitated.
 */
@Composable
internal fun Documents(texts: GalleryTexts) = Column(verticalArrangement = Arrangement.spacedBy(TureviaSize.gap)) {
    val language = Turevia.language
    val tree = rememberTureviaTree(::documentTree)
    var asked by rememberSaveable { mutableStateOf(false) }
    var loaded by rememberSaveable { mutableStateOf(false) }
    LaunchedEffect(asked) {
        if (!asked || loaded) return@LaunchedEffect
        delay(800)
        loaded = true
    }
    LaunchedEffect(language, loaded) { tree.change { fillDocuments(this, language, loaded) } }
    TureviaPath(tree)
    TureviaTreeView(texts.documents, tree) { asked = true }
    val chosen = tree.lines.firstOrNull { it.chosen }
    TureviaDetails(listOf(texts.fileName to chosen?.label.orEmpty()))
}
