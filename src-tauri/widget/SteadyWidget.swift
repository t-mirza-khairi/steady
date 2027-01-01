// The desktop widget. It only shows data/widget.json, which src-tauri/src/widget.rs writes while Steady is open.
import SwiftUI
import WidgetKit

struct Snapshot: Decodable {
    struct Session: Decodable { let start: Date; let category: String }
    struct Urgent: Decodable { let name: String; let days_left: Int }
    let day: String
    let focus: String
    let first_step: String?
    let minutes: Int
    let planned: Int
    let session: Session?
    let urgent: Urgent?
    let until: Date
}

/// Rust's `Result`: exactly one of the two is set.
struct SnapshotFile: Decodable { let Ok: Snapshot?; let Err: String? }

struct Entry: TimelineEntry {
    let date: Date
    var snapshot: Snapshot?
    var message = "Buka Steady untuk memperbarui."
}

struct Provider: TimelineProvider {
    // The same folder as `root()` in commands.rs. The sandbox allows only this file, see the entitlements.
    // The sandbox makes the usual home folder functions return the widget's own container.
    static let file = URL(fileURLWithPath: String(cString: getpwuid(getuid()).pointee.pw_dir) + "/Kuliah/data/widget.json")

    func placeholder(in context: Context) -> Entry {
        Entry(date: .now, snapshot: Snapshot(day: "Hari", focus: "Fokus hari ini", first_step: "Langkah pertama", minutes: 0, planned: 90, session: nil, urgent: nil, until: .distantFuture))
    }

    func current() -> Entry {
        guard let data = try? Data(contentsOf: Self.file) else { return Entry(date: .now) }
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .secondsSince1970
        guard let file = try? decoder.decode(SnapshotFile.self, from: data) else { return Entry(date: .now) }
        if let error = file.Err { return Entry(date: .now, message: error) }
        guard let snapshot = file.Ok, snapshot.until > .now else { return Entry(date: .now) }
        return Entry(date: .now, snapshot: snapshot)
    }

    func getSnapshot(in context: Context, completion: @escaping (Entry) -> Void) {
        completion(context.isPreview ? placeholder(in: context) : current())
    }

    /// Steady asks for a new timeline when something changes. At midnight the old one expires by itself.
    func getTimeline(in context: Context, completion: @escaping (Timeline<Entry>) -> Void) {
        let now = current()
        completion(Timeline(entries: [now] + (now.snapshot.map { [Entry(date: $0.until)] } ?? []), policy: .never))
    }
}

func formatMinutes(_ minutes: Int) -> String {
    let (h, m) = (minutes / 60, minutes % 60)
    return [h > 0 ? "\(h) jam" : nil, m > 0 || h == 0 ? "\(m) mnt" : nil].compactMap { $0 }.joined(separator: " ")
}

func daysLeftText(_ n: Int) -> String {
    n < 0 ? "lewat \(-n) hari" : n == 0 ? "hari ini" : n == 1 ? "besok" : "\(n) hari lagi"
}

// From src/styles.css: --lime, --night, --dusk, and the panel's secondary text.
let lime = Color(red: 0xE3 / 255, green: 0xF2 / 255, blue: 0x96 / 255)
let night = Color(red: 0x05 / 255, green: 0x44 / 255, blue: 0x63 / 255)
let dusk = Color(red: 0x17 / 255, green: 0x6A / 255, blue: 0x7A / 255)
let soft = Color(red: 0xD5 / 255, green: 0xEA / 255, blue: 0xEE / 255)

struct WidgetView: View {
    @Environment(\.widgetFamily) var family
    let entry: Entry

    var body: some View {
        Group {
            if let s = entry.snapshot {
                HStack(alignment: .top, spacing: 18) {
                    today(s)
                    if family == .systemMedium { next(s) }
                }
            } else {
                Text(entry.message).font(.system(size: 13)).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            }
        }
        .foregroundStyle(.white)
        .containerBackground(LinearGradient(colors: [night, dusk], startPoint: .top, endPoint: .bottom), for: .widget)
    }

    func today(_ s: Snapshot) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(s.session == nil ? s.day : "Sedang belajar").font(.system(size: 12)).foregroundStyle(soft)
            Text(s.session?.category ?? s.focus).font(.system(size: 16, weight: .medium)).lineLimit(3)
            Spacer(minLength: 4)
            if let session = s.session {
                Text(session.start, style: .timer).font(.system(size: 26, weight: .medium)).monospacedDigit()
            }
            if s.planned > 0 {
                ProgressView(value: Double(min(s.minutes, s.planned)), total: Double(s.planned)).tint(lime).accessibilityHidden(true)
            }
            Text(s.planned > 0 ? "\(formatMinutes(s.minutes)) dari \(formatMinutes(s.planned))" : "\(formatMinutes(s.minutes)) hari ini")
                .font(.system(size: 12)).monospacedDigit().foregroundStyle(soft).lineLimit(1).minimumScaleFactor(0.8)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    }

    func next(_ s: Snapshot) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            if let step = s.first_step { item("Langkah pertama", step) }
            if let urgent = s.urgent { item("Mendesak, \(daysLeftText(urgent.days_left))", urgent.name) }
            if s.first_step == nil && s.urgent == nil { item("Tugas", "Tidak ada yang mendesak") }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    }

    func item(_ label: String, _ text: String) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(label).font(.system(size: 12)).foregroundStyle(soft)
            Text(text).font(.system(size: 13, weight: .medium)).lineLimit(3)
        }
        .accessibilityElement(children: .combine)
    }
}

@main
struct SteadyWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "today", provider: Provider()) { WidgetView(entry: $0) }
            .configurationDisplayName("Hari ini")
            .description("Fokus, menit belajar, timer, dan tugas mendesak.")
            .supportedFamilies([.systemSmall, .systemMedium])
    }
}
