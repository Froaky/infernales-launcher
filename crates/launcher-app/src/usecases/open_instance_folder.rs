//! Use case: show a folder of an instance in the file manager.

use launcher_domain::install::layout::{self, UnsafeName};
use launcher_domain::instance::InstanceId;
use launcher_domain::relative_path::RelativePath;

use crate::ports::{FolderOpenError, FolderOpener, InstanceRepository, InstanceStoreError};

/// Which folder of an instance to open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceFolder {
    /// The game folder: worlds, options, screenshots.
    Game,
    /// The logs of each play.
    Logs,
}

/// Opens a folder of an instance in the file manager.
pub struct OpenInstanceFolder<R, O> {
    repository: R,
    opener: O,
}

impl<R: InstanceRepository, O: FolderOpener> OpenInstanceFolder<R, O> {
    /// The use case over `repository` and `opener`.
    #[must_use]
    pub fn new(repository: R, opener: O) -> Self {
        Self { repository, opener }
    }

    /// Opens `folder` of the instance `id`. The path is built from the validated identifier
    /// only. A damaged instance can be opened too, so the player can look for what is wrong.
    ///
    /// # Errors
    /// Returns [`OpenInstanceFolderError::NotFound`] when there is no such instance, or the
    /// reason the folder could not be opened.
    pub fn execute(
        &self,
        id: &InstanceId,
        folder: InstanceFolder,
    ) -> Result<(), OpenInstanceFolderError> {
        match self.repository.get(id) {
            Err(InstanceStoreError::NotFound) => return Err(OpenInstanceFolderError::NotFound),
            Err(InstanceStoreError::Storage) => return Err(OpenInstanceFolderError::Storage),
            Ok(_)
            | Err(InstanceStoreError::Corrupt | InstanceStoreError::UnsupportedSchema { .. }) => {}
        }
        self.opener.open(&path_of(id, folder)?)?;
        Ok(())
    }
}

fn path_of(id: &InstanceId, folder: InstanceFolder) -> Result<RelativePath, UnsafeName> {
    match folder {
        InstanceFolder::Game => layout::instance_game(id.as_str()),
        InstanceFolder::Logs => layout::instance_logs(id.as_str()),
    }
}

/// Why a folder of an instance was not opened.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OpenInstanceFolderError {
    /// There is no instance with that identifier.
    #[error("the instance does not exist")]
    NotFound,
    /// The instances cannot be read.
    #[error("the data folder could not be read")]
    Storage,
    /// The identifier does not make a safe path.
    #[error(transparent)]
    UnsafeName(#[from] UnsafeName),
    /// The folder could not be shown.
    #[error(transparent)]
    Open(#[from] FolderOpenError),
}

#[cfg(test)]
mod tests {
    use std::sync::{Mutex, PoisonError};

    use super::*;
    use crate::testing::InMemoryInstances;
    use crate::testing::store_contract::{Damage, sample_instance};

    #[derive(Default)]
    struct RecordingOpener {
        opened: Mutex<Vec<String>>,
        is_failing: bool,
    }

    impl RecordingOpener {
        fn opened(&self) -> Vec<String> {
            self.opened
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
        }
    }

    impl FolderOpener for RecordingOpener {
        fn open(&self, folder: &RelativePath) -> Result<(), FolderOpenError> {
            if self.is_failing {
                return Err(FolderOpenError::Unavailable);
            }
            self.opened
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(folder.as_str().to_owned());
            Ok(())
        }
    }

    #[test]
    fn opens_the_game_and_the_logs_folders_of_the_instance() {
        let repository = InMemoryInstances::with([sample_instance(1)]);
        let opener = RecordingOpener::default();
        let open = OpenInstanceFolder::new(&repository, &opener);
        let id = InstanceId::from_bits(1);

        open.execute(&id, InstanceFolder::Game).unwrap();
        open.execute(&id, InstanceFolder::Logs).unwrap();

        assert_eq!(
            opener.opened(),
            [
                "instances/0000000000000001/game",
                "instances/0000000000000001/logs"
            ]
        );
    }

    #[test]
    fn opens_a_damaged_instance_but_not_a_missing_one() {
        let repository = InMemoryInstances::new();
        let damaged = InstanceId::from_bits(2);
        repository.plant(&damaged, Damage::Corrupt);
        let opener = RecordingOpener::default();
        let open = OpenInstanceFolder::new(&repository, &opener);

        assert_eq!(open.execute(&damaged, InstanceFolder::Game), Ok(()));
        assert_eq!(
            open.execute(&InstanceId::from_bits(3), InstanceFolder::Game),
            Err(OpenInstanceFolderError::NotFound)
        );
        assert_eq!(opener.opened().len(), 1);
    }

    #[test]
    fn reports_a_file_manager_that_cannot_start() {
        let repository = InMemoryInstances::with([sample_instance(1)]);
        let opener = RecordingOpener {
            is_failing: true,
            ..RecordingOpener::default()
        };

        let result = OpenInstanceFolder::new(&repository, &opener)
            .execute(&InstanceId::from_bits(1), InstanceFolder::Logs);

        assert_eq!(
            result,
            Err(OpenInstanceFolderError::Open(FolderOpenError::Unavailable))
        );
    }
}
