//! Device object metadata and access policy simulator.

use std::error::Error;
use std::fmt;

use ioctl_core::{Access, IoctlCode};

use crate::irp::RequestorMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenHandleAccess {
    pub read: bool,
    pub write: bool,
    pub authenticated: bool,
}

impl OpenHandleAccess {
    pub const fn read_only() -> Self {
        Self {
            read: true,
            write: false,
            authenticated: true,
        }
    }

    pub const fn write_only() -> Self {
        Self {
            read: false,
            write: true,
            authenticated: true,
        }
    }

    pub const fn read_write() -> Self {
        Self {
            read: true,
            write: true,
            authenticated: true,
        }
    }

    pub const fn unauthenticated_read_only() -> Self {
        Self {
            read: true,
            write: false,
            authenticated: false,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DeviceSecurityPolicy {
    pub allow_user_mode: bool,
    pub allow_kernel_mode: bool,
    pub require_authenticated_client: bool,
}

impl Default for DeviceSecurityPolicy {
    fn default() -> Self {
        Self {
            allow_user_mode: true,
            allow_kernel_mode: true,
            require_authenticated_client: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DeviceObject {
    pub name: String,
    pub device_type: u16,
    pub security_policy: DeviceSecurityPolicy,
}

impl DeviceObject {
    pub fn new(
        name: impl Into<String>,
        device_type: u16,
        security_policy: DeviceSecurityPolicy,
    ) -> Self {
        Self {
            name: name.into(),
            device_type,
            security_policy,
        }
    }

    /// Memeriksa kecocokan device type, requestor mode,
    /// access bits, dan kebijakan autentikasi simulator.
    pub fn authorize_ioctl(
        &self,
        code: &IoctlCode,
        requestor_mode: RequestorMode,
        handle_access: OpenHandleAccess,
    ) -> Result<(), AuthorizationError> {
        // DeviceType dari CTL_CODE harus sesuai dengan
        // jenis device yang dituju dalam model ini.
        if code.device_type() != self.device_type {
            return Err(AuthorizationError::DeviceTypeMismatch);
        }

        match requestor_mode {
            RequestorMode::User => {
                if !self.security_policy.allow_user_mode {
                    return Err(AuthorizationError::RequestorModeDenied);
                }
            }

            RequestorMode::Kernel => {
                if !self.security_policy.allow_kernel_mode {
                    return Err(AuthorizationError::RequestorModeDenied);
                }
            }
        }

        if self.security_policy.require_authenticated_client && !handle_access.authenticated {
            return Err(AuthorizationError::AuthenticationRequired);
        }

        match code.access() {
            Access::Any => {}

            Access::Read => {
                if !handle_access.read {
                    return Err(AuthorizationError::ReadAccessRequired);
                }
            }

            Access::Write => {
                if !handle_access.write {
                    return Err(AuthorizationError::WriteAccessRequired);
                }
            }

            Access::ReadWrite => {
                if !handle_access.read || !handle_access.write {
                    return Err(AuthorizationError::ReadWriteAccessRequired);
                }
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorizationError {
    DeviceTypeMismatch,
    RequestorModeDenied,
    AuthenticationRequired,
    ReadAccessRequired,
    WriteAccessRequired,
    ReadWriteAccessRequired,
}

impl fmt::Display for AuthorizationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::DeviceTypeMismatch => "DeviceType tidak cocok dengan device model",

            Self::RequestorModeDenied => "Requestor mode ditolak oleh policy",

            Self::AuthenticationRequired => "Client harus terautentikasi",

            Self::ReadAccessRequired => "IOCTL membutuhkan hak read",

            Self::WriteAccessRequired => "IOCTL membutuhkan hak write",

            Self::ReadWriteAccessRequired => "IOCTL membutuhkan hak read dan write",
        };

        write!(f, "{message}")
    }
}

impl Error for AuthorizationError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn device() -> DeviceObject {
        DeviceObject::new(
            "\\Device\\ResearchLab",
            0x8000,
            DeviceSecurityPolicy::default(),
        )
    }

    fn read_ioctl() -> IoctlCode {
        IoctlCode::new(
            0x8000,
            0x0800,
            Access::Read,
            ioctl_core::TransferMethod::Buffered,
        )
        .unwrap()
    }

    fn read_write_ioctl() -> IoctlCode {
        IoctlCode::new(
            0x8000,
            0x0801,
            Access::ReadWrite,
            ioctl_core::TransferMethod::Buffered,
        )
        .unwrap()
    }

    #[test]
    fn read_access_is_allowed() {
        let result = device().authorize_ioctl(
            &read_ioctl(),
            RequestorMode::User,
            OpenHandleAccess::read_only(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn read_access_is_denied_without_read() {
        let result = device().authorize_ioctl(
            &read_ioctl(),
            RequestorMode::User,
            OpenHandleAccess::write_only(),
        );

        assert_eq!(result, Err(AuthorizationError::ReadAccessRequired));
    }

    #[test]
    fn read_write_requires_both_permissions() {
        let result = device().authorize_ioctl(
            &read_write_ioctl(),
            RequestorMode::User,
            OpenHandleAccess::read_only(),
        );

        assert_eq!(result, Err(AuthorizationError::ReadWriteAccessRequired));
    }

    #[test]
    fn unauthenticated_client_is_denied() {
        let result = device().authorize_ioctl(
            &read_ioctl(),
            RequestorMode::User,
            OpenHandleAccess::unauthenticated_read_only(),
        );

        assert_eq!(result, Err(AuthorizationError::AuthenticationRequired));
    }

    #[test]
    fn incorrect_device_type_is_denied() {
        let result = device().authorize_ioctl(
            &read_ioctl(),
            RequestorMode::User,
            OpenHandleAccess::read_only(),
        );

        // Test khusus dilakukan pada device dengan type berbeda.
        let wrong_device =
            DeviceObject::new("\\Device\\Other", 0x0001, DeviceSecurityPolicy::default());

        let result = wrong_device.authorize_ioctl(
            &read_ioctl(),
            RequestorMode::User,
            OpenHandleAccess::read_only(),
        );

        assert_eq!(result, Err(AuthorizationError::DeviceTypeMismatch));

        assert!(result.is_err());
    }
}
