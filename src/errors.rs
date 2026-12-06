use std::error::Error;
use std::fmt;

const INVALID_PORT_MSG: &str = "invalid port";
const PORT_OUT_OF_RANGE_MSG: &str = "provided port number was out of range";
const CANNOT_RETRIEVE_PORT_NAME_MSG: &str = "unknown error when trying to retrieve the port name";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// An error that can occur during initialization (i.e., while
/// creating a `MidiInput` or `MidiOutput` object).
pub struct InitError;

impl Error for InitError {}

impl fmt::Display for InitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        "MIDI support could not be initialized".fmt(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// An error that can occur when retrieving information about
/// available ports.
pub enum PortInfoError {
    PortNumberOutOfRange, // TODO: don't expose this
    InvalidPort,
    CannotRetrievePortName,
}

impl Error for PortInfoError {}

impl fmt::Display for PortInfoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            PortInfoError::PortNumberOutOfRange => PORT_OUT_OF_RANGE_MSG.fmt(f),
            PortInfoError::InvalidPort => INVALID_PORT_MSG.fmt(f),
            PortInfoError::CannotRetrievePortName => CANNOT_RETRIEVE_PORT_NAME_MSG.fmt(f),
        }
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// The kind of error for a `ConnectError`.
pub enum ConnectErrorKind {
    /// The supplied port is not valid, or disappeared before the connection
    /// could be established.
    InvalidPort,
    /// Creating a local client/port failed.
    PortCreationFailed,
    /// Establishing the connection to an existing port failed.
    ConnectionFailed,
    /// Starting the handler thread failed.
    ThreadStartFailed,
    /// An invalid argument was supplied (for example a NUL byte in a name).
    InvalidArgument,
    /// The backend is currently unavailable.
    BackendUnavailable,
    /// The device or required resource is already in use.
    DeviceBusy,
    /// The operation is not supported by this backend.
    Unsupported,
    /// A backend-specific error that does not fit one of the other variants.
    Other(&'static str),
}

impl ConnectErrorKind {
    /// Returns a stable, human-readable description for the error kind.
    pub fn message(self) -> &'static str {
        match self {
            ConnectErrorKind::InvalidPort => INVALID_PORT_MSG,
            ConnectErrorKind::PortCreationFailed => "could not create MIDI port",
            ConnectErrorKind::ConnectionFailed => "could not connect to MIDI port",
            ConnectErrorKind::ThreadStartFailed => "could not start MIDI handler thread",
            ConnectErrorKind::InvalidArgument => "invalid argument",
            ConnectErrorKind::BackendUnavailable => "MIDI backend is unavailable",
            ConnectErrorKind::DeviceBusy => "MIDI device or resource is busy",
            ConnectErrorKind::Unsupported => "operation is not supported by this MIDI backend",
            ConnectErrorKind::Other(msg) => msg,
        }
    }
}

impl fmt::Display for ConnectErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message().fmt(f)
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// The MIDI backend which produced an error.
pub enum MidiBackend {
    /// ALSA sequencer backend (Linux).
    Alsa,
    /// CoreMIDI backend (macOS/iOS).
    CoreMidi,
    /// JACK Audio Connection Kit backend.
    Jack,
    /// Windows Multimedia (winmm) backend.
    WinMm,
    /// Windows Runtime MIDI (winrt) backend.
    WinRt,
    /// Windows MIDI Services (winmidi2) backend.
    WinMidi2,
    /// Web MIDI API backend (WASM).
    WebMidi,
    /// Android MIDI backend.
    Android,
    /// A backend not known by this version of the library.
    Other,
}

impl MidiBackend {
    /// Returns the stable lowercase name used in error contexts.
    pub fn as_str(self) -> &'static str {
        match self {
            MidiBackend::Alsa => "alsa",
            MidiBackend::CoreMidi => "coremidi",
            MidiBackend::Jack => "jack",
            MidiBackend::WinMm => "winmm",
            MidiBackend::WinRt => "winrt",
            MidiBackend::WinMidi2 => "winmidi2",
            MidiBackend::WebMidi => "webmidi",
            MidiBackend::Android => "android",
            MidiBackend::Other => "other",
        }
    }
}

impl fmt::Display for MidiBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Direction of the MIDI connection which produced an error.
pub enum MidiDirection {
    /// Input connection (`MidiInput::connect`).
    Input,
    /// Output connection (`MidiOutput::connect`).
    Output,
}

impl MidiDirection {
    /// Returns a stable lowercase name for the direction.
    pub fn as_str(self) -> &'static str {
        match self {
            MidiDirection::Input => "input",
            MidiDirection::Output => "output",
        }
    }
}

impl fmt::Display for MidiDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

/// Context which can be sent from an audio/worker thread to a UI thread.
///
/// This type does not contain backend-specific handles and therefore
/// implements `Send`, `Sync`, `Clone` and `PartialEq`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectErrorInfo {
    kind: ConnectErrorKind,
    backend: MidiBackend,
    direction: MidiDirection,
    port_id: Option<String>,
    connection_name: Option<String>,
    source_message: Option<String>,
}

impl ConnectErrorInfo {
    pub(crate) fn new(
        kind: ConnectErrorKind,
        backend: MidiBackend,
        direction: MidiDirection,
        port_id: Option<&str>,
        connection_name: Option<&str>,
        source_message: Option<&str>,
    ) -> Self {
        Self {
            kind,
            backend,
            direction,
            port_id: port_id.map(ToOwned::to_owned),
            connection_name: connection_name.map(ToOwned::to_owned),
            source_message: source_message.map(ToOwned::to_owned),
        }
    }

    /// The normalized error kind. This is the value that application code
    /// should match on in order to behave consistently across backends.
    pub fn kind(&self) -> ConnectErrorKind {
        self.kind
    }

    /// Stable, human-readable message for the normalized error kind.
    pub fn message(&self) -> &str {
        self.kind.message()
    }

    /// The backend which produced the error.
    pub fn backend(&self) -> MidiBackend {
        self.backend
    }

    /// Whether the failed connection was an input or output connection.
    pub fn direction(&self) -> MidiDirection {
        self.direction
    }

    /// Opaque identifier of the target port, when available.
    pub fn port_id(&self) -> Option<&str> {
        self.port_id.as_deref()
    }

    /// Name supplied for the local side of the connection, when available.
    pub fn connection_name(&self) -> Option<&str> {
        self.connection_name.as_deref()
    }

    /// The original backend-specific error message, retained for diagnostics.
    pub fn source_message(&self) -> Option<&str> {
        self.source_message.as_deref()
    }

    /// Message suitable for showing in a UI.
    ///
    /// The normalized message is stable across backends. When the backend
    /// provided a more specific message, it is included after the normalized
    /// message.
    pub fn display_message(&self) -> String {
        match &self.source_message {
            Some(source_message) => format!("{}: {source_message}", self.kind.message()),
            None => self.kind.message().to_owned(),
        }
    }

    /// Whether retrying the same connection is a reasonable action.
    ///
    /// Invalid arguments, unsupported operations and invalid ports need a
    /// state or argument change before another attempt. Runtime backend,
    /// resource and thread failures are treated as potentially transient.
    pub fn is_retryable(&self) -> bool {
        !matches!(
            self.kind,
            ConnectErrorKind::InvalidPort
                | ConnectErrorKind::InvalidArgument
                | ConnectErrorKind::Unsupported
        )
    }
}

impl fmt::Display for ConnectErrorInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} MIDI {} connection failed on backend {}",
            self.display_message(),
            self.direction,
            self.backend
        )?;
        if let Some(port_id) = &self.port_id {
            write!(f, " for port '{port_id}'")?;
        }
        Ok(())
    }
}

impl Error for ConnectErrorInfo {}

/// Alias describing the thread-transferable context of a connection error.
pub type ConnectErrorContext = ConnectErrorInfo;

/// An error that can occur when trying to connect to a port.
///
/// The generic parameter retains the original `MidiInput` or `MidiOutput`
/// value so that callers can recover it with [`ConnectError::into_inner`]
/// and retry the connection without changing the `connect` call style.
pub struct ConnectError<T> {
    kind: ConnectErrorKind,
    info: Box<ConnectErrorInfo>,
    inner: T,
}

impl<T> ConnectError<T> {
    pub fn new(kind: ConnectErrorKind, inner: T) -> ConnectError<T> {
        Self::with_source(kind, None, inner)
    }

    /// Helper method to create ConnectErrorKind::Other.
    pub fn other(msg: &'static str, inner: T) -> ConnectError<T> {
        Self::new(ConnectErrorKind::Other(msg), inner)
    }

    /// Create an error with a normalized kind while retaining the original
    /// backend-specific message.
    pub fn mapped(
        kind: ConnectErrorKind,
        source_message: &'static str,
        inner: T,
    ) -> ConnectError<T> {
        Self::with_source(kind, Some(source_message), inner)
    }

    pub(crate) fn with_source(
        kind: ConnectErrorKind,
        source_message: Option<&str>,
        inner: T,
    ) -> ConnectError<T> {
        ConnectError {
            kind,
            info: Box::new(ConnectErrorInfo::new(
                kind,
                MidiBackend::Other,
                MidiDirection::Input,
                None,
                None,
                source_message,
            )),
            inner,
        }
    }

    pub(crate) fn with_info(kind: ConnectErrorKind, info: ConnectErrorInfo, inner: T) -> Self {
        Self {
            kind,
            info: Box::new(info),
            inner,
        }
    }

    /// The normalized error kind.
    pub fn kind(&self) -> ConnectErrorKind {
        self.kind
    }

    /// Thread-transferable representation of the error, suitable for sending
    /// from an audio/worker thread to a UI thread.
    pub fn info(&self) -> ConnectErrorInfo {
        (*self.info).clone()
    }

    /// Alias for [`ConnectError::info`].
    pub fn context(&self) -> ConnectErrorContext {
        self.info()
    }

    /// Message suitable for showing in a UI.
    pub fn display_message(&self) -> String {
        self.info.display_message()
    }

    /// Whether the same connection can be retried without changing arguments
    /// or refreshing the port list.
    pub fn is_retryable(&self) -> bool {
        self.info.is_retryable()
    }

    /// Recover the original `MidiInput` or `MidiOutput` for another attempt.
    pub fn into_inner(self) -> T {
        self.inner
    }

    /// Split the error into its transferable context and the backend handle
    /// that can be reused for a retry.
    pub fn into_parts(self) -> (ConnectErrorInfo, T) {
        (*self.info, self.inner)
    }
}

impl<T> fmt::Debug for ConnectError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        f.debug_struct("ConnectError")
            .field("kind", &self.kind)
            .field("info", &*self.info)
            .finish()
    }
}

impl<T> fmt::Display for ConnectError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.info.as_ref().fmt(f)
    }
}

impl<T> Error for ConnectError<T> {}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_thread_safe<T: Send + Sync + Clone + PartialEq + Eq>() {}

    #[test]
    fn connect_error_info_is_thread_safe() {
        assert_thread_safe::<ConnectErrorKind>();
        assert_thread_safe::<MidiBackend>();
        assert_thread_safe::<MidiDirection>();
        assert_thread_safe::<ConnectErrorInfo>();
    }

    #[test]
    fn connect_error_keeps_context_and_retry_handle() {
        let info = ConnectErrorInfo::new(
            ConnectErrorKind::ConnectionFailed,
            MidiBackend::Alsa,
            MidiDirection::Input,
            Some("128:0"),
            Some("test-connection"),
            Some("could not create ALSA input subscription"),
        );
        let error = ConnectError::with_info(
            ConnectErrorKind::ConnectionFailed,
            info.clone(),
            "retryable-client",
        );

        assert_eq!(error.kind(), ConnectErrorKind::ConnectionFailed);
        assert_eq!(error.info(), info);
        assert_eq!(error.into_inner(), "retryable-client");
        assert!(info.is_retryable());
        assert!(!ConnectErrorInfo::new(
            ConnectErrorKind::InvalidPort,
            MidiBackend::Alsa,
            MidiDirection::Output,
            Some("128:1"),
            None,
            None,
        )
        .is_retryable());
        assert!(!ConnectErrorInfo::new(
            ConnectErrorKind::InvalidArgument,
            MidiBackend::Alsa,
            MidiDirection::Input,
            None,
            None,
            None,
        )
        .is_retryable());
        assert!(ConnectErrorInfo::new(
            ConnectErrorKind::DeviceBusy,
            MidiBackend::WinMm,
            MidiDirection::Input,
            None,
            None,
            None,
        )
        .is_retryable());
    }

    #[test]
    fn connect_error_retry_keeps_original_client() {
        let client = "midi-client";
        let error = ConnectError::mapped(
            ConnectErrorKind::ConnectionFailed,
            "could not create ALSA input subscription",
            client,
        );

        assert!(error.is_retryable());
        assert_eq!(error.into_inner(), client);
    }

    #[test]
    fn connect_error_info_can_be_sent_to_another_thread() {
        let info = ConnectErrorInfo::new(
            ConnectErrorKind::ThreadStartFailed,
            MidiBackend::Android,
            MidiDirection::Input,
            Some("device-1"),
            Some("ui-connection"),
            Some("could not start Android input handler thread"),
        );

        let received = std::thread::scope(|scope| {
            let info = info.clone();
            scope.spawn(move || info).join().unwrap()
        });

        assert_eq!(received, info);
        assert_eq!(received.backend(), MidiBackend::Android);
        assert_eq!(received.direction(), MidiDirection::Input);
        assert_eq!(received.port_id(), Some("device-1"));
        assert_eq!(received.connection_name(), Some("ui-connection"));
        assert_eq!(
            received.display_message(),
            "could not start MIDI handler thread: could not start Android input handler thread"
        );
        assert_eq!(
            received.to_string(),
            "could not start MIDI handler thread: could not start Android input handler thread MIDI input connection failed on backend android for port 'device-1'"
        );
    }

    #[test]
    fn mapped_errors_keep_their_original_message() {
        let error = ConnectError::mapped(
            ConnectErrorKind::DeviceBusy,
            "could not create Windows MM MIDI input port (MMSYSERR_ALLOCATED)",
            (),
        );

        assert_eq!(error.kind(), ConnectErrorKind::DeviceBusy);
        assert_eq!(
            error.info().source_message(),
            Some("could not create Windows MM MIDI input port (MMSYSERR_ALLOCATED)")
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// An error that can occur when sending MIDI messages.
pub enum SendError {
    InvalidData(&'static str),
    Other(&'static str),
}

impl Error for SendError {}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            SendError::InvalidData(msg) | SendError::Other(msg) => msg.fmt(f),
        }
    }
}
