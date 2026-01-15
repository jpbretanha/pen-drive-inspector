import { useMemo } from "react";
import type { TestProgress as TestProgressType, SectorMapData, SectorStatus } from "../types";
import { formatBytes, formatSpeed, formatTime } from "../hooks/useTauriCommands";

interface TestProgressProps {
  progress: TestProgressType | null;
  onCancel: () => void;
  isRunning?: boolean;
}

const TEST_TYPE_LABELS: Record<string, string> = {
  quick_scan: "Quick Scan",
  capacity_test: "Capacity Verification",
  bad_sector_scan: "Bad Sector Scan",
  speed_benchmark: "Speed Benchmark",
  filesystem_check: "File System Check",
  full_verification: "Full Verification",
};

export function TestProgress({ progress, onCancel, isRunning }: TestProgressProps) {
  if (!progress) {
    if (isRunning) {
      // Test is running but no progress received yet
      return (
        <div className="card">
          <div className="progress-section">
            <div className="progress-header">
              <h3>Starting Test...</h3>
              <button className="btn btn-secondary" onClick={onCancel}>
                Cancel
              </button>
            </div>
            <div>
              <div
                style={{
                  display: "flex",
                  justifyContent: "space-between",
                  marginBottom: "8px",
                  fontSize: "0.9rem",
                }}
              >
                <span>Initializing...</span>
                <span>0%</span>
              </div>
              <div className="progress-bar-container">
                <div className="progress-bar" style={{ width: "0%" }} />
              </div>
            </div>
          </div>
        </div>
      );
    }
    return (
      <div className="card">
        <div className="empty-state">
          <div className="empty-state-icon">&#128190;</div>
          <h3>No Test Running</h3>
          <p>Select a drive and start a test to see progress</p>
        </div>
      </div>
    );
  }

  const sectorMapData = useMemo((): SectorMapData | null => {
    if (!progress.totalSectors || progress.totalSectors === 0) return null;

    const displaySectors = Math.min(progress.totalSectors, 500);
    const ratio = progress.totalSectors / displaySectors;
    const scannedDisplay = Math.floor((progress.sectorsScanned || 0) / ratio);

    const sectors: SectorStatus[] = [];
    const badSet = new Set(progress.badSectors?.map((s) => Math.floor(s / ratio)) || []);

    for (let i = 0; i < displaySectors; i++) {
      if (badSet.has(i)) {
        sectors.push("bad");
      } else if (i < scannedDisplay) {
        sectors.push("good");
      } else if (i === scannedDisplay) {
        sectors.push("testing");
      } else {
        sectors.push("pending");
      }
    }

    return {
      totalSectors: displaySectors,
      sectors,
      badSectorIndices: progress.badSectors || [],
    };
  }, [progress.totalSectors, progress.sectorsScanned, progress.badSectors]);

  return (
    <div className="card">
      <div className="progress-section">
        <div className="progress-header">
          <h3>{TEST_TYPE_LABELS[progress.testType] || "Testing"}</h3>
          <button className="btn btn-secondary" onClick={onCancel}>
            Cancel
          </button>
        </div>

        <div>
          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              marginBottom: "8px",
              fontSize: "0.9rem",
            }}
          >
            <span>{progress.currentOperation}</span>
            <span>{progress.progress.toFixed(1)}%</span>
          </div>
          <div className="progress-bar-container">
            <div
              className="progress-bar"
              style={{ width: `${progress.progress}%` }}
            />
          </div>
        </div>

        <div className="progress-stats">
          <div className="progress-stat">
            <div className="progress-stat-value">
              {formatBytes(progress.bytesProcessed)}
            </div>
            <div className="progress-stat-label">Processed</div>
          </div>
          <div className="progress-stat">
            <div className="progress-stat-value">
              {progress.currentSpeed ? formatSpeed(progress.currentSpeed) : "--"}
            </div>
            <div className="progress-stat-label">Speed</div>
          </div>
          <div className="progress-stat">
            <div className="progress-stat-value">
              {progress.estimatedTimeRemaining
                ? formatTime(progress.estimatedTimeRemaining)
                : "--"}
            </div>
            <div className="progress-stat-label">Remaining</div>
          </div>
        </div>

        {sectorMapData && (
          <div className="sector-map-container">
            <h3>Sector Map</h3>
            <div className="sector-map">
              {sectorMapData.sectors.map((status, index) => (
                <div key={index} className={`sector ${status}`} />
              ))}
            </div>
            <div className="sector-map-legend">
              <div className="legend-item">
                <div className="legend-color" style={{ backgroundColor: "#4ade80" }} />
                <span>Good</span>
              </div>
              <div className="legend-item">
                <div className="legend-color" style={{ backgroundColor: "#ef4444" }} />
                <span>Bad</span>
              </div>
              <div className="legend-item">
                <div className="legend-color" style={{ backgroundColor: "#fbbf24" }} />
                <span>Testing</span>
              </div>
              <div className="legend-item">
                <div className="legend-color" style={{ backgroundColor: "#3a3a4a" }} />
                <span>Pending</span>
              </div>
            </div>
            {progress.badSectors && progress.badSectors.length > 0 && (
              <div style={{ marginTop: "12px", color: "#ef4444", fontSize: "0.85rem" }}>
                Bad sectors found: {progress.badSectors.length}
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
}
