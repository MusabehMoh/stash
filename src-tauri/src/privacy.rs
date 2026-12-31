//! Decides whether an app asked clipboard tools not to keep what it copied.

/// Marks that apps, mostly password managers, put on the clipboard beside a secret.
#[derive(Debug, Clone, Copy, Default)]
pub struct Markers {
    /// `ExcludeClipboardContentFromMonitorProcessing` is present.
    pub exclude: bool,
    /// `Clipboard Viewer Ignore` is present.
    pub viewer_ignore: bool,
    /// The value of `CanIncludeInClipboardHistory`, if present.
    pub history: Option<u32>,
}

pub fn is_private(markers: &Markers) -> bool {
    markers.exclude || markers.viewer_ignore || markers.history == Some(0)
}
