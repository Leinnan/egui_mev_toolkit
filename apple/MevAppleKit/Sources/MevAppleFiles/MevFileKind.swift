import SwiftUI

/// Platform- and app-independent classification of files for icons, colors, and filters.
public enum MevFileKind: String, CaseIterable, Equatable, Sendable {
    case folder
    case image
    case video
    case audio
    case pdf
    case document
    case spreadsheet
    case presentation
    case archive
    case code
    case web
    case text
    case config
    case script
    case font
    case database
    case certificate
    case executable
    case build
    case other

    /// Classify a file from its filename, optional MIME type, and directory flag.
    public static func classify(name: String, mimeType: String? = nil, isDirectory: Bool = false) -> MevFileKind {
        if isDirectory { return .folder }
        let ext = (name as NSString).pathExtension.lowercased()
        let lowerName = name.lowercased()

        switch ext {
        case "png", "jpg", "jpeg", "gif", "webp", "heic", "heif", "bmp", "tiff", "svg", "ico":
            return .image
        case "mp4", "mov", "m4v", "mkv", "avi", "webm", "wmv":
            return .video
        case "mp3", "m4a", "wav", "flac", "ogg", "opus", "aac", "aiff":
            return .audio
        case "pdf":
            return .pdf
        case "doc", "docx", "rtf", "odt", "pages":
            return .document
        case "xls", "xlsx", "csv", "tsv", "ods", "numbers":
            return .spreadsheet
        case "ppt", "pptx", "odp", "key":
            return .presentation
        case "zip", "tar", "gz", "tgz", "bz2", "xz", "7z", "rar", "zst":
            return .archive
        case "rs", "swift", "c", "h", "cc", "cpp", "hpp", "go", "py", "rb", "js", "jsx", "ts", "tsx", "java", "kt", "cs", "zig", "lua", "sql":
            return .code
        case "html", "htm", "css", "scss", "wasm":
            return .web
        case "md", "markdown", "txt", "log", "rst", "org":
            return .text
        case "json", "toml", "yaml", "yml", "xml", "ini", "cfg", "conf", "env", "plist":
            return .config
        case "sh", "bash", "zsh", "fish", "ps1", "bat", "cmd":
            return .script
        case "ttf", "otf", "woff", "woff2":
            return .font
        case "db", "sqlite", "sqlite3", "duckdb":
            return .database
        case "pem", "crt", "cer", "der", "p12", "pfx":
            return .certificate
        case "exe", "dll", "dylib", "so", "app", "dmg", "pkg", "deb", "rpm", "msi":
            return .executable
        case "makefile", "cmake", "gradle", "lock":
            return .build
        default:
            if lowerName == "makefile" || lowerName == "dockerfile" || lowerName == "justfile" {
                return .build
            }
        }

        if let mime = mimeType?.lowercased() {
            if mime.hasPrefix("image/") { return .image }
            if mime.hasPrefix("video/") { return .video }
            if mime.hasPrefix("audio/") { return .audio }
            if mime == "application/pdf" { return .pdf }
            if mime.hasPrefix("text/") { return .text }
        }
        return .other
    }
}

/// SF Symbol and accent color mapping for `MevFileKind`.
public enum MevFileIcon {
    public static func symbol(for kind: MevFileKind) -> String {
        switch kind {
        case .folder: "folder.fill"
        case .image: "photo"
        case .video: "film"
        case .audio: "music.note"
        case .pdf: "doc.richtext"
        case .document: "doc.text"
        case .spreadsheet: "tablecells"
        case .presentation: "rectangle.split.3x1"
        case .archive: "archivebox"
        case .code: "chevron.left.forwardslash.chevron.right"
        case .web: "globe"
        case .text: "doc.plaintext"
        case .config: "gearshape"
        case .script: "terminal"
        case .font: "textformat"
        case .database: "cylinder"
        case .certificate: "lock.shield"
        case .executable: "app"
        case .build: "hammer"
        case .other: "doc"
        }
    }

    public static func color(for kind: MevFileKind) -> Color {
        switch kind {
        case .folder: .accentColor
        case .image, .spreadsheet: .green
        case .video: .purple
        case .audio: .pink
        case .pdf: .red
        case .document, .code: .blue
        case .presentation, .archive: .orange
        case .web: .teal
        case .script: .mint
        case .database: .brown
        case .certificate: .yellow
        case .executable: .indigo
        case .text, .config, .font, .build, .other: .secondary
        }
    }
}

/// Bookmark/location icon classification mapped to SF Symbols.
public enum MevBookmarkIcon: String, CaseIterable, Equatable, Sendable {
    case home, desktop, documents, downloads, music, pictures, videos, trash, network, drive, custom

    public var symbol: String {
        switch self {
        case .home: "house"
        case .desktop: "desktopcomputer"
        case .documents: "doc"
        case .downloads: "arrow.down.circle"
        case .music: "music.note"
        case .pictures: "photo.on.rectangle"
        case .videos: "film"
        case .trash: "trash"
        case .network: "network"
        case .drive: "internaldrive"
        case .custom: "folder"
        }
    }
}
