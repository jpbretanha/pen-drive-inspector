use rand::Rng;
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use sysinfo::Disks;
use tauri::{AppHandle, Emitter};

// Shared state for test cancellation
static CANCEL_FLAG: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveInfo {
    pub path: String,
    pub name: String,
    pub total_size: u64,
    pub used_size: u64,
    pub free_size: u64,
    pub file_system: String,
    pub is_removable: bool,
    pub vendor: Option<String>,
    pub model: Option<String>,
    pub serial: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestProgress {
    pub test_type: String,
    pub progress: f64,
    pub current_operation: String,
    pub bytes_processed: u64,
    pub total_bytes: u64,
    pub estimated_time_remaining: Option<u64>,
    pub sectors_scanned: Option<u64>,
    pub total_sectors: Option<u64>,
    pub bad_sectors: Option<Vec<u64>>,
    pub current_speed: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeedResult {
    pub sequential_read: u64,
    pub sequential_write: u64,
    pub random_read: u64,
    pub random_write: u64,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapacityResult {
    pub reported_capacity: u64,
    pub actual_capacity: u64,
    pub is_fake: bool,
    pub verified_bytes: u64,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileSystemResult {
    pub file_system: String,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub is_healthy: bool,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BadSectorResult {
    pub total_sectors: u64,
    pub scanned_sectors: u64,
    pub bad_sectors: Vec<u64>,
    pub is_healthy: bool,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestResults {
    pub drive_info: DriveInfo,
    pub speed: Option<SpeedResult>,
    pub capacity: Option<CapacityResult>,
    pub file_system: Option<FileSystemResult>,
    pub bad_sectors: Option<BadSectorResult>,
    pub overall_health: String,
    pub timestamp: String,
}

fn get_timestamp() -> String {
    chrono::Utc::now().to_rfc3339()
}

#[tauri::command]
pub async fn list_drives() -> Result<Vec<DriveInfo>, String> {
    let disks = Disks::new_with_refreshed_list();
    let mut drives = Vec::new();

    for disk in disks.list() {
        // Filter for removable drives only
        if disk.is_removable() {
            let mount_point = disk.mount_point().to_string_lossy().to_string();

            // Skip system partitions
            if mount_point == "/" || mount_point.starts_with("/System") {
                continue;
            }

            let drive = DriveInfo {
                path: mount_point.clone(),
                name: disk.name().to_string_lossy().to_string(),
                total_size: disk.total_space(),
                used_size: disk.total_space() - disk.available_space(),
                free_size: disk.available_space(),
                file_system: format!("{:?}", disk.file_system()),
                is_removable: disk.is_removable(),
                vendor: None,
                model: None,
                serial: None,
            };
            drives.push(drive);
        }
    }

    Ok(drives)
}

#[tauri::command]
pub async fn get_drive_info(path: String) -> Result<DriveInfo, String> {
    let disks = Disks::new_with_refreshed_list();

    for disk in disks.list() {
        if disk.mount_point().to_string_lossy() == path {
            return Ok(DriveInfo {
                path: path.clone(),
                name: disk.name().to_string_lossy().to_string(),
                total_size: disk.total_space(),
                used_size: disk.total_space() - disk.available_space(),
                free_size: disk.available_space(),
                file_system: format!("{:?}", disk.file_system()),
                is_removable: disk.is_removable(),
                vendor: None,
                model: None,
                serial: None,
            });
        }
    }

    Err("Drive not found".to_string())
}

#[tauri::command]
pub async fn cancel_test() -> Result<(), String> {
    CANCEL_FLAG.store(true, Ordering::SeqCst);
    Ok(())
}

fn is_cancelled() -> bool {
    CANCEL_FLAG.load(Ordering::SeqCst)
}

#[tauri::command]
pub async fn start_test(
    app: AppHandle,
    drive_path: String,
    test_type: String,
) -> Result<(), String> {
    CANCEL_FLAG.store(false, Ordering::SeqCst);

    let drive_info = get_drive_info(drive_path.clone()).await?;

    // Spawn the test in a separate task
    let app_clone = app.clone();
    let drive_info_clone = drive_info.clone();
    let test_type_clone = test_type.clone();

    println!("Starting test task for: {}", test_type_clone);

    tauri::async_runtime::spawn(async move {
        println!("Inside spawned task, running test: {}", test_type_clone);

        let results = match test_type_clone.as_str() {
            "quick_scan" => {
                println!("Running quick_scan...");
                run_quick_scan(&app_clone, &drive_info_clone).await
            },
            "capacity_test" => run_capacity_test(&app_clone, &drive_info_clone).await,
            "bad_sector_scan" => run_bad_sector_scan(&app_clone, &drive_info_clone).await,
            "speed_benchmark" => run_speed_benchmark(&app_clone, &drive_info_clone).await,
            "filesystem_check" => run_filesystem_check(&app_clone, &drive_info_clone).await,
            "full_verification" => run_full_verification(&app_clone, &drive_info_clone).await,
            _ => Err("Unknown test type".to_string()),
        };

        println!("Test completed, emitting result...");

        match results {
            Ok(test_results) => {
                println!("Test succeeded, emitting results");
                if let Err(e) = app_clone.emit_to("main", "test-results", test_results) {
                    println!("Failed to emit results: {:?}", e);
                }
            }
            Err(e) => {
                println!("Test failed with error: {}", e);
                if let Err(err) = app_clone.emit_to("main", "test-error", &e) {
                    println!("Failed to emit error: {:?}", err);
                }
            }
        }
    });

    Ok(())
}

fn emit_progress(app: &AppHandle, progress: &TestProgress) {
    println!("Emitting progress: {}% - {}", progress.progress, progress.current_operation);
    // Emit to the main window specifically
    if let Err(e) = app.emit_to("main", "test-progress", progress) {
        println!("Failed to emit progress: {:?}", e);
    }
}

fn check_drive_writable(drive_path: &str) -> Result<bool, String> {
    let test_file = PathBuf::from(drive_path).join(".pen_drive_inspector_write_test");
    match std::fs::write(&test_file, b"test") {
        Ok(_) => {
            let _ = std::fs::remove_file(&test_file);
            Ok(true)
        }
        Err(e) => {
            if e.raw_os_error() == Some(30) || e.kind() == std::io::ErrorKind::ReadOnlyFilesystem
               || e.kind() == std::io::ErrorKind::PermissionDenied {
                Ok(false)
            } else {
                Err(format!("Error checking drive: {}", e))
            }
        }
    }
}

async fn run_quick_scan(app: &AppHandle, drive_info: &DriveInfo) -> Result<TestResults, String> {
    let mut progress = TestProgress {
        test_type: "quick_scan".to_string(),
        progress: 0.0,
        current_operation: "Starting quick scan...".to_string(),
        bytes_processed: 0,
        total_bytes: drive_info.total_size,
        estimated_time_remaining: Some(60),
        sectors_scanned: None,
        total_sectors: None,
        bad_sectors: None,
        current_speed: None,
    };
    emit_progress(app, &progress);

    // Check if drive is writable
    progress.current_operation = "Checking drive permissions...".to_string();
    progress.progress = 5.0;
    emit_progress(app, &progress);

    let is_writable = check_drive_writable(&drive_info.path).unwrap_or(false);

    let mut capacity_result: Option<CapacityResult> = None;
    let speed_result: Option<SpeedResult>;

    if is_writable {
        // Quick capacity spot-check (requires write)
        progress.current_operation = "Checking capacity...".to_string();
        progress.progress = 15.0;
        emit_progress(app, &progress);

        capacity_result = quick_capacity_check(drive_info).await.ok();

        if is_cancelled() {
            return Err("Test cancelled".to_string());
        }

        // Quick speed check (requires write)
        progress.current_operation = "Testing speed...".to_string();
        progress.progress = 40.0;
        emit_progress(app, &progress);

        speed_result = quick_speed_check(drive_info).await.ok();

        if is_cancelled() {
            return Err("Test cancelled".to_string());
        }
    } else {
        progress.current_operation = "Drive is read-only, skipping write tests...".to_string();
        progress.progress = 40.0;
        emit_progress(app, &progress);

        // Do read-only speed test
        speed_result = Some(read_only_speed_check(drive_info).await?);
    }

    // Quick file system check (read-only)
    progress.current_operation = "Checking file system...".to_string();
    progress.progress = 70.0;
    emit_progress(app, &progress);

    let mut fs_result = quick_filesystem_check(drive_info).await?;

    if !is_writable {
        fs_result.warnings.push("Drive is mounted read-only - write tests skipped".to_string());
    }

    if is_cancelled() {
        return Err("Test cancelled".to_string());
    }

    progress.current_operation = "Completing scan...".to_string();
    progress.progress = 100.0;
    emit_progress(app, &progress);

    // Determine overall health
    let fs_opt = Some(fs_result);
    let overall_health = determine_overall_health(&capacity_result, &speed_result, &fs_opt, &None);

    Ok(TestResults {
        drive_info: drive_info.clone(),
        speed: speed_result,
        capacity: capacity_result,
        file_system: fs_opt,
        bad_sectors: None,
        overall_health,
        timestamp: get_timestamp(),
    })
}

async fn run_capacity_test(app: &AppHandle, drive_info: &DriveInfo) -> Result<TestResults, String> {
    // Check if drive is writable first
    if !check_drive_writable(&drive_info.path).unwrap_or(false) {
        return Err("Cannot run capacity test: Drive is read-only or not writable. This test requires write access to verify the actual capacity.".to_string());
    }

    let test_dir = PathBuf::from(&drive_info.path).join(".pen_drive_inspector_test");
    std::fs::create_dir_all(&test_dir).map_err(|e| format!("Cannot create test directory: {}. Make sure the drive is writable.", e))?;

    let block_size: u64 = 4 * 1024 * 1024; // 4MB blocks
    let total_blocks = drive_info.free_size / block_size;
    let mut verified_bytes: u64 = 0;
    let mut is_fake = false;
    let mut corruption_detected_at: Option<u64> = None;

    let mut progress = TestProgress {
        test_type: "capacity_test".to_string(),
        progress: 0.0,
        current_operation: "Writing test data...".to_string(),
        bytes_processed: 0,
        total_bytes: drive_info.free_size,
        estimated_time_remaining: None,
        sectors_scanned: None,
        total_sectors: None,
        bad_sectors: None,
        current_speed: None,
    };

    let start_time = Instant::now();
    let mut test_files: Vec<PathBuf> = Vec::new();

    // Write phase - write ALL blocks to fill the drive (no artificial limit)
    // This is essential for detecting fake drives that claim more capacity than they have
    for i in 0..total_blocks {
        if is_cancelled() {
            cleanup_test_files(&test_files);
            let _ = std::fs::remove_dir(&test_dir);
            return Err("Test cancelled".to_string());
        }

        let test_file = test_dir.join(format!("test_block_{}.bin", i));
        let data = generate_test_pattern(i, block_size as usize);

        match std::fs::write(&test_file, &data) {
            Ok(_) => {
                test_files.push(test_file);
                verified_bytes += block_size;
            }
            Err(e) => {
                // Write failed - could be disk full (expected) or fake drive issue
                println!("Write failed at block {}: {}", i, e);
                break;
            }
        }

        progress.bytes_processed = verified_bytes;
        progress.progress = (i as f64 / total_blocks as f64) * 50.0;
        progress.current_operation = format!("Writing block {} of {} ({} written)...",
            i + 1, total_blocks, format_bytes_simple(verified_bytes));

        let elapsed = start_time.elapsed().as_secs_f64();
        if elapsed > 0.0 {
            progress.current_speed = Some((verified_bytes as f64 / elapsed) as u64);
            let remaining_bytes = (total_blocks - i) * block_size;
            let speed = verified_bytes as f64 / elapsed;
            if speed > 0.0 {
                progress.estimated_time_remaining = Some((remaining_bytes as f64 / speed) as u64);
            }
        }

        // Emit progress every 10 blocks to avoid too many updates
        if i % 10 == 0 {
            emit_progress(app, &progress);
        }
    }

    emit_progress(app, &progress);

    // Verify phase - read back all written blocks and compare
    progress.current_operation = "Verifying written data...".to_string();
    emit_progress(app, &progress);

    let total_files = test_files.len();
    let mut verified_read_bytes: u64 = 0;

    for (i, test_file) in test_files.iter().enumerate() {
        if is_cancelled() {
            cleanup_test_files(&test_files);
            let _ = std::fs::remove_dir(&test_dir);
            return Err("Test cancelled".to_string());
        }

        match std::fs::read(test_file) {
            Ok(read_data) => {
                let expected = generate_test_pattern(i as u64, block_size as usize);
                if read_data != expected {
                    // Data corruption detected - this is the key indicator of a fake drive
                    is_fake = true;
                    corruption_detected_at = Some(verified_read_bytes);
                    println!("Data corruption detected at block {} ({} bytes)", i, verified_read_bytes);
                    break;
                }
                verified_read_bytes += block_size;
            }
            Err(e) => {
                is_fake = true;
                corruption_detected_at = Some(verified_read_bytes);
                println!("Read error at block {}: {}", i, e);
                break;
            }
        }

        progress.progress = 50.0 + (i as f64 / total_files as f64) * 50.0;
        progress.current_operation = format!("Verifying block {} of {} ({} verified)...",
            i + 1, total_files, format_bytes_simple(verified_read_bytes));

        // Emit progress every 10 blocks
        if i % 10 == 0 {
            emit_progress(app, &progress);
        }
    }

    // Cleanup
    cleanup_test_files(&test_files);
    let _ = std::fs::remove_dir(&test_dir);

    progress.progress = 100.0;
    progress.current_operation = "Capacity test complete".to_string();
    emit_progress(app, &progress);

    // Determine actual capacity based on where corruption was detected
    let actual_capacity = if is_fake {
        corruption_detected_at.unwrap_or(verified_read_bytes)
    } else {
        drive_info.total_size
    };

    let capacity_result = CapacityResult {
        reported_capacity: drive_info.total_size,
        actual_capacity,
        is_fake,
        verified_bytes,
        timestamp: get_timestamp(),
    };

    let overall_health = if is_fake { "critical" } else { "good" }.to_string();

    Ok(TestResults {
        drive_info: drive_info.clone(),
        speed: None,
        capacity: Some(capacity_result),
        file_system: None,
        bad_sectors: None,
        overall_health,
        timestamp: get_timestamp(),
    })
}

async fn run_bad_sector_scan(app: &AppHandle, drive_info: &DriveInfo) -> Result<TestResults, String> {
    // Check if drive is writable first
    if !check_drive_writable(&drive_info.path).unwrap_or(false) {
        return Err("Cannot run bad sector scan: Drive is read-only or not writable. This test requires write access.".to_string());
    }

    let block_size: u64 = 64 * 1024; // 64KB blocks for sector testing
    let total_sectors = drive_info.free_size / block_size;
    // Sample up to 1000 sectors spread across the drive for reasonable test time
    let sample_count = total_sectors.min(1000);
    let mut bad_sectors: Vec<u64> = Vec::new();

    let mut progress = TestProgress {
        test_type: "bad_sector_scan".to_string(),
        progress: 0.0,
        current_operation: "Preparing sector scan...".to_string(),
        bytes_processed: 0,
        total_bytes: sample_count * block_size,
        estimated_time_remaining: None,
        sectors_scanned: Some(0),
        total_sectors: Some(sample_count),
        bad_sectors: Some(vec![]),
        current_speed: None,
    };
    emit_progress(app, &progress);

    let test_dir = PathBuf::from(&drive_info.path).join(".pen_drive_inspector_sector_test");
    std::fs::create_dir_all(&test_dir).map_err(|e| format!("Cannot create test directory: {}", e))?;

    let start_time = Instant::now();
    let mut test_files: Vec<PathBuf> = Vec::new();

    // Calculate step size to spread samples across the entire drive
    let step = if total_sectors > sample_count {
        total_sectors / sample_count
    } else {
        1
    };

    // Write phase - write test patterns to sampled positions
    progress.current_operation = "Writing test patterns...".to_string();
    emit_progress(app, &progress);

    for i in 0..sample_count {
        if is_cancelled() {
            cleanup_test_files(&test_files);
            let _ = std::fs::remove_dir(&test_dir);
            return Err("Test cancelled".to_string());
        }

        let sector_index = i * step;
        let test_file = test_dir.join(format!("sector_{}.bin", sector_index));

        // Generate unique pattern for this sector
        let pattern = generate_test_pattern(sector_index, block_size as usize);

        match std::fs::write(&test_file, &pattern) {
            Ok(_) => {
                test_files.push(test_file);
            }
            Err(e) => {
                // Write error indicates potential bad sector or drive full
                println!("Write error at sector {}: {}", sector_index, e);
                bad_sectors.push(sector_index);
            }
        }

        progress.sectors_scanned = Some(i + 1);
        progress.bytes_processed = (i + 1) * block_size;
        progress.progress = ((i + 1) as f64 / sample_count as f64) * 50.0;
        progress.bad_sectors = Some(bad_sectors.clone());

        let elapsed = start_time.elapsed().as_secs_f64();
        if elapsed > 0.0 {
            let speed = progress.bytes_processed as f64 / elapsed;
            progress.current_speed = Some(speed as u64);
            let remaining = (sample_count - i - 1) * block_size * 2; // *2 for read phase
            progress.estimated_time_remaining = Some((remaining as f64 / speed) as u64);
        }

        if i % 50 == 0 {
            progress.current_operation = format!("Writing sector {} of {} ({})...",
                i + 1, sample_count, format_bytes_simple(progress.bytes_processed));
            emit_progress(app, &progress);
        }
    }

    // Verify phase - read back and compare each written block
    progress.current_operation = "Verifying sectors...".to_string();
    emit_progress(app, &progress);

    for (i, test_file) in test_files.iter().enumerate() {
        if is_cancelled() {
            cleanup_test_files(&test_files);
            let _ = std::fs::remove_dir(&test_dir);
            return Err("Test cancelled".to_string());
        }

        // Extract sector index from filename
        let filename = test_file.file_name().unwrap().to_string_lossy();
        let sector_index: u64 = filename
            .trim_start_matches("sector_")
            .trim_end_matches(".bin")
            .parse()
            .unwrap_or(i as u64 * step);

        let expected = generate_test_pattern(sector_index, block_size as usize);

        match std::fs::read(test_file) {
            Ok(read_data) => {
                if read_data != expected {
                    // Data corruption - bad sector
                    println!("Data mismatch at sector {}", sector_index);
                    if !bad_sectors.contains(&sector_index) {
                        bad_sectors.push(sector_index);
                    }
                }
            }
            Err(e) => {
                // Read error - bad sector
                println!("Read error at sector {}: {}", sector_index, e);
                if !bad_sectors.contains(&sector_index) {
                    bad_sectors.push(sector_index);
                }
            }
        }

        progress.sectors_scanned = Some(sample_count + i as u64 + 1);
        progress.progress = 50.0 + ((i + 1) as f64 / test_files.len() as f64) * 50.0;
        progress.bad_sectors = Some(bad_sectors.clone());

        if i % 50 == 0 {
            progress.current_operation = format!("Verifying sector {} of {}...", i + 1, test_files.len());
            emit_progress(app, &progress);
        }
    }

    // Cleanup
    cleanup_test_files(&test_files);
    let _ = std::fs::remove_dir(&test_dir);

    progress.progress = 100.0;
    progress.current_operation = "Sector scan complete".to_string();
    emit_progress(app, &progress);

    let bad_sector_result = BadSectorResult {
        total_sectors,
        scanned_sectors: sample_count,
        bad_sectors: bad_sectors.clone(),
        is_healthy: bad_sectors.is_empty(),
        timestamp: get_timestamp(),
    };

    let overall_health = if bad_sectors.is_empty() {
        "good"
    } else if bad_sectors.len() < 10 {
        "warning"
    } else {
        "critical"
    }
    .to_string();

    Ok(TestResults {
        drive_info: drive_info.clone(),
        speed: None,
        capacity: None,
        file_system: None,
        bad_sectors: Some(bad_sector_result),
        overall_health,
        timestamp: get_timestamp(),
    })
}

async fn run_speed_benchmark(app: &AppHandle, drive_info: &DriveInfo) -> Result<TestResults, String> {
    // Check if drive is writable first
    if !check_drive_writable(&drive_info.path).unwrap_or(false) {
        return Err("Cannot run speed benchmark: Drive is read-only or not writable. This test requires write access.".to_string());
    }

    let test_file = PathBuf::from(&drive_info.path).join(".pen_drive_inspector_speed_test");
    let test_size: usize = 64 * 1024 * 1024; // 64MB test file
    let block_size: usize = 1024 * 1024; // 1MB blocks

    let mut progress = TestProgress {
        test_type: "speed_benchmark".to_string(),
        progress: 0.0,
        current_operation: "Preparing speed test...".to_string(),
        bytes_processed: 0,
        total_bytes: (test_size * 4) as u64, // Write, read, random write, random read
        estimated_time_remaining: None,
        sectors_scanned: None,
        total_sectors: None,
        bad_sectors: None,
        current_speed: None,
    };
    emit_progress(app, &progress);

    // Generate test data
    let test_data: Vec<u8> = (0..block_size).map(|i| (i % 256) as u8).collect();

    // Sequential Write Test
    progress.current_operation = "Testing sequential write...".to_string();
    emit_progress(app, &progress);

    let start = Instant::now();
    {
        let mut file = File::create(&test_file).map_err(|e| e.to_string())?;
        for i in 0..(test_size / block_size) {
            if is_cancelled() {
                let _ = std::fs::remove_file(&test_file);
                return Err("Test cancelled".to_string());
            }
            file.write_all(&test_data).map_err(|e| e.to_string())?;
            progress.bytes_processed = ((i + 1) * block_size) as u64;
            progress.progress = (i as f64 / (test_size / block_size) as f64) * 25.0;
            emit_progress(app, &progress);
        }
        file.sync_all().map_err(|e| e.to_string())?;
    }
    let seq_write_speed = (test_size as f64 / start.elapsed().as_secs_f64()) as u64;

    // Sequential Read Test
    progress.current_operation = "Testing sequential read...".to_string();
    emit_progress(app, &progress);

    let start = Instant::now();
    {
        let mut file = File::open(&test_file).map_err(|e| e.to_string())?;
        let mut buffer = vec![0u8; block_size];
        for i in 0..(test_size / block_size) {
            if is_cancelled() {
                let _ = std::fs::remove_file(&test_file);
                return Err("Test cancelled".to_string());
            }
            file.read_exact(&mut buffer).map_err(|e| e.to_string())?;
            progress.bytes_processed = (test_size + (i + 1) * block_size) as u64;
            progress.progress = 25.0 + (i as f64 / (test_size / block_size) as f64) * 25.0;
            emit_progress(app, &progress);
        }
    }
    let seq_read_speed = (test_size as f64 / start.elapsed().as_secs_f64()) as u64;

    // Random Write Test
    progress.current_operation = "Testing random write...".to_string();
    emit_progress(app, &progress);

    let random_block_size: usize = 4096; // 4KB blocks
    let random_ops = 1000;
    let start = Instant::now();
    {
        let mut file = OpenOptions::new()
            .write(true)
            .open(&test_file)
            .map_err(|e| e.to_string())?;
        let small_data: Vec<u8> = (0..random_block_size).map(|i| (i % 256) as u8).collect();
        let mut rng = rand::thread_rng();
        for i in 0..random_ops {
            if is_cancelled() {
                let _ = std::fs::remove_file(&test_file);
                return Err("Test cancelled".to_string());
            }
            let pos = rng.gen_range(0..(test_size - random_block_size)) as u64;
            file.seek(SeekFrom::Start(pos)).map_err(|e| e.to_string())?;
            file.write_all(&small_data).map_err(|e| e.to_string())?;
            progress.progress = 50.0 + (i as f64 / random_ops as f64) * 25.0;
            if i % 100 == 0 {
                emit_progress(app, &progress);
            }
        }
        file.sync_all().map_err(|e| e.to_string())?;
    }
    let random_write_speed =
        ((random_ops * random_block_size) as f64 / start.elapsed().as_secs_f64()) as u64;

    // Random Read Test
    progress.current_operation = "Testing random read...".to_string();
    emit_progress(app, &progress);

    let start = Instant::now();
    {
        let mut file = File::open(&test_file).map_err(|e| e.to_string())?;
        let mut buffer = vec![0u8; random_block_size];
        let mut rng = rand::thread_rng();
        for i in 0..random_ops {
            if is_cancelled() {
                let _ = std::fs::remove_file(&test_file);
                return Err("Test cancelled".to_string());
            }
            let pos = rng.gen_range(0..(test_size - random_block_size)) as u64;
            file.seek(SeekFrom::Start(pos)).map_err(|e| e.to_string())?;
            file.read_exact(&mut buffer).map_err(|e| e.to_string())?;
            progress.progress = 75.0 + (i as f64 / random_ops as f64) * 25.0;
            if i % 100 == 0 {
                emit_progress(app, &progress);
            }
        }
    }
    let random_read_speed =
        ((random_ops * random_block_size) as f64 / start.elapsed().as_secs_f64()) as u64;

    // Cleanup
    let _ = std::fs::remove_file(&test_file);

    progress.progress = 100.0;
    progress.current_operation = "Speed benchmark complete".to_string();
    emit_progress(app, &progress);

    let speed_result = SpeedResult {
        sequential_read: seq_read_speed,
        sequential_write: seq_write_speed,
        random_read: random_read_speed,
        random_write: random_write_speed,
        timestamp: get_timestamp(),
    };

    // Determine health based on speed
    let overall_health = if seq_write_speed < 5 * 1024 * 1024 {
        "critical"
    } else if seq_write_speed < 15 * 1024 * 1024 {
        "warning"
    } else {
        "good"
    }
    .to_string();

    Ok(TestResults {
        drive_info: drive_info.clone(),
        speed: Some(speed_result),
        capacity: None,
        file_system: None,
        bad_sectors: None,
        overall_health,
        timestamp: get_timestamp(),
    })
}

async fn run_filesystem_check(app: &AppHandle, drive_info: &DriveInfo) -> Result<TestResults, String> {
    let mut progress = TestProgress {
        test_type: "filesystem_check".to_string(),
        progress: 0.0,
        current_operation: "Analyzing file system...".to_string(),
        bytes_processed: 0,
        total_bytes: drive_info.total_size,
        estimated_time_remaining: Some(30),
        sectors_scanned: None,
        total_sectors: None,
        bad_sectors: None,
        current_speed: None,
    };
    emit_progress(app, &progress);

    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    // Check file system type
    progress.progress = 25.0;
    progress.current_operation = "Checking file system type...".to_string();
    emit_progress(app, &progress);

    let fs_type = &drive_info.file_system;

    // Check for common issues
    progress.progress = 50.0;
    progress.current_operation = "Checking for issues...".to_string();
    emit_progress(app, &progress);

    // Check free space
    let free_percent = (drive_info.free_size as f64 / drive_info.total_size as f64) * 100.0;
    if free_percent < 5.0 {
        warnings.push("Drive is almost full (less than 5% free space)".to_string());
    }

    // Check for potential fake drive indicators
    if drive_info.total_size > 2_000_000_000_000 {
        // > 2TB
        warnings.push(
            "Very large capacity reported - consider running capacity verification".to_string(),
        );
    }

    // Simulate checking directory structure
    progress.progress = 75.0;
    progress.current_operation = "Checking directory structure...".to_string();
    emit_progress(app, &progress);

    // Try to list root directory
    match std::fs::read_dir(&drive_info.path) {
        Ok(_) => {}
        Err(e) => {
            errors.push(format!("Cannot read root directory: {}", e));
        }
    }

    progress.progress = 100.0;
    progress.current_operation = "File system check complete".to_string();
    emit_progress(app, &progress);

    let fs_result = FileSystemResult {
        file_system: fs_type.clone(),
        errors: errors.clone(),
        warnings: warnings.clone(),
        is_healthy: errors.is_empty(),
        timestamp: get_timestamp(),
    };

    let overall_health = if !errors.is_empty() {
        "critical"
    } else if !warnings.is_empty() {
        "warning"
    } else {
        "good"
    }
    .to_string();

    Ok(TestResults {
        drive_info: drive_info.clone(),
        speed: None,
        capacity: None,
        file_system: Some(fs_result),
        bad_sectors: None,
        overall_health,
        timestamp: get_timestamp(),
    })
}

async fn run_full_verification(app: &AppHandle, drive_info: &DriveInfo) -> Result<TestResults, String> {
    let mut progress = TestProgress {
        test_type: "full_verification".to_string(),
        progress: 0.0,
        current_operation: "Starting full verification...".to_string(),
        bytes_processed: 0,
        total_bytes: drive_info.total_size,
        estimated_time_remaining: None,
        sectors_scanned: None,
        total_sectors: None,
        bad_sectors: None,
        current_speed: None,
    };
    emit_progress(app, &progress);

    // Run all tests
    progress.current_operation = "Running capacity test...".to_string();
    emit_progress(app, &progress);

    let capacity_result = match run_capacity_test(app, drive_info).await {
        Ok(r) => r.capacity,
        Err(_) => None,
    };

    if is_cancelled() {
        return Err("Test cancelled".to_string());
    }

    progress.progress = 33.0;
    progress.current_operation = "Running speed benchmark...".to_string();
    emit_progress(app, &progress);

    let speed_result = match run_speed_benchmark(app, drive_info).await {
        Ok(r) => r.speed,
        Err(_) => None,
    };

    if is_cancelled() {
        return Err("Test cancelled".to_string());
    }

    progress.progress = 66.0;
    progress.current_operation = "Running file system check...".to_string();
    emit_progress(app, &progress);

    let fs_result = match run_filesystem_check(app, drive_info).await {
        Ok(r) => r.file_system,
        Err(_) => None,
    };

    progress.progress = 100.0;
    progress.current_operation = "Full verification complete".to_string();
    emit_progress(app, &progress);

    let overall_health = determine_overall_health(&capacity_result, &speed_result, &fs_result, &None);

    Ok(TestResults {
        drive_info: drive_info.clone(),
        speed: speed_result,
        capacity: capacity_result,
        file_system: fs_result,
        bad_sectors: None,
        overall_health,
        timestamp: get_timestamp(),
    })
}

// Helper functions

fn generate_test_pattern(block_index: u64, size: usize) -> Vec<u8> {
    let mut data = Vec::with_capacity(size);
    let seed = block_index;
    for i in 0..size {
        data.push(((seed + i as u64) % 256) as u8);
    }
    data
}

fn cleanup_test_files(files: &[PathBuf]) {
    for file in files {
        let _ = std::fs::remove_file(file);
    }
}

fn format_bytes_simple(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    if bytes >= TB {
        format!("{:.2} TB", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

async fn quick_capacity_check(drive_info: &DriveInfo) -> Result<CapacityResult, String> {
    // Quick spot check - write and verify small amount of data
    let test_file = PathBuf::from(&drive_info.path).join(".pen_drive_inspector_quick_check");
    let test_size: usize = 10 * 1024 * 1024; // 10MB
    let test_data: Vec<u8> = (0..test_size).map(|i| (i % 256) as u8).collect();

    std::fs::write(&test_file, &test_data).map_err(|e| e.to_string())?;
    let read_data = std::fs::read(&test_file).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&test_file);

    let is_fake = read_data != test_data;

    Ok(CapacityResult {
        reported_capacity: drive_info.total_size,
        actual_capacity: if is_fake { 0 } else { drive_info.total_size },
        is_fake,
        verified_bytes: test_size as u64,
        timestamp: get_timestamp(),
    })
}

async fn quick_speed_check(drive_info: &DriveInfo) -> Result<SpeedResult, String> {
    let test_file = PathBuf::from(&drive_info.path).join(".pen_drive_inspector_speed_quick");
    let test_size: usize = 10 * 1024 * 1024; // 10MB
    let test_data: Vec<u8> = (0..test_size).map(|i| (i % 256) as u8).collect();

    // Write test
    let start = Instant::now();
    std::fs::write(&test_file, &test_data).map_err(|e| e.to_string())?;
    let write_duration = start.elapsed();
    let seq_write = (test_size as f64 / write_duration.as_secs_f64()) as u64;

    // Read test
    let start = Instant::now();
    let _ = std::fs::read(&test_file).map_err(|e| e.to_string())?;
    let read_duration = start.elapsed();
    let seq_read = (test_size as f64 / read_duration.as_secs_f64()) as u64;

    let _ = std::fs::remove_file(&test_file);

    Ok(SpeedResult {
        sequential_read: seq_read,
        sequential_write: seq_write,
        random_read: seq_read / 10, // Estimate
        random_write: seq_write / 10,
        timestamp: get_timestamp(),
    })
}

async fn read_only_speed_check(drive_info: &DriveInfo) -> Result<SpeedResult, String> {
    // Find an existing file on the drive to read for speed test
    let mut test_file: Option<PathBuf> = None;
    let mut file_size: u64 = 0;

    // Try to find a file to read
    if let Ok(entries) = std::fs::read_dir(&drive_info.path) {
        for entry in entries.flatten() {
            if let Ok(metadata) = entry.metadata() {
                if metadata.is_file() && metadata.len() > 1024 * 1024 {
                    // At least 1MB
                    test_file = Some(entry.path());
                    file_size = metadata.len().min(50 * 1024 * 1024); // Cap at 50MB
                    break;
                }
            }
        }
    }

    let seq_read = if let Some(file_path) = test_file {
        let start = Instant::now();
        let mut file = File::open(&file_path).map_err(|e| e.to_string())?;
        let mut buffer = vec![0u8; file_size as usize];
        let bytes_read = file.read(&mut buffer).map_err(|e| e.to_string())?;
        let elapsed = start.elapsed();
        if elapsed.as_secs_f64() > 0.0 {
            (bytes_read as f64 / elapsed.as_secs_f64()) as u64
        } else {
            0
        }
    } else {
        // No suitable file found, return 0
        0
    };

    Ok(SpeedResult {
        sequential_read: seq_read,
        sequential_write: 0, // Cannot test write on read-only drive
        random_read: seq_read / 10,
        random_write: 0,
        timestamp: get_timestamp(),
    })
}

async fn quick_filesystem_check(drive_info: &DriveInfo) -> Result<FileSystemResult, String> {
    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    // Basic checks
    match std::fs::read_dir(&drive_info.path) {
        Ok(_) => {}
        Err(e) => errors.push(format!("Cannot read directory: {}", e)),
    }

    let free_percent = (drive_info.free_size as f64 / drive_info.total_size as f64) * 100.0;
    if free_percent < 5.0 {
        warnings.push("Low free space".to_string());
    }

    Ok(FileSystemResult {
        file_system: drive_info.file_system.clone(),
        errors: errors.clone(),
        warnings,
        is_healthy: errors.is_empty(),
        timestamp: get_timestamp(),
    })
}

fn determine_overall_health(
    capacity: &Option<CapacityResult>,
    speed: &Option<SpeedResult>,
    fs: &Option<FileSystemResult>,
    bad_sectors: &Option<BadSectorResult>,
) -> String {
    let mut is_critical = false;
    let mut is_warning = false;

    if let Some(cap) = capacity {
        if cap.is_fake {
            is_critical = true;
        }
    }

    if let Some(spd) = speed {
        if spd.sequential_write < 5 * 1024 * 1024 {
            is_critical = true;
        } else if spd.sequential_write < 15 * 1024 * 1024 {
            is_warning = true;
        }
    }

    if let Some(f) = fs {
        if !f.errors.is_empty() {
            is_critical = true;
        } else if !f.warnings.is_empty() {
            is_warning = true;
        }
    }

    if let Some(bs) = bad_sectors {
        if bs.bad_sectors.len() > 10 {
            is_critical = true;
        } else if !bs.bad_sectors.is_empty() {
            is_warning = true;
        }
    }

    if is_critical {
        "critical".to_string()
    } else if is_warning {
        "warning".to_string()
    } else {
        "good".to_string()
    }
}
