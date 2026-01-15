import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { DriveSelector } from "./components/DriveSelector";
import { TestProgress } from "./components/TestProgress";
import { ResultsDashboard } from "./components/ResultsDashboard";
import type {
  DriveInfo,
  TestProgress as TestProgressType,
  TestResults,
  TestStatus,
  TestType,
} from "./types";

type UnlistenFn = () => void;

function App() {
  const [selectedDrive, setSelectedDrive] = useState<DriveInfo | null>(null);
  const [selectedTestType, setSelectedTestType] = useState<TestType>("quick_scan");
  const [testStatus, setTestStatus] = useState<TestStatus>("idle");
  const [progress, setProgress] = useState<TestProgressType | null>(null);
  const [results, setResults] = useState<TestResults | null>(null);
  const [error, setError] = useState<string | null>(null);

  const unlistenRefs = useRef<UnlistenFn[]>([]);

  // Set up event listeners on mount
  useEffect(() => {
    console.log("Setting up event listeners...");

    let mounted = true;

    const setup = async () => {
      try {
        const unlisten1 = await listen<TestProgressType>("test-progress", (event) => {
          console.log("Progress event received:", event.payload);
          if (mounted) {
            setProgress(event.payload);
            setError(null);
          }
        });
        unlistenRefs.current.push(unlisten1);

        const unlisten2 = await listen<TestResults>("test-results", (event) => {
          console.log("Results event received:", event.payload);
          if (mounted) {
            setResults(event.payload);
            setTestStatus("completed");
            setProgress(null);
          }
        });
        unlistenRefs.current.push(unlisten2);

        const unlisten3 = await listen<string>("test-error", (event) => {
          console.log("Error event received:", event.payload);
          if (mounted) {
            setError(event.payload);
            setTestStatus("failed");
            setProgress(null);
          }
        });
        unlistenRefs.current.push(unlisten3);

        console.log("All event listeners registered successfully");
      } catch (err) {
        console.error("Failed to set up listeners:", err);
      }
    };

    setup();

    return () => {
      mounted = false;
      unlistenRefs.current.forEach(fn => fn());
      unlistenRefs.current = [];
    };
  }, []);

  const handleStartTest = useCallback(async () => {
    if (!selectedDrive) return;

    setTestStatus("running");
    setProgress(null);
    setResults(null);
    setError(null);

    try {
      console.log("Starting test:", selectedTestType, "on", selectedDrive.path);
      await invoke("start_test", {
        drivePath: selectedDrive.path,
        testType: selectedTestType
      });
      console.log("Test command sent successfully");
    } catch (err) {
      console.error("Test failed:", err);
      setTestStatus("failed");
      setError(String(err));
    }
  }, [selectedDrive, selectedTestType]);

  const handleCancelTest = useCallback(async () => {
    try {
      await invoke("cancel_test");
      setTestStatus("cancelled");
      setProgress(null);
    } catch (err) {
      console.error("Failed to cancel test:", err);
    }
  }, []);

  const handleExportReport = useCallback(() => {
    if (!results) return;

    const report = JSON.stringify(results, null, 2);
    const blob = new Blob([report], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `pen-drive-report-${new Date().toISOString().slice(0, 10)}.json`;
    a.click();
    URL.revokeObjectURL(url);
  }, [results]);

  const isTestRunning = testStatus === "running";

  return (
    <div className="app">
      <header className="app-header">
        <h1>Pen Drive Inspector</h1>
        <p>Detect fake drives, bad sectors, and performance issues</p>
      </header>

      <main className="main-content">
        <aside>
          <DriveSelector
            selectedDrive={selectedDrive}
            onSelectDrive={setSelectedDrive}
            selectedTestType={selectedTestType}
            onSelectTestType={setSelectedTestType}
            onStartTest={handleStartTest}
            isTestRunning={isTestRunning}
          />
        </aside>

        <section>
          {error && (
            <div className="card" style={{ marginBottom: "20px", borderColor: "#ef4444" }}>
              <div style={{ color: "#ef4444", padding: "12px" }}>
                <strong>Error:</strong> {error}
              </div>
            </div>
          )}
          {isTestRunning ? (
            <TestProgress progress={progress} onCancel={handleCancelTest} isRunning={true} />
          ) : (
            <ResultsDashboard results={results} onExport={handleExportReport} />
          )}
        </section>
      </main>
    </div>
  );
}

export default App;
