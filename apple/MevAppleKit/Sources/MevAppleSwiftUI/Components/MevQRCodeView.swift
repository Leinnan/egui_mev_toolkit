import MevAppleQR
import SwiftUI

/// Crisp SwiftUI view rendering a QR code via `MevAppleQR`.
public struct MevQRCodeView: View {
    public let text: String
    public var correctionLevel: String

    public init(text: String, correctionLevel: String = "M") {
        self.text = text
        self.correctionLevel = correctionLevel
    }

    public var body: some View {
        if let cg = QRCode.cgImage(for: text, correctionLevel: correctionLevel) {
            Image(decorative: cg, scale: 1)
                .interpolation(.none)
                .resizable()
                .scaledToFit()
        } else {
            Image(systemName: "qrcode")
                .resizable()
                .scaledToFit()
                .foregroundStyle(.secondary)
        }
    }
}
