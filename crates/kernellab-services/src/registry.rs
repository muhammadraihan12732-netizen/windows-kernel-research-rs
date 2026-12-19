//! Service registry shared by every Tauri command.

use std::path::PathBuf;

use kernellab_contracts::DashboardSnapshot;

use crate::audit::AuditService;
use crate::dashboard;
use crate::driver_inventory::DriverInventoryService;
use crate::evidence::EvidenceService;
use crate::findings::FindingsService;
use crate::integrity::IntegrityService;
use crate::ioctl::IoctlService;
use crate::memory_forensics::MemoryForensicsService;
use crate::reports::ReportsService;
use crate::settings::SettingsService;

/// Owns all long-lived services. Commands are stateless and read this registry
/// from Tauri state.
pub struct ServiceRegistry {
    pub audit: AuditService,
    pub settings: SettingsService,
    pub ioctl: IoctlService,
    pub drivers: DriverInventoryService,
    pub integrity: IntegrityService,
    pub memory: MemoryForensicsService,
    pub evidence: EvidenceService,
    pub findings: FindingsService,
    pub reports: ReportsService,
}

impl ServiceRegistry {
    pub fn new(settings_path: Option<PathBuf>) -> Self {
        Self {
            audit: AuditService::default(),
            settings: SettingsService::new(settings_path),
            ioctl: IoctlService,
            drivers: DriverInventoryService::new(),
            integrity: IntegrityService,
            memory: MemoryForensicsService::new(),
            evidence: EvidenceService::new(),
            findings: FindingsService::new(),
            reports: ReportsService::new(),
        }
    }

    pub fn dashboard(
        &self,
        running_jobs: usize,
        completed_jobs: usize,
        failed_jobs: usize,
    ) -> DashboardSnapshot {
        let findings = self.findings.all();
        let current = self.drivers.current_raw();
        let driver_count = current
            .as_ref()
            .map(|inventory| inventory.driver_count())
            .unwrap_or(0);
        let last_inventory_at = current.map(|inventory| inventory.collected_at_utc);
        let last_analysis_at = self.memory.last().map(|analysis| analysis.generated_at);

        dashboard::snapshot(
            &findings,
            running_jobs,
            completed_jobs,
            failed_jobs,
            driver_count,
            self.evidence.len(),
            last_inventory_at,
            last_analysis_at,
        )
    }
}

impl Default for ServiceRegistry {
    fn default() -> Self {
        Self::new(None)
    }
}
