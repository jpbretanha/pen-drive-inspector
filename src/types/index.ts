export interface DriveInfo {
  path: string;
  name: string;
  totalSize: number;
  usedSize: number;
  freeSize: number;
  fileSystem: string;
  isRemovable: boolean;
  vendor?: string;
  model?: string;
  serial?: string;
}

export interface TestProgress {
  testType: TestType;
  progress: number;
  currentOperation: string;
  bytesProcessed: number;
  totalBytes: number;
  estimatedTimeRemaining?: number;
  sectorsScanned?: number;
  totalSectors?: number;
  badSectors?: number[];
  currentSpeed?: number;
}

export type TestType =
  | "quick_scan"
  | "capacity_test"
  | "bad_sector_scan"
  | "speed_benchmark"
  | "filesystem_check"
  | "full_verification";

export type TestStatus = "idle" | "running" | "completed" | "failed" | "cancelled";

export type SectorStatus = "pending" | "good" | "bad" | "testing";

export interface SectorMapData {
  totalSectors: number;
  sectors: SectorStatus[];
  badSectorIndices: number[];
}

export interface SpeedResult {
  sequentialRead: number;
  sequentialWrite: number;
  randomRead: number;
  randomWrite: number;
  timestamp: Date;
}

export interface CapacityResult {
  reportedCapacity: number;
  actualCapacity: number;
  isFake: boolean;
  verifiedBytes: number;
  timestamp: Date;
}

export interface FileSystemResult {
  fileSystem: string;
  errors: string[];
  warnings: string[];
  isHealthy: boolean;
  timestamp: Date;
}

export interface BadSectorResult {
  totalSectors: number;
  scannedSectors: number;
  badSectors: number[];
  isHealthy: boolean;
  timestamp: Date;
}

export interface TestResults {
  driveInfo: DriveInfo;
  speed?: SpeedResult;
  capacity?: CapacityResult;
  fileSystem?: FileSystemResult;
  badSectors?: BadSectorResult;
  overallHealth: "good" | "warning" | "critical" | "unknown";
  timestamp: Date;
}
