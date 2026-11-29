import Foundation

enum ZIPArchiveError: Error {
    case tooManyEntries
    case fileTooLarge
    case invalidFilename
}

/// Minimal ZIP writer using the uncompressed "store" method (PKZIP format).
/// The P12 inside a signing package remains encrypted by its own password.
enum ZIPArchiveBuilder {
    struct Entry {
        let name: String
        let data: Data
    }

    static func build(entries: [Entry]) throws -> Data {
        guard entries.count <= Int(UInt16.max) else { throw ZIPArchiveError.tooManyEntries }
        var archive = Data()
        var directory = Data()

        for entry in entries {
            let name = Data(entry.name.utf8)
            guard !name.isEmpty, name.count <= Int(UInt16.max),
                  entry.data.count <= Int(UInt32.max),
                  archive.count <= Int(UInt32.max) else {
                throw ZIPArchiveError.fileTooLarge
            }
            let size = UInt32(entry.data.count)
            let checksum = CRC32.checksum(entry.data)
            let offset = UInt32(archive.count)
            let flags: UInt16 = 0x0800 // UTF-8 filenames
            let method: UInt16 = 0 // Store without compression
            let dosDate: UInt16 = 0x0021 // 1980-01-01
            let dosTime: UInt16 = 0

            archive.appendLE(UInt32(0x04034b50))
            archive.appendLE(UInt16(20))
            archive.appendLE(flags)
            archive.appendLE(method)
            archive.appendLE(dosTime)
            archive.appendLE(dosDate)
            archive.appendLE(checksum)
            archive.appendLE(size)
            archive.appendLE(size)
            archive.appendLE(UInt16(name.count))
            archive.appendLE(UInt16(0))
            archive.append(name)
            archive.append(entry.data)

            directory.appendLE(UInt32(0x02014b50))
            directory.appendLE(UInt16(20))
            directory.appendLE(UInt16(20))
            directory.appendLE(flags)
            directory.appendLE(method)
            directory.appendLE(dosTime)
            directory.appendLE(dosDate)
            directory.appendLE(checksum)
            directory.appendLE(size)
            directory.appendLE(size)
            directory.appendLE(UInt16(name.count))
            directory.appendLE(UInt16(0))
            directory.appendLE(UInt16(0))
            directory.appendLE(UInt16(0))
            directory.appendLE(UInt16(0))
            directory.appendLE(UInt32(0))
            directory.appendLE(offset)
            directory.append(name)
        }

        guard directory.count <= Int(UInt32.max),
              archive.count <= Int(UInt32.max) else { throw ZIPArchiveError.fileTooLarge }
        let directoryOffset = UInt32(archive.count)
        archive.append(directory)
        archive.appendLE(UInt32(0x06054b50))
        archive.appendLE(UInt16(0))
        archive.appendLE(UInt16(0))
        archive.appendLE(UInt16(entries.count))
        archive.appendLE(UInt16(entries.count))
        archive.appendLE(UInt32(directory.count))
        archive.appendLE(directoryOffset)
        archive.appendLE(UInt16(0))
        return archive
    }
}

private enum CRC32 {
    static func checksum(_ data: Data) -> UInt32 {
        var crc: UInt32 = 0xffff_ffff
        for byte in data {
            crc ^= UInt32(byte)
            for _ in 0..<8 {
                crc = (crc & 1) == 1 ? (crc >> 1) ^ 0xedb8_8320 : crc >> 1
            }
        }
        return crc ^ 0xffff_ffff
    }
}

private extension Data {
    mutating func appendLE<T: FixedWidthInteger>(_ value: T) {
        var littleEndian = value.littleEndian
        Swift.withUnsafeBytes(of: &littleEndian) { append(contentsOf: $0) }
    }
}
