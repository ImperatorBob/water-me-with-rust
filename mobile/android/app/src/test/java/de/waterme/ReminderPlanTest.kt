package de.waterme

import de.waterme.ReminderPlan.Item
import java.util.Calendar
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ReminderPlanTest {

    private fun at(day: Int, hour: Int, minute: Int = 0): Long =
        Calendar.getInstance().apply {
            clear()
            set(2026, Calendar.DECEMBER, day, hour, minute, 0)
        }.timeInMillis

    @Test
    fun `fires today before the chosen time and tomorrow after it`() {
        assertEquals(at(10, 9), ReminderPlan.nextAt(9, 0, at(10, 7)))
        assertEquals(at(11, 9), ReminderPlan.nextAt(9, 0, at(10, 9)))
        assertEquals(at(11, 9), ReminderPlan.nextAt(9, 0, at(10, 13)))
    }

    @Test
    fun `a run delayed until midday does not shift the next day`() {
        val lateRun = at(10, 13, 20)
        assertTrue(ReminderPlan.isDue(at(10, 9), lateRun))
        assertEquals(at(11, 9), ReminderPlan.nextAt(9, 0, lateRun))
    }

    @Test
    fun `the second trigger on the same day stays silent`() {
        val afterAlarm = ReminderPlan.nextAt(9, 0, at(10, 9))
        assertFalse(ReminderPlan.isDue(afterAlarm, at(10, 13)))
        assertTrue(ReminderPlan.isDue(afterAlarm, at(11, 9)))
    }

    @Test
    fun `an app start while the alarm is still outstanding keeps today's reminder`() {
        assertEquals(at(10, 9), ReminderPlan.nextAt(9, 0, at(10, 9, 5), pendingAt = at(10, 9)))
        // Already fired: the pending reminder is tomorrow's.
        assertEquals(at(11, 9), ReminderPlan.nextAt(9, 0, at(10, 9, 5), pendingAt = at(11, 9)))
    }

    @Test
    fun `a phone that was off for days waits for the chosen time`() {
        assertEquals(at(10, 9), ReminderPlan.nextAt(9, 0, at(10, 7), pendingAt = at(7, 9)))
    }

    @Test
    fun `without a planned reminder nothing is due`() {
        assertFalse(ReminderPlan.isDue(null, at(10, 13)))
    }

    @Test
    fun `a watered plant disappears and the others stay`() {
        val shown = setOf(ReminderPlan.wateringId("a"), ReminderPlan.wateringId("b"))
        assertEquals(
            listOf("b"),
            ReminderPlan.stillVisible(shown, listOf(Item("b", watering = true))).map { it.plantId },
        )
    }

    @Test
    fun `newly due or swiped away plants are not posted outside the reminder time`() {
        val shown = setOf(ReminderPlan.wateringId("a"))
        val due = listOf(Item("a", watering = true), Item("new", watering = true))
        assertEquals(listOf("a"), ReminderPlan.stillVisible(shown, due).map { it.plantId })
        assertTrue(ReminderPlan.stillVisible(emptySet(), due).isEmpty())
    }

    @Test
    fun `remaining special care replaces the watering reminder`() {
        val kept = ReminderPlan.stillVisible(
            setOf(ReminderPlan.wateringId("a")),
            listOf(Item("a", watering = false)),
        )
        assertEquals(listOf(ReminderPlan.careId("a")), kept.map { it.id })
    }
}
