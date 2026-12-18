package de.waterme

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Typeface
import android.graphics.pdf.PdfDocument
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import android.text.TextUtils
import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.qrcode.QRCodeWriter
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.text.DateFormat
import java.util.Date
import java.util.Locale

/** Printable plant labels: name + care notes, or QR code opening the plant. */
enum class LabelExportMode { Text, Qr }

private data class LabelPlant(
    val id: String,
    val name: String,
    val careNotes: String,
)

private suspend fun loadLabelPlants(repo: WaterMeRepository, locale: Locale): List<LabelPlant> {
    val array = withContext(Dispatchers.IO) { repo.plants() }
    return (0 until array.length())
        .mapNotNull { array.optJSONObject(it) }
        .map { plant ->
            LabelPlant(
                id = plant.optString("id"),
                name = plant.optString("name").ifBlank { "?" },
                careNotes = plant.optString("care_notes").trim(),
            )
        }
        .sortedBy { it.name.lowercase(locale) }
}

/** Deep link scanned from a QR label to open a plant's detail view in the app. */
fun plantDetailLink(plantId: String): String = "de.waterme://plant/$plantId"

private fun qrBitmap(payload: String, size: Int = 512): Bitmap {
    val hints = mapOf(
        EncodeHintType.MARGIN to 1,
        EncodeHintType.ERROR_CORRECTION to ErrorCorrectionLevel.M,
    )
    val matrix = QRCodeWriter().encode(
        payload,
        BarcodeFormat.QR_CODE,
        size,
        size,
        hints,
    )
    val pixels = IntArray(size * size)
    for (y in 0 until size) {
        for (x in 0 until size) {
            pixels[y * size + x] = if (matrix[x, y]) Color.BLACK else Color.WHITE
        }
    }
    return Bitmap.createBitmap(pixels, size, size, Bitmap.Config.ARGB_8888)
}

private fun labelTextPaint(size: Float, color: Int, bold: Boolean = false): TextPaint =
    TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
        textSize = size
        this.color = color
        typeface = Typeface.create(
            Typeface.SANS_SERIF,
            if (bold) Typeface.BOLD else Typeface.NORMAL,
        )
        isSubpixelText = true
    }

private fun labelLayout(
    text: CharSequence,
    paint: TextPaint,
    width: Int,
    maxLines: Int,
    align: Layout.Alignment = Layout.Alignment.ALIGN_NORMAL,
): StaticLayout {
    val builder = StaticLayout.Builder.obtain(text, 0, text.length, paint, width)
        .setAlignment(align)
        .setIncludePad(false)
        .setLineSpacing(0f, 1.08f)
    if (maxLines != Int.MAX_VALUE) {
        builder.setMaxLines(maxLines).setEllipsize(TextUtils.TruncateAt.END)
    }
    return builder.build()
}

private fun drawLabelLayout(canvas: Canvas, layout: StaticLayout, x: Float, y: Float) {
    canvas.save()
    canvas.translate(x, y)
    layout.draw(canvas)
    canvas.restore()
}

private const val LABEL_PAGE_WIDTH = 595
private const val LABEL_PAGE_HEIGHT = 842
private const val LABEL_MARGIN = 30f
private const val LABEL_HEADER = 54f
private const val LABEL_FOOTER_TOP = LABEL_PAGE_HEIGHT - 26f
private const val LABEL_COLS = 2
private const val LABEL_ROWS = 4
private const val LABEL_GAP = 10f

private val LABEL_PRIMARY = Color.rgb(0x2E, 0x7D, 0x32)
private val LABEL_PRIMARY_DARK = Color.rgb(0x1B, 0x5E, 0x20)
private val LABEL_BG = Color.rgb(0xF5, 0xFA, 0xF2)
private val LABEL_CARD = Color.WHITE
private val LABEL_OUTLINE = Color.rgb(0xC2, 0xCD, 0xBE)
private val LABEL_TEXT = Color.rgb(0x1A, 0x1C, 0x19)
private val LABEL_MUTED = Color.rgb(0x42, 0x49, 0x40)
private val LABEL_QR_HINT = Color.rgb(0x5B, 0x66, 0x59)

/**
 * Build a print-ready A4 PDF with 8 labels per page (2 x 4). Text labels show
 * name and care notes; QR labels draw a scannable code whose `de.waterme://`
 * link opens the plant's detail dialog in the app.
 */
suspend fun buildPlantLabelsPdf(
    context: Context,
    repo: WaterMeRepository,
    mode: LabelExportMode,
): ByteArray = withContext(Dispatchers.IO) {
    val locale = context.resources.configuration.locales[0]
    val plants = loadLabelPlants(repo, locale)
    val today = DateFormat.getDateInstance(DateFormat.MEDIUM, locale).format(Date())
    val title = context.getString(
        if (mode == LabelExportMode.Qr) R.string.labels_pdf_qr_title
        else R.string.labels_pdf_title
    )
    val generated = context.getString(R.string.labels_pdf_generated, today)
    val emptyText = context.getString(R.string.sitter_no_plants)
    val qrHint = context.getString(R.string.labels_qr_hint)
    renderLabelsPdf(title, generated, emptyText, qrHint, plants, mode)
}

private fun renderLabelsPdf(
    title: String,
    generated: String,
    emptyText: String,
    qrHint: String,
    plants: List<LabelPlant>,
    mode: LabelExportMode,
): ByteArray {
    val document = PdfDocument()
    val fill = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    val stroke = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = 1f
    }
    val titlePaint = labelTextPaint(17f, Color.WHITE, bold = true)
    val subPaint = labelTextPaint(9f, Color.rgb(0xC8, 0xE6, 0xC9))
    val namePaint = labelTextPaint(11.5f, LABEL_TEXT, bold = true)
    val notesPaint = labelTextPaint(8.5f, LABEL_MUTED)
    val hintPaint = labelTextPaint(6.8f, LABEL_QR_HINT)
    val footerPaint = labelTextPaint(8f, LABEL_MUTED)

    val contentWidth = LABEL_PAGE_WIDTH - 2f * LABEL_MARGIN
    val labelWidth = (contentWidth - LABEL_GAP * (LABEL_COLS - 1)) / LABEL_COLS
    val gridTop = LABEL_HEADER + 10f
    val gridBottom = LABEL_PAGE_HEIGHT - LABEL_MARGIN
    val labelHeight = (gridBottom - gridTop - LABEL_GAP * (LABEL_ROWS - 1)) / LABEL_ROWS
    val perPage = LABEL_COLS * LABEL_ROWS
    val padding = 11f
    val innerWidth = (labelWidth - 2f * padding).toInt().coerceAtLeast(60)

    var pageNumber = 0
    var currentPage: PdfDocument.Page? = null

    fun drawChrome(canvas: Canvas, pageNo: Int) {
        canvas.drawColor(LABEL_BG)
        fill.color = LABEL_PRIMARY
        canvas.drawRect(0f, 0f, LABEL_PAGE_WIDTH.toFloat(), LABEL_HEADER, fill)
        fill.color = LABEL_PRIMARY_DARK
        canvas.drawRect(0f, LABEL_HEADER - 4f, LABEL_PAGE_WIDTH.toFloat(), LABEL_HEADER, fill)
        drawLabelLayout(
            canvas,
            labelLayout(title, titlePaint, (contentWidth - 10f).toInt(), maxLines = 1),
            LABEL_MARGIN,
            12f,
        )
        drawLabelLayout(
            canvas,
            labelLayout(generated, subPaint, (contentWidth - 10f).toInt(), maxLines = 1),
            LABEL_MARGIN,
            35f,
        )
        stroke.color = LABEL_OUTLINE
        canvas.drawLine(LABEL_MARGIN, LABEL_FOOTER_TOP, LABEL_PAGE_WIDTH - LABEL_MARGIN, LABEL_FOOTER_TOP, stroke)
        drawLabelLayout(canvas, labelLayout("Water Me", footerPaint, 140, 1), LABEL_MARGIN, LABEL_FOOTER_TOP + 6f)
        val pagePaint = labelTextPaint(8f, LABEL_MUTED).apply { textAlign = Paint.Align.RIGHT }
        canvas.drawText(pageNo.toString(), LABEL_PAGE_WIDTH - LABEL_MARGIN, LABEL_FOOTER_TOP + 15f, pagePaint)
    }

    fun newPage(): Canvas {
        currentPage?.let { document.finishPage(it) }
        pageNumber++
        val page = document.startPage(
            PdfDocument.PageInfo.Builder(LABEL_PAGE_WIDTH, LABEL_PAGE_HEIGHT, pageNumber).create()
        )
        currentPage = page
        drawChrome(page.canvas, pageNumber)
        return page.canvas
    }

    val bitmaps = ArrayList<Bitmap>()
    var canvas = newPage()
    if (plants.isEmpty()) {
        drawLabelLayout(
            canvas,
            labelLayout(emptyText, notesPaint, (contentWidth - 20f).toInt(), maxLines = 3),
            LABEL_MARGIN + 10f,
            LABEL_HEADER + 30f,
        )
    } else {
        plants.forEachIndexed { index, plant ->
            if (index > 0 && index % perPage == 0) {
                canvas = newPage()
            }
            val slot = index % perPage
            val col = slot % LABEL_COLS
            val row = slot / LABEL_COLS
            val left = LABEL_MARGIN + col * (labelWidth + LABEL_GAP)
            val top = gridTop + row * (labelHeight + LABEL_GAP)
            val rect = RectF(left, top, left + labelWidth, top + labelHeight)
            fill.color = LABEL_CARD
            canvas.drawRoundRect(rect, 8f, 8f, fill)
            stroke.color = LABEL_OUTLINE
            canvas.drawRoundRect(rect, 8f, 8f, stroke)
            fill.color = LABEL_PRIMARY
            canvas.drawRect(left + 8f, top, left + labelWidth - 8f, top + 3f, fill)

            if (mode == LabelExportMode.Qr) {
                val qrSize = 96f
                val qrLeft = left + (labelWidth - qrSize) / 2f
                val qrTop = top + 9f
                val bitmap = qrBitmap(plantDetailLink(plant.id))
                bitmaps.add(bitmap)
                canvas.drawBitmap(
                    bitmap,
                    null,
                    RectF(qrLeft, qrTop, qrLeft + qrSize, qrTop + qrSize),
                    Paint(Paint.FILTER_BITMAP_FLAG),
                )
                val nameLayout = labelLayout(
                    plant.name,
                    namePaint,
                    innerWidth,
                    maxLines = 2,
                    align = Layout.Alignment.ALIGN_CENTER,
                )
                drawLabelLayout(canvas, nameLayout, left + padding, qrTop + qrSize + 3f)
                val hintLayout = labelLayout(
                    qrHint,
                    hintPaint,
                    innerWidth,
                    maxLines = 2,
                    align = Layout.Alignment.ALIGN_CENTER,
                )
                drawLabelLayout(
                    canvas,
                    hintLayout,
                    left + padding,
                    top + labelHeight - padding - hintLayout.height,
                )
            } else {
                val nameLayout = labelLayout(
                    plant.name,
                    namePaint,
                    innerWidth,
                    maxLines = 2,
                )
                drawLabelLayout(canvas, nameLayout, left + padding, top + 12f)
                val notesTop = top + 12f + nameLayout.height + 5f
                val available = (top + labelHeight - padding - notesTop).toInt().coerceAtLeast(16)
                val notesLayout = labelLayout(
                    plant.careNotes,
                    notesPaint,
                    innerWidth,
                    maxLines = (available / 11).coerceAtLeast(1),
                )
                drawLabelLayout(canvas, notesLayout, left + padding, notesTop)
            }
        }
    }
    currentPage?.let { document.finishPage(it) }
    val out = java.io.ByteArrayOutputStream()
    try {
        document.writeTo(out)
    } finally {
        document.close()
        bitmaps.forEach { it.recycle() }
    }
    return out.toByteArray()
}

/** Suggested export filename for the SAF picker. */
fun suggestedLabelsName(mode: LabelExportMode): String {
    val stamp = java.text.SimpleDateFormat("yyyyMMdd", Locale.US).format(Date())
    return if (mode == LabelExportMode.Qr) "water-me-qr-labels-$stamp.pdf"
    else "water-me-labels-$stamp.pdf"
}
