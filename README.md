# Pen Drive Inspector

A cross-platform desktop application to detect fake, corrupted, or problematic USB flash drives. Built with Tauri (Rust backend) and React (TypeScript frontend).

## Features

### Core Testing Capabilities

- **Fake Capacity Detection**: Detects flash drives that report false storage capacity (common scam where 8GB drives claim to be 2TB). Writes unique data patterns to the entire drive and verifies readback.

- **Bad Sector Detection**: Scans for physical damage causing unreadable areas through write/read verification across sampled disk positions.

- **Data Integrity Verification**: Ensures data written to the drive can be read back correctly using pattern matching and checksum verification.

- **Read/Write Speed Benchmark**: Measures actual drive performance including sequential read/write speeds.

### Test Modes

| Mode | Duration | Destructive | Description |
|------|----------|-------------|-------------|
| Quick Scan | 1-5 min | No | Fast initial check with spot-checking |
| Full Verification | Hours | Yes | Complete drive verification, fills entire capacity |
| Speed Test | 2-5 min | No | Performance benchmarking only |

### GUI Features

- Real-time progress visualization with sector map
- Drive auto-detection for removable USB drives
- Detailed results dashboard with pass/fail indicators
- Export reports as JSON

## Screenshots

The application displays:
- Left panel: Drive selection and test type configuration
- Right panel: Progress visualization during tests, results dashboard after completion

## Requirements

### Development

- [Node.js](https://nodejs.org/) (v18 or later)
- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)
- [Tauri CLI](https://tauri.app/v1/guides/getting-started/prerequisites)

### Supported Platforms

- macOS (Intel and Apple Silicon)
- Windows 10/11

## Installation

### From Source

1. Clone the repository:
   ```bash
   git clone https://github.com/yourusername/pen-drive-inspector.git
   cd pen-drive-inspector
   ```

2. Install dependencies:
   ```bash
   npm install
   ```

3. Run in development mode:
   ```bash
   npm run tauri dev
   ```

4. Build for production:
   ```bash
   npm run tauri build
   ```

The built application will be in `src-tauri/target/release/bundle/`.

## Usage

1. **Insert USB Drive**: Connect the USB flash drive you want to test.

2. **Select Drive**: The application will auto-detect removable drives. Select your target drive from the list.

3. **Choose Test Type**:
   - **Quick Scan**: Fast check for obvious issues
   - **Full Verification**: Complete capacity and integrity test (destructive - backs up data first!)
   - **Speed Test**: Benchmark read/write performance

4. **Start Test**: Click "Start Test" and monitor progress.

5. **Review Results**: After completion, review the detailed results showing:
   - Capacity verification (real vs reported)
   - Bad sector count and locations
   - Read/write speeds
   - Overall health assessment

6. **Export Report**: Save results as JSON for future reference.

## Architecture

```
pen-drive-inspector/
├── src-tauri/                    # Tauri backend (Rust)
│   ├── src/
│   │   ├── main.rs              # Tauri entry point
│   │   ├── lib.rs               # Library exports
│   │   └── commands/
│   │       └── mod.rs           # All Tauri commands and drive testing logic
│   ├── capabilities/
│   │   └── default.json         # Tauri 2.x permissions
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/                          # React frontend
│   ├── components/
│   │   ├── DriveSelector.tsx    # Drive selection UI
│   │   ├── TestProgress.tsx     # Progress visualization
│   │   └── ResultsDashboard.tsx # Results display
│   ├── hooks/
│   │   └── useTauriCommands.ts  # Tauri IPC hooks
│   ├── types/
│   │   └── index.ts             # TypeScript type definitions
│   ├── App.tsx                  # Main application component
│   ├── main.tsx                 # React entry point
│   └── index.css                # Global styles
├── package.json
├── tsconfig.json
└── vite.config.ts
```

## Technical Details

### How Fake Drive Detection Works

1. **Write Phase**: The application writes unique data patterns (based on block index) to every 4KB block on the drive.

2. **Verify Phase**: Each block is read back and compared against the expected pattern.

3. **Detection**: Fake drives typically wrap around at their actual capacity. When reading back data, blocks beyond the real capacity will either:
   - Return data from a different block (wrap-around)
   - Return zeros or garbage data
   - Fail to read entirely

### Bad Sector Detection

The application samples sectors across the drive, writes test patterns, and verifies readback. Any sector that fails to read back correctly is marked as bad.

### Event Communication

The Rust backend communicates with the React frontend via Tauri's event system:
- `test-progress`: Real-time progress updates
- `test-results`: Final test results
- `test-error`: Error notifications

## Warning

**Full Verification and Bad Sector tests are DESTRUCTIVE**. They will overwrite all data on the drive. Always back up important data before running these tests.

## Common Issues Detected

Based on research of common flash drive problems in 2025:

1. **Fake Capacity Scams**: Modified firmware reports false capacity
2. **Data Corruption Beyond Real Capacity**: Files appear to save but are corrupted
3. **Silent Data Loss**: Drive accepts writes but data is lost without warning
4. **Bad Sectors**: Physical wear causing unreadable areas
5. **Slow Transfer Speeds**: Drives performing below USB standard specs

## Dependencies

### Frontend
- React 18
- TypeScript
- Vite
- @tauri-apps/api

### Backend (Rust)
- Tauri 2.x
- serde / serde_json
- tokio (async runtime)
- sysinfo (drive detection)
- chrono (timestamps)

## License

MIT

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Acknowledgments

Inspired by tools like:
- [f3 (Fight Flash Fraud)](https://fight-flash-fraud.readthedocs.io/)
- [H2testw](https://www.heise.de/download/product/h2testw-50539)
- [ValiDrive](https://www.grc.com/validrive.htm)
