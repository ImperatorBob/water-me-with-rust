package de.waterme

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Typeface
import android.graphics.pdf.PdfDocument
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import android.text.TextUtils
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.text.DateFormat
import java.time.Instant
import java.time.LocalDate
import java.time.OffsetDateTime
import java.time.ZoneId
import java.util.Date

/** Parse an RFC 3339 timestamp (with offset or `Z`) to an instant. */
fun parseInstantValue(value: String?): Instant? {
    if (value.isNullOrBlank()) return null
    return runCatching {
        OffsetDateTime.parse(value).toInstant()
    }.recoverCatching {
        Instant.parse(value)
    }.getOrNull()
}

/** Format an ISO date (`YYYY-MM-DD`) or RFC 3339 timestamp for display. */
fun formatDateValue(context: Context, value: String?): String? {
    if (value.isNullOrBlank()) return null
    val instant = runCatching {
        LocalDate.parse(value).atStartOfDay(ZoneId.systemDefault()).toInstant()
    }.getOrNull() ?: parseInstantValue(value) ?: return null
    val locale = context.resources.configuration.locales[0]
    return DateFormat.getDateInstance(DateFormat.MEDIUM, locale).format(Date.from(instant))
}

private data class SitterPlant(
    val name: String,
    val meta: String,
    val interval: String?,
    val due: String?,
    val fertilize: String?,
    val notes: String?,
)

private data class SitterGuide(
    val title: String,
    val generated: String,
    val pauseNote: String?,
    val noPlants: String,
    val plants: List<SitterPlant>,
)

/**
 * Load the sitter guide from the Rust schedule. Numbers come from
 * `plantSchedule()`/`plants()`; only labels and dates are localized here.
 */
private suspend fun loadSitterGuide(context: Context, repo: WaterMeRepository): SitterGuide {
    val plants = repo.plants()
    val scheduleArray = repo.plantSchedule()
    val stats = repo.stats()

    val scheduleById = HashMap<String, JSONObject>()
    for (i in 0 until scheduleArray.length()) {
        val entry = scheduleArray.optJSONObject(i) ?: continue
        scheduleById[entry.optString("id")] = entry
    }
    val pauseUntil = if (stats.has("care_pause_until") && !stats.isNull("care_pause_until")) {
        stats.optString("care_pause_until").takeIf { it.isNotBlank() }
    } else {
        null
    }

    val locale = context.resources.configuration.locales[0]
    val today = DateFormat.getDateInstance(DateFormat.MEDIUM, locale).format(Date())
    val pauseNote = pauseUntil?.let {
        val formatted = formatDateValue(context, it) ?: it
        context.getString(R.string.sitter_pause_note, formatted)
    }

    val roomLabel = context.getString(R.string.label_room)
    val locationLabel = context.getString(R.string.label_location)
    val careNotesLabel = context.getString(R.string.label_care_notes)
    val entries = (0 until plants.length())
        .mapNotNull { plants.optJSONObject(it) }
        .sortedBy { it.optString("name").lowercase(locale) }
        .map { plant ->
            val id = plant.optString("id")
            val room = plant.optString("room").trim()
            val locationText = when (plant.optString("location", "indoor")) {
                "outdoor_seasonal" -> context.getString(R.string.location_seasonal)
                "outdoor_year_round" -> context.getString(R.string.location_year_round)
                else -> context.getString(R.string.location_indoor)
            }
            val schedule = scheduleById[id]
            val plantSchedule = plant.optJSONObject("schedule")
            val days = (schedule?.optInt("effective_days", 0) ?: 0).takeIf { it > 0 }
                ?: plantSchedule?.optInt("interval_days", 0)
                ?: 0
            val amount = plantSchedule?.optInt("amount_ml", 0) ?: 0
            val due = formatDateValue(context, schedule?.optString("due_at"))
            val feedDays = plant.optInt("fertilizer_interval_days", 0)
            val notes = plant.optString("care_notes").trim()

            val metaParts = ArrayList<String>(2)
            if (room.isNotEmpty()) metaParts.add("$roomLabel: $room")
            metaParts.add("$locationLabel: $locationText")

            SitterPlant(
                name = plant.optString("name").ifBlank { "?" },
                meta = metaParts.joinToString(" · "),
                interval = if (days > 0) {
                    context.getString(R.string.sitter_interval, days, amount)
                } else {
                    null
                },
                due = due?.let { context.getString(R.string.sitter_due, it) },
                fertilize = if (feedDays > 0) {
                    context.getString(R.string.sitter_fertilize, feedDays)
                } else {
                    null
                },
                notes = notes.takeIf { it.isNotEmpty() }?.let { "$careNotesLabel: $it" },
            )
        }

    return SitterGuide(
        title = context.getString(R.string.sitter_title),
        generated = context.getString(R.string.sitter_generated, today),
        pauseNote = pauseNote,
        noPlants = context.getString(R.string.sitter_no_plants),
        plants = entries,
    )
}

// A4 at 72 dpi (points).
private const val PAGE_WIDTH = 595
private const val PAGE_HEIGHT = 842
private const val MARGIN = 40f
private const val HEADER_HEIGHT = 74f
private const val FOOTER_TOP = PAGE_HEIGHT - 34f
private const val CONTENT_BOTTOM = PAGE_HEIGHT - 52f

private val COLOR_PRIMARY = Color.rgb(0x2E, 0x7D, 0x32)
private val COLOR_PRIMARY_DARK = Color.rgb(0x1B, 0x5E, 0x20)
private val COLOR_BG = Color.rgb(0xF5, 0xFA, 0xF2)
private val COLOR_CARD = Color.WHITE
private val COLOR_OUTLINE = Color.rgb(0xC2, 0xCD, 0xBE)
private val COLOR_TEXT = Color.rgb(0x1A, 0x1C, 0x19)
private val COLOR_MUTED = Color.rgb(0x42, 0x49, 0x40)
private val COLOR_SOFT_BANNER = Color.rgb(0xE8, 0xF5, 0xE9)

private fun textPaint(size: Float, color: Int, bold: Boolean = false): TextPaint =
    TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
        textSize = size
        this.color = color
        typeface = Typeface.create(
            Typeface.SANS_SERIF,
            if (bold) Typeface.BOLD else Typeface.NORMAL,
        )
        isSubpixelText = true
    }

private fun buildTextLayout(
    text: CharSequence,
    paint: TextPaint,
    width: Int,
    maxLines: Int = Int.MAX_VALUE,
): StaticLayout {
    val builder = StaticLayout.Builder.obtain(text, 0, text.length, paint, width)
        .setAlignment(Layout.Alignment.ALIGN_NORMAL)
        .setIncludePad(false)
        .setLineSpacing(0f, 1.12f)
    if (maxLines != Int.MAX_VALUE) {
        builder.setMaxLines(maxLines).setEllipsize(TextUtils.TruncateAt.END)
    }
    return builder.build()
}

private fun drawLayout(canvas: Canvas, layout: StaticLayout, x: Float, y: Float) {
    canvas.save()
    canvas.translate(x, y)
    layout.draw(canvas)
    canvas.restore()
}

/**
 * Build a nicely formatted A4 PDF for a plant sitter. Pure Canvas drawing with
 * [PdfDocument], no external dependency. Uses the current app language.
 */
suspend fun buildPlantSitterPdf(context: Context, repo: WaterMeRepository): ByteArray {
    val guide = loadSitterGuide(context, repo)
    return renderSitterPdf(guide)
}

private fun renderSitterPdf(guide: SitterGuide): ByteArray {
    val document = PdfDocument()
    val fillPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    val strokePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = 1f
    }
    val titlePaint = textPaint(19f, Color.WHITE, bold = true)
    val headerSubPaint = textPaint(10f, Color.rgb(0xC8, 0xE6, 0xC9))
    val footerPaint = textPaint(8.5f, COLOR_MUTED)
    val namePaint = textPaint(13f, COLOR_TEXT, bold = true)
    val metaPaint = textPaint(9.5f, COLOR_MUTED)
    val bodyPaint = textPaint(10.5f, COLOR_TEXT)
    val duePaint = textPaint(10.5f, COLOR_PRIMARY_DARK, bold = true)
    val notesPaint = textPaint(9.5f, COLOR_MUTED)
    val bannerPaint = textPaint(9.5f, COLOR_PRIMARY_DARK)
    val emptyPaint = textPaint(11f, COLOR_MUTED)
    val contentWidth = PAGE_WIDTH - 2f * MARGIN
    val cardInnerWidth = (contentWidth - 30f).toInt().coerceAtLeast(60)

    var pageNumber = 0
    var currentPage: PdfDocument.Page? = null
    var canvas: Canvas? = null
    var cursorY = 0f

    fun drawChrome(c: Canvas, pageNo: Int) {
        c.drawColor(COLOR_BG)
        fillPaint.color = COLOR_PRIMARY
        c.drawRect(0f, 0f, PAGE_WIDTH.toFloat(), HEADER_HEIGHT, fillPaint)
        fillPaint.color = COLOR_PRIMARY_DARK
        c.drawRect(0f, HEADER_HEIGHT - 4f, PAGE_WIDTH.toFloat(), HEADER_HEIGHT, fillPaint)

        val titleLayout = buildTextLayout(
            guide.title, titlePaint, (contentWidth - 12f).toInt(), maxLines = 2
        )
        drawLayout(c, titleLayout, MARGIN, 17f)
        drawLayout(
            c,
            buildTextLayout(guide.generated, headerSubPaint, (contentWidth - 12f).toInt(), 1),
            MARGIN,
            17f + titleLayout.height + 4f,
        )

        // Footer line + app name + page number.
        strokePaint.color = COLOR_OUTLINE
        c.drawLine(MARGIN, FOOTER_TOP, PAGE_WIDTH - MARGIN, FOOTER_TOP, strokePaint)
        drawLayout(c, buildTextLayout("Water Me", footerPaint, 160, 1), MARGIN, FOOTER_TOP + 8f)
        val pageLabel = textPaint(8.5f, COLOR_MUTED).apply { textAlign = Paint.Align.RIGHT }
        c.drawText(pageNo.toString(), PAGE_WIDTH - MARGIN, FOOTER_TOP + 18f, pageLabel)
    }

    fun newPage(): Canvas {
        currentPage?.let { document.finishPage(it) }
        pageNumber++
        val page = document.startPage(
            PdfDocument.PageInfo.Builder(PAGE_WIDTH, PAGE_HEIGHT, pageNumber).create()
        )
        currentPage = page
        canvas = page.canvas
        drawChrome(page.canvas, pageNumber)
        cursorY = HEADER_HEIGHT + 18f
        return page.canvas
    }

    try {
        var c = newPage()

        // First page: pause notice, if active.
        if (!guide.pauseNote.isNullOrBlank()) {
            val noteLayout = buildTextLayout(
                guide.pauseNote, bannerPaint, (contentWidth - 24f).toInt(), maxLines = 3
            )
            val boxHeight = noteLayout.height + 16f
            fillPaint.color = COLOR_SOFT_BANNER
            c.drawRoundRect(
                MARGIN, cursorY, PAGE_WIDTH - MARGIN, cursorY + boxHeight, 8f, 8f, fillPaint
            )
            strokePaint.color = COLOR_OUTLINE
            c.drawRoundRect(
                MARGIN, cursorY, PAGE_WIDTH - MARGIN, cursorY + boxHeight, 8f, 8f, strokePaint
            )
            drawLayout(c, noteLayout, MARGIN + 12f, cursorY + 8f)
            cursorY += boxHeight + 14f
        }

        if (guide.plants.isEmpty()) {
            fillPaint.color = COLOR_CARD
            c.drawRoundRect(
                MARGIN, cursorY, PAGE_WIDTH - MARGIN, cursorY + 64f, 8f, 8f, fillPaint
            )
            strokePaint.color = COLOR_OUTLINE
            c.drawRoundRect(
                MARGIN, cursorY, PAGE_WIDTH - MARGIN, cursorY + 64f, 8f, 8f, strokePaint
            )
            drawLayout(
                c,
                buildTextLayout(guide.noPlants, emptyPaint, cardInnerWidth),
                MARGIN + 14f,
                cursorY + 24f,
            )
        } else {
            for (plant in guide.plants) {
                val nameLayout = buildTextLayout(plant.name, namePaint, cardInnerWidth, 2)
                val metaLayout = buildTextLayout(plant.meta, metaPaint, cardInnerWidth, 2)
                val intervalLayout = plant.interval?.let {
                    buildTextLayout(it, bodyPaint, cardInnerWidth, 2)
                }
                val dueLayout = plant.due?.let {
                    buildTextLayout(it, duePaint, cardInnerWidth, 2)
                }
                val fertilizeLayout = plant.fertilize?.let {
                    buildTextLayout(it, bodyPaint, cardInnerWidth, 2)
                }
                val notesLayout = plant.notes?.let {
                    buildTextLayout(it, notesPaint, cardInnerWidth, 8)
                }

                val bodyBlocks = listOfNotNull(
                    intervalLayout, dueLayout, fertilizeLayout, notesLayout
                )
                var cardHeight = 12f + nameLayout.height + 3f + metaLayout.height
                if (bodyBlocks.isNotEmpty()) {
                    cardHeight += 7f
                    bodyBlocks.forEachIndexed { index, layout ->
                        if (index > 0) cardHeight += (if (layout === notesLayout) 5f else 2f)
                        cardHeight += layout.height
                    }
                }
                cardHeight += 12f

                if (cursorY + cardHeight > CONTENT_BOTTOM) {
                    c = newPage()
                }

                val top = cursorY
                val bottom = top + cardHeight
                // Card background + outline.
                fillPaint.color = COLOR_CARD
                c.drawRoundRect(MARGIN, top, PAGE_WIDTH - MARGIN, bottom, 8f, 8f, fillPaint)
                strokePaint.color = COLOR_OUTLINE
                c.drawRoundRect(MARGIN, top, PAGE_WIDTH - MARGIN, bottom, 8f, 8f, strokePaint)
                // Left accent bar.
                fillPaint.color = COLOR_PRIMARY
                c.drawRoundRect(MARGIN, top + 1f, MARGIN + 4f, bottom - 1f, 2f, 2f, fillPaint)

                val textX = MARGIN + 16f
                var y = top + 12f
                drawLayout(c, nameLayout, textX, y)
                y += nameLayout.height + 3f
                drawLayout(c, metaLayout, textX, y)
                y += metaLayout.height + 7f
                bodyBlocks.forEachIndexed { index, layout ->
                    if (index > 0) y += if (layout === notesLayout) 5f else 2f
                    drawLayout(c, layout, textX, y)
                    y += layout.height
                }
                cursorY = bottom + 10f
            }
        }
    } finally {
        currentPage?.let { document.finishPage(it) }
    }

    val out = ByteArrayOutputStream()
    document.writeTo(out)
    document.close()
    return out.toByteArray()
}
