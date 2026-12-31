package de.waterme

import java.util.Calendar

/**
 * Decides when the daily reminder fires and which notifications may stay
 * visible. Free of Android classes so it can be covered by JVM tests.
 */
object ReminderPlan {

    /** One plant that needs care; watering and care-only use separate IDs. */
    data class Item(
        val plantId: String,
        val watering: Boolean,
        val title: String = "",
        val text: String = "",
    ) {
        val id: Int get() = if (watering) wateringId(plantId) else careId(plantId)
    }

    fun wateringId(plantId: String): Int = 2000 + plantHash(plantId) % 100_000_000

    fun careId(plantId: String): Int = 100_000_000 + plantHash(plantId) % 100_000_000

    fun plantHash(plantId: String): Int = plantId.hashCode() and 0x0FFFFFFF

    /**
     * When the reminder has to fire next. Always anchored to the chosen time
     * of day, never to the previous run, so a late run cannot shift the
     * following days.
     *
     * [pendingAt] is the reminder that was planned but has not fired yet. If
     * it is overdue, today's time is returned (in the past, i.e. fire now)
     * instead of silently moving the reminder to tomorrow.
     */
    fun nextAt(hour: Int, minute: Int, now: Long, pendingAt: Long? = null): Long {
        val calendar = Calendar.getInstance().apply {
            timeInMillis = now
            set(Calendar.HOUR_OF_DAY, hour)
            set(Calendar.MINUTE, minute)
            set(Calendar.SECOND, 0)
            set(Calendar.MILLISECOND, 0)
        }
        val today = calendar.timeInMillis
        if (today > now) return today
        if (pendingAt != null && pendingAt <= today) return today
        calendar.add(Calendar.DAY_OF_YEAR, 1)
        return calendar.timeInMillis
    }

    /**
     * Alarm and worker both ask this. Whoever comes first moves [pendingAt]
     * to the next day, so the other one stays silent.
     */
    fun isDue(pendingAt: Long?, now: Long): Boolean = pendingAt != null && pendingAt <= now

    /**
     * What may stay visible after plants were cared for in the app, through a
     * quick action or on another device. Only plants that already have a
     * visible notification qualify: anything newly due waits for the daily
     * reminder, and notifications the user swiped away do not come back.
     */
    fun stillVisible(shown: Set<Int>, due: List<Item>): List<Item> = due.filter {
        wateringId(it.plantId) in shown || careId(it.plantId) in shown
    }
}
