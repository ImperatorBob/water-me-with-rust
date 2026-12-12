import Foundation

// Generated bindings: bindings/swift/water_me_ffi.swift together with
// water_me_ffiFFI.h + water_me_ffiFFI.modulemap (or an XCFramework).

// In a real app all of this runs off the main thread, e.g. via
// `Task.detached` / a BGTaskScheduler background task.
func waterMeExample() throws {
    let app = try WaterMeApp(dbPath: "water-me-mobile.db")

    print("Water Me core: \(app.version())")
    print("Providers: \(try app.cloudProviders())")
    print("Species: \(try app.speciesList())")

    let plants = try app.plantList(includeArchived: false)
    print("Plants JSON: \(plants)")

    let due = try app.due()
    print("Due JSON: \(due)")

    // Local folder backup — no token needed.
    let report = try app.sync(provider: "local", token: nil)
    print("Sync report: \(report)")

    // Real cloud: inject the OAuth token obtained by the iOS app at runtime.
    // let driveReport = try app.sync(provider: "google-drive", token: accessToken)
    // print(driveReport)
}

do {
    try waterMeExample()
} catch {
    // Generated error type: WaterMeError
    print("Water Me error: \(error)")
}
