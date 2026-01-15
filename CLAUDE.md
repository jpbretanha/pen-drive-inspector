# CLAUDE.md - Project Context for AI Assistance

This file provides context for AI assistants working on the Pen Drive Inspector project.

## Project Overview

Pen Drive Inspector is a cross-platform desktop application for detecting fake, corrupted, or problematic USB flash drives. It uses Tauri 2.x (Rust backend) with a React/TypeScript frontend.

## Tech Stack

- **Backend**: Rust via Tauri 2.x commands
- **Frontend**: React 18 + TypeScript + Vite
- **Desktop Framework**: Tauri 2.x (not Electron)
- **Platforms**: macOS and Windows

## Key Files and Their Purposes

### Backend (Rust)

- `src-tauri/src/commands/mod.rs` - **Main backend logic**. Contains all Tauri commands:
  - `list_drives()` - Detects removable USB drives
  - `get_drive_info()` - Gets detailed drive information
  - `start_test()` - Initiates drive testing (spawns async task)
  - `cancel_test()` - Cancels running test
  - Test implementations: `run_quick_scan()`, `run_capacity_test()`, `run_bad_sector_scan()`, `run_speed_test()`

- `src-tauri/src/lib.rs` - Tauri plugin setup and command registration
- `src-tauri/src/main.rs` - Application entry point
- `src-tauri/tauri.conf.json` - Tauri configuration (window settings, build config)
- `src-tauri/capabilities/default.json` - Tauri 2.x permissions/capabilities

### Frontend (React/TypeScript)

- `src/App.tsx` - Main React component, event listeners setup, state management
- `src/components/DriveSelector.tsx` - Drive selection and test type UI
- `src/components/TestProgress.tsx` - Progress visualization with sector map
- `src/components/ResultsDashboard.tsx` - Test results display
- `src/hooks/useTauriCommands.ts` - Tauri IPC hooks and utility functions
- `src/types/index.ts` - TypeScript type definitions matching Rust structs

## Important Patterns

### Event Communication (Rust → JavaScript)

Events are emitted from Rust using targeted emission:
```rust
app_handle.emit_to("main", "test-progress", &progress)?;
```

Frontend listens using:
```typescript
import { listen } from "@tauri-apps/api/event";
await listen<TestProgress>("test-progress", (event) => {
  // handle event.payload
});
```

The window label "main" is defined in `tauri.conf.json`.

### Async Test Execution

Tests run in background threads via `tauri::async_runtime::spawn()` to avoid blocking the UI. Progress is reported via events.

### Type Synchronization

Rust structs with `#[derive(Serialize)]` must match TypeScript interfaces in `src/types/index.ts`:
- `DriveInfo`
- `TestProgress`
- `TestResults`
- `CapacityResult`
- `BadSectorResult`
- `SpeedResult`

## Common Development Tasks

### Running in Development
```bash
npm run tauri dev
```

### Building for Production
```bash
npm run tauri build
```

### Adding a New Tauri Command

1. Add the function in `src-tauri/src/commands/mod.rs` with `#[tauri::command]`
2. Register it in `src-tauri/src/lib.rs` in the `invoke_handler`
3. Call from frontend using `invoke("command_name", { args })`

### Adding a New Event

1. Emit from Rust: `app_handle.emit_to("main", "event-name", &payload)?;`
2. Listen in React: `await listen<PayloadType>("event-name", callback)`

## Known Gotchas

1. **Tauri 2.x Capabilities**: Events require proper capabilities in `src-tauri/capabilities/default.json`

2. **Event Targeting**: Use `emit_to("main", ...)` not global `emit()` for reliable delivery

3. **Async Runtime**: Use `tauri::async_runtime::spawn()` not `tokio::spawn()` for Tauri compatibility

4. **Read-Only Drives**: Some drives mount as read-only. The code checks `check_drive_writable()` before write tests.

5. **Platform Differences**: Drive detection uses `sysinfo` crate, but paths differ:
   - macOS: `/Volumes/DriveName`
   - Windows: `E:\`, `F:\`, etc.

## Test Data Structures

```typescript
interface TestProgress {
  phase: string;
  percentage: number;
  current_block: number;
  total_blocks: number;
  bytes_processed: number;
  total_bytes: number;
  speed_mbps: number;
  eta_seconds: number;
  sector_status: string[]; // "pending" | "good" | "bad"
}

interface TestResults {
  drive_path: string;
  test_type: string;
  started_at: string;
  completed_at: string;
  duration_seconds: number;
  overall_status: "passed" | "warning" | "failed";
  capacity_result?: CapacityResult;
  bad_sector_result?: BadSectorResult;
  speed_result?: SpeedResult;
}
```

## Debugging Tips

1. **Rust logs**: Use `println!()` - output appears in terminal running `tauri dev`
2. **Frontend logs**: Use `console.log()` - appears in browser devtools (right-click → Inspect)
3. **Event flow**: Add logging at emit and receive points to trace communication issues
