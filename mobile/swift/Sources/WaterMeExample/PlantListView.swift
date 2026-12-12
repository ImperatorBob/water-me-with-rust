import SwiftUI

struct PlantRow: Identifiable {
    let id: String
    let name: String
    let intervalDays: Int
}

/// Minimaler SwiftUI-Store auf Basis der generierten Bindings.
/// Alle Aufrufe sind blocking → in `Task.detached` / `.task` ausführen.
@MainActor
final class WaterMeStore: ObservableObject {
    @Published var plants: [PlantRow] = []
    @Published var dueCount = 0

    private let app: WaterMeApp

    init(app: WaterMeApp) {
        self.app = app
    }

    func reload() async throws {
        let json = try app.plantList(includeArchived: false)
        let raw = (try? JSONSerialization.jsonObject(with: Data(json.utf8)))
            as? [[String: Any]] ?? []
        plants = raw.map { dict in
            let schedule = dict["schedule"] as? [String: Any]
            return PlantRow(
                id: dict["id"] as? String ?? UUID().uuidString,
                name: dict["name"] as? String ?? "?",
                intervalDays: schedule?["interval_days"] as? Int ?? 0
            )
        }

        let dueJson = try app.due()
        dueCount = ((try? JSONSerialization.jsonObject(with: Data(dueJson.utf8)))
            as? [Any])?.count ?? 0
    }

    func water(_ name: String) async throws {
        _ = try app.water(needle: name, amountMl: nil, notes: nil)
        try await reload()
    }

    /// `token` kommt aus `OAuthFlow` (Keychain); nil für lokalen Sync.
    func sync(token: String?) async throws {
        _ = try app.sync(provider: "google-drive", token: token)
        try await reload()
    }
}

struct PlantListView: View {
    @StateObject private var store: WaterMeStore

    init() {
        // Template: in der App den Store per DI injizieren und Fehler behandeln.
        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let app = try! WaterMeApp(dbPath: docs.appendingPathComponent("water-me.db").path)
        _store = StateObject(wrappedValue: WaterMeStore(app: app))
    }

    var body: some View {
        NavigationStack {
            List(store.plants) { plant in
                VStack(alignment: .leading) {
                    Text(plant.name)
                    Text("alle \(plant.intervalDays) Tage").font(.caption)
                }
                .swipeActions {
                    Button("Gießen") {
                        Task { try? await store.water(plant.name) }
                    }
                    .tint(.blue)
                }
            }
            .navigationTitle("Water Me · \(store.dueCount) fällig")
            .task { try? await store.reload() }
        }
    }
}
