import { useEffect, useState } from "react";
import type { DriveInfo, TestType } from "../types";
import { formatBytes, useTauriCommands } from "../hooks/useTauriCommands";

interface DriveSelectorProps {
  selectedDrive: DriveInfo | null;
  onSelectDrive: (drive: DriveInfo) => void;
  selectedTestType: TestType;
  onSelectTestType: (type: TestType) => void;
  onStartTest: () => void;
  isTestRunning: boolean;
}

const TEST_MODES: { type: TestType; title: string; description: string }[] = [
  {
    type: "quick_scan",
    title: "Quick Scan",
    description: "Fast health check (1-5 min)",
  },
  {
    type: "capacity_test",
    title: "Capacity Test",
    description: "Detect fake drives",
  },
  {
    type: "bad_sector_scan",
    title: "Sector Scan",
    description: "Find bad sectors",
  },
  {
    type: "speed_benchmark",
    title: "Speed Test",
    description: "Benchmark read/write",
  },
  {
    type: "filesystem_check",
    title: "File System",
    description: "Check for errors",
  },
  {
    type: "full_verification",
    title: "Full Verify",
    description: "Complete test (slow)",
  },
];

export function DriveSelector({
  selectedDrive,
  onSelectDrive,
  selectedTestType,
  onSelectTestType,
  onStartTest,
  isTestRunning,
}: DriveSelectorProps) {
  const [drives, setDrives] = useState<DriveInfo[]>([]);
  const [isLoading, setIsLoading] = useState(true);
  const { listDrives } = useTauriCommands();

  const refreshDrives = async () => {
    setIsLoading(true);
    try {
      const driveList = await listDrives();
      setDrives(driveList);
    } finally {
      setIsLoading(false);
    }
  };

  useEffect(() => {
    refreshDrives();
    // Refresh every 5 seconds
    const interval = setInterval(refreshDrives, 5000);
    return () => clearInterval(interval);
  }, []);

  return (
    <div className="card">
      <div className="card-header">
        <h2>Select Drive</h2>
        <button
          className="btn-icon"
          onClick={refreshDrives}
          disabled={isLoading}
          title="Refresh drives"
        >
          {isLoading ? "..." : "\u21BB"}
        </button>
      </div>

      <div className="drive-list">
        {drives.length === 0 ? (
          <div className="empty-state">
            <p>No removable drives detected</p>
            <p style={{ fontSize: "0.8rem", marginTop: "8px" }}>
              Insert a USB drive and click refresh
            </p>
          </div>
        ) : (
          drives.map((drive) => (
            <div
              key={drive.path}
              className={`drive-item ${selectedDrive?.path === drive.path ? "selected" : ""}`}
              onClick={() => !isTestRunning && onSelectDrive(drive)}
            >
              <div className="drive-item-name">{drive.name || "USB Drive"}</div>
              <div className="drive-item-path">{drive.path}</div>
              <div className="drive-item-info">
                <span className="drive-item-size">
                  {formatBytes(drive.totalSize)}
                </span>
                <span className="drive-item-fs">{drive.fileSystem}</span>
              </div>
            </div>
          ))
        )}
      </div>

      {selectedDrive && (
        <div className="test-controls">
          <h3 style={{ fontSize: "0.9rem", marginBottom: "8px" }}>Test Mode</h3>
          <div className="test-mode-selector">
            {TEST_MODES.map((mode) => (
              <button
                key={mode.type}
                className={`test-mode-btn ${selectedTestType === mode.type ? "selected" : ""}`}
                onClick={() => !isTestRunning && onSelectTestType(mode.type)}
                disabled={isTestRunning}
              >
                <div className="test-mode-btn-title">{mode.title}</div>
                <div className="test-mode-btn-desc">{mode.description}</div>
              </button>
            ))}
          </div>

          <button
            className="btn btn-primary"
            onClick={onStartTest}
            disabled={isTestRunning}
            style={{ marginTop: "12px" }}
          >
            {isTestRunning ? "Test Running..." : "Start Test"}
          </button>
        </div>
      )}
    </div>
  );
}
