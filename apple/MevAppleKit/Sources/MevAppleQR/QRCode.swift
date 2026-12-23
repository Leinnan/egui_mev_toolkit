import CoreImage
import CoreImage.CIFilterBuiltins
import Foundation
import Vision
#if canImport(UIKit)
import UIKit
#else
import AppKit
#endif

/// CoreImage QR code generation (including quiet-zone PNGs) and Vision QR decoding.
public enum QRCode {
    public static func cgImage(
        for text: String,
        correctionLevel: String = "M",
        targetSize: CGFloat = 480
    ) -> CGImage? {
        let filter = CIFilter.qrCodeGenerator()
        filter.message = Data(text.utf8)
        filter.correctionLevel = correctionLevel
        guard let base = filter.outputImage else { return nil }
        let scale = max(4, min(12, floor(targetSize / max(base.extent.width, 1))))
        let output = base.transformed(by: CGAffineTransform(scaleX: scale, y: scale))
        return CIContext().createCGImage(output, from: output.extent)
    }

    #if canImport(UIKit)
    public static func image(for text: String, correctionLevel: String = "L", targetSize: CGFloat = 480) -> UIImage? {
        cgImage(for: text, correctionLevel: correctionLevel, targetSize: targetSize).map(UIImage.init(cgImage:))
    }
    #else
    public static func image(for text: String, correctionLevel: String = "L", targetSize: CGFloat = 480) -> NSImage? {
        guard let cg = cgImage(for: text, correctionLevel: correctionLevel, targetSize: targetSize) else { return nil }
        return NSImage(cgImage: cg, size: NSSize(width: cg.width, height: cg.height))
    }
    #endif

    /// Encode `text` as a PNG with a white quiet zone suitable for sharing or scanning.
    public static func pngData(for text: String, correctionLevel: String = "M", targetSize: CGFloat = 720) -> Data? {
        let filter = CIFilter.qrCodeGenerator()
        filter.message = Data(text.utf8)
        filter.correctionLevel = correctionLevel
        guard let base = filter.outputImage else { return nil }
        let scale = max(6, floor(targetSize / max(base.extent.width, 1)))
        let code = base.transformed(by: CGAffineTransform(scaleX: scale, y: scale))
        let margin = 4 * scale
        let canvas = code.extent.insetBy(dx: -margin, dy: -margin)
        let framed = code.transformed(by: CGAffineTransform(translationX: margin, y: margin))
            .composited(over: CIImage(color: .white).cropped(to: CGRect(origin: .zero, size: canvas.size)))
        let context = CIContext()
        guard let space = CGColorSpace(name: CGColorSpace.sRGB) else { return nil }
        return context.pngRepresentation(of: framed, format: .RGBA8, colorSpace: space)
    }

    /// Decode the first non-empty QR payload found in raw image bytes (PNG/JPEG/HEIC).
    public static func decode(imageData: Data) -> String? {
        let request = VNDetectBarcodesRequest()
        request.symbologies = [.qr]
        let handler = VNImageRequestHandler(data: imageData, options: [:])
        guard (try? handler.perform([request])) != nil else { return nil }
        for observation in request.results ?? [] {
            if let value = observation.payloadStringValue?.trimmingCharacters(in: .whitespacesAndNewlines),
               !value.isEmpty {
                return value
            }
        }
        return nil
    }
}
