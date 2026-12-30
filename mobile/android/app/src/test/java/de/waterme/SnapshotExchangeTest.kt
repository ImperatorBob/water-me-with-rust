package de.waterme

import kotlinx.coroutines.runBlocking
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Reproduces the folder behaviour from the bug reports: Drive on one phone
 * hides files created by the other phone, listings can be outdated and
 * several files may share one name.
 */
class SnapshotExchangeTest {

    private class StoredDoc(val doc: SyncDoc, val creator: String, var text: String, var time: Long)

    private class Drive {
        val docs = LinkedHashMap<String, StoredDoc>()
        var clock = 0L

        fun add(name: String, creator: String, text: String = ""): StoredDoc {
            val stored = StoredDoc(SyncDoc("doc-${docs.size}", name), creator, text, ++clock)
            docs[stored.doc.id] = stored
            return stored
        }

        fun named(name: String) = docs.values.filter { it.doc.name == name }
    }

    private class Phone(
        val name: String,
        val drive: Drive,
        val sees: (StoredDoc) -> Boolean = { true },
    ) : SnapshotFolder {
        val ownName = "water-me-sync-$name.json"
        val events = LinkedHashSet<String>()
        val logs = ArrayList<String>()
        var known = emptyList<SyncDoc>()
        var writes = ArrayList<String>()
        var beforePublish: () -> Unit = {}
        var failToMerge: (String) -> Boolean = { false }

        var offline = false

        override fun read(doc: SyncDoc): String {
            check(!offline) { "offline" }
            return drive.docs.getValue(doc.id).text
        }
        override fun write(doc: SyncDoc, text: String) {
            val stored = drive.docs.getValue(doc.id)
            stored.text = text
            stored.time = ++drive.clock
            writes.add(doc.name)
        }
        override fun create(name: String) = drive.add(name, this.name).doc
        override fun find(name: String): SyncDoc? = null

        fun export(): String = bundle(events)

        private fun merge(text: String): Boolean {
            if (failToMerge(text)) return false
            if (text.isBlank()) return true
            val array = JSONObject(text).getJSONArray("events")
            for (i in 0 until array.length()) events.add(array.getJSONObject(i).getString("id"))
            return true
        }

        fun sync() = runBlocking {
            writes.clear()
            val exchange = SnapshotExchange(this@Phone, ownName, known) { logs.add(it) }
            val listed = drive.docs.values.filter(sees).map { it.doc.copy(modifiedAt = it.time) }
            val rejected = exchange.read(listed)
                .filterNot { merge(it.text) }
                .mapTo(HashSet()) { it.doc.id }
            val export = export()
            beforePublish()
            exchange.publish(export, rejected) { if (merge(it.text)) export() else null }
            known = exchange.known
        }
    }

    private companion object {
        const val SHARED = SnapshotExchange.SHARED_NAME

        fun bundle(events: Collection<String>): String = JSONObject()
            .put("plants", JSONArray())
            .put("events", JSONArray(events.map { JSONObject().put("id", it) }))
            .toString()
    }

    @Test
    fun wateringsReachAPhoneThatCannotSeeTheOthersFiles() {
        val drive = Drive()
        drive.add(SHARED, "samsung", bundle(emptyList()))
        val samsung = Phone("samsung", drive, sees = { it.creator == "samsung" })
        val xiaomi = Phone("xiaomi", drive)

        xiaomi.events.add("watered-on-xiaomi")
        xiaomi.sync()
        samsung.sync()
        assertTrue("watered-on-xiaomi" in samsung.events)

        samsung.events.add("watered-on-samsung")
        samsung.sync()
        xiaomi.sync()
        assertTrue("watered-on-samsung" in xiaomi.events)
    }

    @Test
    fun aFreshFolderConnectsBothPhonesWhicheverSyncsFirst() {
        for (xiaomiFirst in listOf(true, false)) {
            val drive = Drive()
            val samsung = Phone("samsung", drive, sees = { it.creator == "samsung" })
            val xiaomi = Phone("xiaomi", drive)
            samsung.events.add("s")
            xiaomi.events.add("x")
            val order = if (xiaomiFirst) listOf(xiaomi, samsung) else listOf(samsung, xiaomi)
            repeat(2) { order.forEach { it.sync() } }
            assertEquals(setOf("s", "x"), samsung.events.toSet())
            assertEquals(setOf("s", "x"), xiaomi.events.toSet())
        }
    }

    @Test
    fun filesMissingFromTheListingAreNotCreatedAgain() {
        val drive = Drive()
        val phone = Phone("a", drive, sees = { false })
        repeat(4) {
            phone.events.add("event-$it")
            phone.sync()
        }
        assertEquals(1, drive.named(phone.ownName).size)
        assertEquals(1, drive.named(SHARED).size)
        assertEquals(phone.export(), drive.named(phone.ownName).single().text)
    }

    @Test
    fun temporarilyUnreadableFilesAreNotDuplicated() {
        val drive = Drive()
        val phone = Phone("a", drive)
        phone.sync()
        phone.offline = true
        phone.events.add("offline")
        phone.sync()
        assertEquals(2, drive.docs.size)
        phone.offline = false
        phone.sync()
        assertEquals(phone.export(), drive.named(SHARED).single().text)
    }

    @Test
    fun allFilesWithTheSameNameAreMerged() {
        val drive = Drive()
        drive.add(SHARED, "b", bundle(listOf("in-first")))
        drive.add(SHARED, "c", bundle(listOf("in-second")))
        drive.add("water-me-sync-b.json", "b", bundle(listOf("newest-b")))
        drive.add("water-me-sync-b.json", "b", bundle(listOf("oldest-b"))).time = -1
        val phone = Phone("a", drive)
        phone.sync()
        assertTrue(phone.events.containsAll(listOf("in-first", "in-second", "newest-b")))
        for (shared in drive.named(SHARED)) {
            assertFalse(SnapshotContent.addsTo(phone.export(), shared.text))
        }
    }

    @Test
    fun changesArrivingDuringASyncAreKept() {
        val drive = Drive()
        val shared = drive.add(SHARED, "b", bundle(emptyList()))
        val phone = Phone("a", drive)
        phone.events.add("mine")
        phone.beforePublish = {
            shared.text = bundle(listOf("late"))
            phone.beforePublish = {}
        }
        phone.sync()
        assertEquals(setOf("mine", "late"), phone.events.toSet())
        assertEquals(phone.export(), shared.text)
        assertEquals(phone.export(), drive.named(phone.ownName).single().text)
    }

    @Test
    fun theSharedFileIsOnlyWrittenWhenThereIsSomethingNew() {
        val drive = Drive()
        val phone = Phone("a", drive)
        phone.events.add("one")
        phone.sync()
        assertTrue(SHARED in phone.writes)
        phone.sync()
        assertFalse(SHARED in phone.writes)
    }

    @Test
    fun aSnapshotThatCannotBeMergedIsNeverOverwritten() {
        val drive = Drive()
        val shared = drive.add(SHARED, "b", "from a newer app version")
        val phone = Phone("a", drive)
        phone.failToMerge = { it.startsWith("from a newer") }
        phone.events.add("mine")
        phone.sync()
        assertEquals("from a newer app version", shared.text)
        assertEquals(phone.export(), drive.named(phone.ownName).single().text)
    }

    @Test
    fun newerPlantsAndPhotoRequestsCountAsNews() {
        fun plant(updated: String, photo: String? = null) = JSONObject()
            .put("events", JSONArray())
            .put(
                "plants",
                JSONArray().put(
                    JSONObject().put("id", "p").put("updated_at", updated)
                        .put("photo_path", photo ?: JSONObject.NULL)
                ),
            )
        val old = plant("2026-12-22T18:00:00Z")
        val new = plant("2026-12-22T18:00:00.123456789Z")
        assertTrue(SnapshotContent.addsTo(new.toString(), old.toString()))
        assertFalse(SnapshotContent.addsTo(old.toString(), new.toString()))
        assertTrue(
            SnapshotContent.addsTo(
                plant("2026-12-22T18:00:00Z", "water-me-photo-1.jpg").toString(),
                old.toString(),
            )
        )
        val asking = plant("2026-12-22T18:00:00Z")
            .put(SnapshotContent.WANTED_PHOTOS, JSONArray(listOf("water-me-photo-1.jpg")))
        assertTrue(SnapshotContent.addsTo(asking.toString(), old.toString()))
        assertTrue(SnapshotContent.addsTo(old.toString(), "not json"))
    }
}
