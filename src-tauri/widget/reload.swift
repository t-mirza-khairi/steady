// WidgetKit has only a Swift API, and macOS only accepts this call from the app's main program. So build.rs links it into the Rust one.
import WidgetKit

@_cdecl("reload_widget")
public func reloadWidget() {
    WidgetCenter.shared.reloadAllTimelines()
}
