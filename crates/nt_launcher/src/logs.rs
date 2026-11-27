mod location;
mod names;

pub use kindred_launcher_core::logs::{
    LAUNCHER_LOG_BEFORE_ROLE, LOG_FILES_KEPT, LogWriter, SENT_MARKER_FILE_NAME, UploadJob,
    UploadOutcome, gzip_bundle_of, list_log_entries, path_as_the_game_sees_it, put_logs,
    read_sent_marker, rotate_log, run_upload, unix_seconds, write_sent_marker,
};
pub use location::logs_dir;
pub use names::{game_log_name, launcher_log_name};
