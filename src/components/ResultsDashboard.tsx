import type { TestResults } from "../types";
import { formatBytes, formatSpeed } from "../hooks/useTauriCommands";

interface ResultsDashboardProps {
  results: TestResults | null;
  onExport: () => void;
}

const HEALTH_LABELS = {
  good: "HEALTHY",
  warning: "WARNING",
  critical: "CRITICAL",
  unknown: "UNKNOWN",
};

export function ResultsDashboard({ results, onExport }: ResultsDashboardProps) {
  if (!results) {
    return (
      <div className="card">
        <div className="empty-state">
          <div className="empty-state-icon">&#128202;</div>
          <h3>No Results Yet</h3>
          <p>Run a test to see detailed results here</p>
        </div>
      </div>
    );
  }

  const getCapacityStatus = () => {
    if (!results.capacity) return null;
    if (results.capacity.isFake) return "danger";
    const ratio = results.capacity.actualCapacity / results.capacity.reportedCapacity;
    if (ratio < 0.95) return "warning";
    return "success";
  };

  const getSectorStatus = () => {
    if (!results.badSectors) return null;
    if (results.badSectors.badSectors.length > 10) return "danger";
    if (results.badSectors.badSectors.length > 0) return "warning";
    return "success";
  };

  const getSpeedStatus = () => {
    if (!results.speed) return null;
    // USB 2.0 minimum reasonable speed: 10 MB/s
    if (results.speed.sequentialWrite < 5 * 1024 * 1024) return "danger";
    if (results.speed.sequentialWrite < 15 * 1024 * 1024) return "warning";
    return "success";
  };

  const getFsStatus = () => {
    if (!results.fileSystem) return null;
    if (results.fileSystem.errors.length > 0) return "danger";
    if (results.fileSystem.warnings.length > 0) return "warning";
    return "success";
  };

  return (
    <div className="card">
      <div className="card-header">
        <h2>Test Results</h2>
        <button className="btn btn-secondary" onClick={onExport}>
          Export Report
        </button>
      </div>

      <div className="results-dashboard">
        <div className="health-indicator">
          <span>Overall Health:</span>
          <span className={`health-badge ${results.overallHealth}`}>
            {HEALTH_LABELS[results.overallHealth]}
          </span>
        </div>

        <div className="results-summary">
          {results.capacity && (
            <div className={`result-card ${getCapacityStatus()}`}>
              <div className="result-card-icon">
                {results.capacity.isFake ? "\u26A0" : "\u2713"}
              </div>
              <div className="result-card-value">
                {results.capacity.isFake ? "FAKE" : "GENUINE"}
              </div>
              <div className="result-card-label">Capacity</div>
            </div>
          )}

          {results.badSectors && (
            <div className={`result-card ${getSectorStatus()}`}>
              <div className="result-card-icon">
                {results.badSectors.badSectors.length === 0 ? "\u2713" : "\u2717"}
              </div>
              <div className="result-card-value">
                {results.badSectors.badSectors.length}
              </div>
              <div className="result-card-label">Bad Sectors</div>
            </div>
          )}

          {results.speed && (
            <div className={`result-card ${getSpeedStatus()}`}>
              <div className="result-card-icon">{"\u21C5"}</div>
              <div className="result-card-value">
                {formatSpeed(results.speed.sequentialWrite).replace("/s", "")}
              </div>
              <div className="result-card-label">Write Speed</div>
            </div>
          )}

          {results.fileSystem && (
            <div className={`result-card ${getFsStatus()}`}>
              <div className="result-card-icon">
                {results.fileSystem.isHealthy ? "\u2713" : "\u26A0"}
              </div>
              <div className="result-card-value">
                {results.fileSystem.errors.length === 0 ? "OK" : "ERRORS"}
              </div>
              <div className="result-card-label">File System</div>
            </div>
          )}
        </div>

        {/* Drive Info Section */}
        <div className="details-section">
          <h3>Drive Information</h3>
          <div className="details-grid">
            <div className="detail-item">
              <span className="detail-label">Name</span>
              <span className="detail-value">{results.driveInfo.name || "N/A"}</span>
            </div>
            <div className="detail-item">
              <span className="detail-label">Path</span>
              <span className="detail-value">{results.driveInfo.path}</span>
            </div>
            <div className="detail-item">
              <span className="detail-label">Total Size</span>
              <span className="detail-value">
                {formatBytes(results.driveInfo.totalSize)}
              </span>
            </div>
            <div className="detail-item">
              <span className="detail-label">File System</span>
              <span className="detail-value">{results.driveInfo.fileSystem}</span>
            </div>
            {results.driveInfo.vendor && (
              <div className="detail-item">
                <span className="detail-label">Vendor</span>
                <span className="detail-value">{results.driveInfo.vendor}</span>
              </div>
            )}
            {results.driveInfo.serial && (
              <div className="detail-item">
                <span className="detail-label">Serial</span>
                <span className="detail-value">{results.driveInfo.serial}</span>
              </div>
            )}
          </div>
        </div>

        {/* Capacity Details */}
        {results.capacity && (
          <div className="details-section">
            <h3>Capacity Test Results</h3>
            <div className="details-grid">
              <div className="detail-item">
                <span className="detail-label">Reported Capacity</span>
                <span className="detail-value">
                  {formatBytes(results.capacity.reportedCapacity)}
                </span>
              </div>
              <div className="detail-item">
                <span className="detail-label">Actual Capacity</span>
                <span className="detail-value">
                  {formatBytes(results.capacity.actualCapacity)}
                </span>
              </div>
              <div className="detail-item">
                <span className="detail-label">Verified</span>
                <span className="detail-value">
                  {formatBytes(results.capacity.verifiedBytes)}
                </span>
              </div>
              <div className="detail-item">
                <span className="detail-label">Status</span>
                <span
                  className="detail-value"
                  style={{
                    color: results.capacity.isFake ? "#ef4444" : "#4ade80",
                  }}
                >
                  {results.capacity.isFake ? "FAKE DRIVE DETECTED" : "Capacity Verified"}
                </span>
              </div>
            </div>
          </div>
        )}

        {/* Speed Details */}
        {results.speed && (
          <div className="details-section">
            <h3>Speed Benchmark Results</h3>
            <div className="details-grid">
              <div className="detail-item">
                <span className="detail-label">Sequential Read</span>
                <span className="detail-value">
                  {formatSpeed(results.speed.sequentialRead)}
                </span>
              </div>
              <div className="detail-item">
                <span className="detail-label">Sequential Write</span>
                <span className="detail-value">
                  {formatSpeed(results.speed.sequentialWrite)}
                </span>
              </div>
              <div className="detail-item">
                <span className="detail-label">Random Read</span>
                <span className="detail-value">
                  {formatSpeed(results.speed.randomRead)}
                </span>
              </div>
              <div className="detail-item">
                <span className="detail-label">Random Write</span>
                <span className="detail-value">
                  {formatSpeed(results.speed.randomWrite)}
                </span>
              </div>
            </div>
          </div>
        )}

        {/* File System Details */}
        {results.fileSystem && (
          <div className="details-section">
            <h3>File System Analysis</h3>
            <div className="details-grid">
              <div className="detail-item">
                <span className="detail-label">Type</span>
                <span className="detail-value">{results.fileSystem.fileSystem}</span>
              </div>
              <div className="detail-item">
                <span className="detail-label">Status</span>
                <span
                  className="detail-value"
                  style={{
                    color: results.fileSystem.isHealthy ? "#4ade80" : "#ef4444",
                  }}
                >
                  {results.fileSystem.isHealthy ? "Healthy" : "Issues Found"}
                </span>
              </div>
            </div>
            {results.fileSystem.errors.length > 0 && (
              <div style={{ marginTop: "12px" }}>
                <span
                  style={{ color: "#ef4444", fontWeight: 600, fontSize: "0.85rem" }}
                >
                  Errors:
                </span>
                <ul style={{ marginTop: "4px", paddingLeft: "16px", fontSize: "0.85rem" }}>
                  {results.fileSystem.errors.map((error, i) => (
                    <li key={i} style={{ color: "#ef4444" }}>
                      {error}
                    </li>
                  ))}
                </ul>
              </div>
            )}
            {results.fileSystem.warnings.length > 0 && (
              <div style={{ marginTop: "12px" }}>
                <span
                  style={{ color: "#fbbf24", fontWeight: 600, fontSize: "0.85rem" }}
                >
                  Warnings:
                </span>
                <ul style={{ marginTop: "4px", paddingLeft: "16px", fontSize: "0.85rem" }}>
                  {results.fileSystem.warnings.map((warning, i) => (
                    <li key={i} style={{ color: "#fbbf24" }}>
                      {warning}
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        )}

        {/* Bad Sector Details */}
        {results.badSectors && results.badSectors.badSectors.length > 0 && (
          <div className="details-section">
            <h3>Bad Sectors</h3>
            <p style={{ fontSize: "0.85rem", color: "#ef4444", marginBottom: "8px" }}>
              {results.badSectors.badSectors.length} bad sector(s) found
            </p>
            <div
              style={{
                fontSize: "0.8rem",
                color: "#a0a0a0",
                fontFamily: "monospace",
                maxHeight: "100px",
                overflow: "auto",
              }}
            >
              Sectors: {results.badSectors.badSectors.slice(0, 50).join(", ")}
              {results.badSectors.badSectors.length > 50 && "..."}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
