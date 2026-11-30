//! SigmaOS Qt GUI toolkit integration — pure runtime model.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

/// Detected Qt toolchain components (all optional — a system may ship Qt6 only).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QtRuntime {
    /// `qmake` (Qt5) present.
    pub qmake: bool,
    /// `qmake6` present.
    pub qmake6: bool,
    /// `qtpaths` present.
    pub qtpaths: bool,
    /// `cmake` present (needed by Qt6 CMake builds).
    pub cmake: bool,
    /// Extra detected tools, e.g. `designer`, `linguist`, `uic`.
    pub tools: BTreeMap<String, bool>,
}

impl QtRuntime {
    /// Major Qt version implied by the detected tools.
    pub fn major_version(&self) -> Option<u32> {
        if self.qmake6 || self.qtpaths {
            Some(6)
        } else if self.qmake {
            Some(5)
        } else {
            None
        }
    }

    /// Whether any Qt build tooling is usable.
    pub fn is_usable(&self) -> bool {
        self.qmake || self.qmake6 || self.qtpaths
    }

    /// Environment exports needed to run Qt6 applications safely.
    pub fn env_exports(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        if let Some(v) = self.major_version() {
            out.push(("QT_MAJOR_VERSION".to_string(), v.to_string()));
        }
        // Avoid raster fallback surprises on Wayland compositors.
        out.push(("QT_QPA_PLATFORM".to_string(), "wayland".to_string()));
        out.push(("QT_AUTO_SCREEN_SCALE_FACTOR".to_string(), "1".to_string()));
        out
    }

    /// Render environment exports as `KEY=VALUE` lines.
    pub fn render_env(&self) -> String {
        self.env_exports()
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Names of detected auxiliary tools.
    pub fn detected_tools(&self) -> Vec<&str> {
        self.tools
            .iter()
            .filter(|(_, present)| **present)
            .map(|(name, _)| name.as_str())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qt6_detection_aaa() {
        // Arrange
        let rt = QtRuntime {
            qmake6: true,
            qtpaths: true,
            ..Default::default()
        };
        // Act
        let v = rt.major_version();
        // Assert
        assert_eq!(v, Some(6));
        assert!(rt.is_usable());
    }

    #[test]
    fn test_qt5_only_aaa() {
        // Arrange
        let rt = QtRuntime {
            qmake: true,
            ..Default::default()
        };
        // Act & Assert
        assert_eq!(rt.major_version(), Some(5));
    }

    #[test]
    fn test_empty_runtime_aaa() {
        // Arrange
        let rt = QtRuntime::default();
        // Act & Assert
        assert_eq!(rt.major_version(), None);
        assert!(!rt.is_usable());
    }

    #[test]
    fn test_env_exports_contain_wayland_aaa() {
        // Arrange
        let rt = QtRuntime {
            qmake6: true,
            ..Default::default()
        };
        // Act
        let env = rt.env_exports();
        // Assert
        assert!(env
            .iter()
            .any(|(k, v)| k == "QT_QPA_PLATFORM" && v == "wayland"));
        assert!(env.iter().any(|(k, v)| k == "QT_MAJOR_VERSION" && v == "6"));
    }

    #[test]
    fn test_detected_tools_filters_missing_aaa() {
        // Arrange
        let mut tools = BTreeMap::new();
        tools.insert("designer".to_string(), true);
        tools.insert("linguist".to_string(), false);
        let rt = QtRuntime {
            tools,
            ..Default::default()
        };
        // Act
        let found = rt.detected_tools();
        // Assert
        assert_eq!(found, vec!["designer"]);
    }

    #[test]
    fn test_render_env_format_aaa() {
        // Arrange
        let rt = QtRuntime::default();
        // Act
        let out = rt.render_env();
        // Assert
        assert!(out.contains("QT_QPA_PLATFORM=wayland"));
        assert!(!out.contains("QT_MAJOR_VERSION"));
    }
}
