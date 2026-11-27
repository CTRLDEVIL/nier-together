use kindred_launcher_core::second_copy::{
    CopyCommand, SecondCopy, start_second_copy as start_second_copy_for,
};

use crate::nier_app::NIER_APP;

pub fn start_second_copy(command: &CopyCommand) -> Result<SecondCopy, String> {
    start_second_copy_for(command, &NIER_APP)
}
