import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef } from "react";
import type { DriveInfo, TestProgress, TestResults, TestType } from "../types";

export function useTauriCommands() {
  const unlistenRef = useRef<UnlistenFn | null>(null);

  const listDrives = useCallback(async (): Promise<DriveInfo[]> => {
    try {
      return await invoke<DriveInfo[]>("list_drives");
    } catch (error) {
      console.error("Failed to list drives:", error);
      return [];
    }
  }, []);

  const getDriveInfo = useCallback(async (path: string): Promise<DriveInfo | null> => {
    try {
      return await invoke<DriveInfo>("get_drive_info", { path });
    } catch (error) {
      console.error("Failed to get drive info:", error);
      return null;
    }
  }, []);

  const startTest = useCallback(async (
    drivePath: string,
    testType: TestType
  ): Promise<void> => {
    try {
      await invoke("start_test", { drivePath, testType });
    } catch (error) {
      console.error("Failed to start test:", error);
      throw error;
    }
  }, []);

  const cancelTest = useCallback(async (): Promise<void> => {
    try {
      await invoke("cancel_test");
    } catch (error) {
      console.error("Failed to cancel test:", error);
      throw error;
    }
  }, []);

  const subscribeToProgress = useCallback(
    async (callback: (progress: TestProgress) => void): Promise<void> => {
      if (unlistenRef.current) {
        unlistenRef.current();
      }
      unlistenRef.current = await listen<TestProgress>("test-progress", (event) => {
        callback(event.payload);
      });
    },
    []
  );

  const subscribeToResults = useCallback(
    async (callback: (results: TestResults) => void): Promise<UnlistenFn> => {
      return await listen<TestResults>("test-results", (event) => {
        callback(event.payload);
      });
    },
    []
  );

  useEffect(() => {
    return () => {
      if (unlistenRef.current) {
        unlistenRef.current();
      }
    };
  }, []);

  return {
    listDrives,
    getDriveInfo,
    startTest,
    cancelTest,
    subscribeToProgress,
    subscribeToResults,
  };
}

export function formatBytes(bytes: number): string {
  if (bytes === 0) return "0 B";
  const k = 1024;
  const sizes = ["B", "KB", "MB", "GB", "TB"];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + " " + sizes[i];
}

export function formatSpeed(bytesPerSecond: number): string {
  return formatBytes(bytesPerSecond) + "/s";
}

export function formatTime(seconds: number): string {
  if (seconds < 60) return `${Math.round(seconds)}s`;
  if (seconds < 3600) {
    const mins = Math.floor(seconds / 60);
    const secs = Math.round(seconds % 60);
    return `${mins}m ${secs}s`;
  }
  const hours = Math.floor(seconds / 3600);
  const mins = Math.floor((seconds % 3600) / 60);
  return `${hours}h ${mins}m`;
}
