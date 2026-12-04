import Foundation

/// Formats whole-rupiah amounts the way Indonesians write them: Rp 25.000
public enum Rupiah {
    public static func format(_ amount: Int) -> String {
        let sign = amount < 0 ? "-" : ""
        let digits = String(abs(amount))
        var out = ""
        for (i, ch) in digits.reversed().enumerated() {
            if i > 0 && i % 3 == 0 { out.append(".") }
            out.append(ch)
        }
        return "\(sign)Rp \(String(out.reversed()))"
    }
}
