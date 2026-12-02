#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::{fs, io::Read};

pub(crate) const ACCEPTANCE_FLAG: &str = "--local-acceptance-profile";
pub(crate) const PROFILE_PREFIX: &str = "cabinet-local-acceptance-";
pub(crate) const OWNER_MARKER: &str = ".cabinet-local-acceptance";
pub(crate) const OWNER_CONTENT: &[u8] = b"cabinet-local-acceptance-v1\n";

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum AcceptanceProfileError {
    InvalidArguments,
    InvalidProfile,
}

impl AcceptanceProfileError {
    pub(crate) fn code(&self) -> &'static str {
        match self {
            Self::InvalidArguments => "LOCAL_ACCEPTANCE_ARGUMENT_INVALID",
            Self::InvalidProfile => "LOCAL_ACCEPTANCE_PROFILE_INVALID",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct OwnedAcceptanceProfile {
    root: PathBuf,
}

impl OwnedAcceptanceProfile {
    pub(crate) fn from_args(
        args: &[String],
        temporary_root: &Path,
    ) -> Result<Self, AcceptanceProfileError> {
        if args.len() != 2 || args[0] != ACCEPTANCE_FLAG {
            return Err(AcceptanceProfileError::InvalidArguments);
        }
        Self::open(Path::new(&args[1]), temporary_root)
    }

    fn open(root: &Path, temporary_root: &Path) -> Result<Self, AcceptanceProfileError> {
        let invalid = || AcceptanceProfileError::InvalidProfile;
        if !root.is_absolute()
            || root.components().any(|component| {
                matches!(
                    component,
                    std::path::Component::ParentDir | std::path::Component::CurDir
                )
            })
            || !root
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    name.starts_with(PROFILE_PREFIX) && name.len() > PROFILE_PREFIX.len()
                })
        {
            return Err(invalid());
        }
        let root_metadata = fs::symlink_metadata(root).map_err(|_| invalid())?;
        let temporary_root = fs::canonicalize(temporary_root).map_err(|_| invalid())?;
        let temporary_metadata = fs::metadata(&temporary_root).map_err(|_| invalid())?;
        let canonical_root = fs::canonicalize(root).map_err(|_| invalid())?;
        if !root_metadata.is_dir()
            || canonical_root.parent() != Some(temporary_root.as_path())
            || !private_owned_directory(&root_metadata, &temporary_metadata)
            || !same_file(
                &root_metadata,
                &fs::symlink_metadata(&canonical_root).map_err(|_| invalid())?,
            )
        {
            return Err(invalid());
        }
        let marker = canonical_root.join(OWNER_MARKER);
        let marker_metadata = fs::symlink_metadata(&marker).map_err(|_| invalid())?;
        if !private_owned_marker(&marker_metadata, &root_metadata) {
            return Err(invalid());
        }
        let file = fs::File::open(&marker).map_err(|_| invalid())?;
        if !same_file(&marker_metadata, &file.metadata().map_err(|_| invalid())?) {
            return Err(invalid());
        }
        let mut bounded = file.take(OWNER_CONTENT.len() as u64 + 1);
        let mut bytes = Vec::with_capacity(OWNER_CONTENT.len());
        bounded.read_to_end(&mut bytes).map_err(|_| invalid())?;
        if bytes != OWNER_CONTENT
            || !same_file(
                &marker_metadata,
                &bounded.get_ref().metadata().map_err(|_| invalid())?,
            )
            || !same_file(
                &marker_metadata,
                &fs::symlink_metadata(&marker).map_err(|_| invalid())?,
            )
            || !same_file(
                &root_metadata,
                &fs::symlink_metadata(&canonical_root).map_err(|_| invalid())?,
            )
        {
            return Err(invalid());
        }
        Ok(Self {
            root: canonical_root,
        })
    }
}

#[cfg(unix)]
fn private_owned_directory(metadata: &fs::Metadata, temporary: &fs::Metadata) -> bool {
    temporary.is_dir() && metadata.uid() == temporary.uid() && metadata.mode() & 0o7777 == 0o700
}

#[cfg(unix)]
fn private_owned_marker(metadata: &fs::Metadata, directory: &fs::Metadata) -> bool {
    metadata.is_file()
        && metadata.uid() == directory.uid()
        && metadata.mode() & 0o7777 == 0o600
        && metadata.nlink() == 1
        && metadata.len() == OWNER_CONTENT.len() as u64
}

#[cfg(unix)]
fn same_file(expected: &fs::Metadata, actual: &fs::Metadata) -> bool {
    expected.dev() == actual.dev()
        && expected.ino() == actual.ino()
        && expected.uid() == actual.uid()
        && expected.mode() == actual.mode()
        && expected.nlink() == actual.nlink()
        && expected.len() == actual.len()
}

#[cfg(not(unix))]
fn private_owned_directory(_: &fs::Metadata, _: &fs::Metadata) -> bool {
    false
}
#[cfg(not(unix))]
fn private_owned_marker(_: &fs::Metadata, _: &fs::Metadata) -> bool {
    false
}
#[cfg(not(unix))]
fn same_file(_: &fs::Metadata, _: &fs::Metadata) -> bool {
    false
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum DesktopDataRoot {
    Default,
    PackagedSmoke(PathBuf),
    LocalAcceptance(OwnedAcceptanceProfile),
}

impl DesktopDataRoot {
    pub(crate) fn is_local_acceptance(&self) -> bool {
        matches!(self, Self::LocalAcceptance(_))
    }

    pub(crate) fn explicit_root(&self) -> Option<&Path> {
        match self {
            Self::Default => None,
            Self::PackagedSmoke(root) => Some(root),
            Self::LocalAcceptance(profile) => Some(&profile.root),
        }
    }

    pub(crate) fn smoke_root(&self) -> Option<&Path> {
        match self {
            Self::PackagedSmoke(root) => Some(root),
            Self::Default | Self::LocalAcceptance(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    struct Fixture {
        temporary_root: PathBuf,
        profile: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let temporary_root = std::env::temp_dir().join(format!(
                "cabinet-acceptance-tests-{}-{nonce}",
                std::process::id()
            ));
            fs::create_dir(&temporary_root).unwrap();
            let profile = temporary_root.join(format!("{PROFILE_PREFIX}owned"));
            fs::create_dir(&profile).unwrap();
            fs::write(profile.join(OWNER_MARKER), OWNER_CONTENT).unwrap();
            #[cfg(unix)]
            {
                fs::set_permissions(&profile, fs::Permissions::from_mode(0o700)).unwrap();
                fs::set_permissions(
                    profile.join(OWNER_MARKER),
                    fs::Permissions::from_mode(0o600),
                )
                .unwrap();
            }
            Self {
                temporary_root,
                profile,
            }
        }

        fn args(&self) -> Vec<String> {
            vec![
                ACCEPTANCE_FLAG.into(),
                self.profile.to_string_lossy().into_owned(),
            ]
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.temporary_root).unwrap();
        }
    }

    #[test]
    fn local_acceptance_owned_profile_is_explicit_without_smoke_fixtures() {
        let fixture = Fixture::new();
        let before = fs::read(fixture.profile.join(OWNER_MARKER)).unwrap();
        let profile =
            OwnedAcceptanceProfile::from_args(&fixture.args(), &fixture.temporary_root).unwrap();
        let selection = DesktopDataRoot::LocalAcceptance(profile);
        assert!(selection.is_local_acceptance());
        assert_eq!(
            selection.explicit_root(),
            Some(fs::canonicalize(&fixture.profile).unwrap().as_path())
        );
        assert_eq!(selection.smoke_root(), None);
        assert_eq!(
            fs::read(fixture.profile.join(OWNER_MARKER)).unwrap(),
            before
        );
        assert_eq!(fs::read_dir(&fixture.profile).unwrap().count(), 1);
    }

    #[test]
    fn local_acceptance_default_and_existing_smoke_selection_are_unchanged() {
        assert_eq!(DesktopDataRoot::Default.explicit_root(), None);
        assert_eq!(DesktopDataRoot::Default.smoke_root(), None);
        assert!(!DesktopDataRoot::Default.is_local_acceptance());
        let root = PathBuf::from("existing-smoke-profile");
        let smoke = DesktopDataRoot::PackagedSmoke(root.clone());
        assert_eq!(smoke.explicit_root(), Some(root.as_path()));
        assert_eq!(smoke.smoke_root(), Some(root.as_path()));
        assert!(!smoke.is_local_acceptance());
    }

    #[test]
    fn local_acceptance_malformed_arguments_do_not_fall_back() {
        let fixture = Fixture::new();
        for args in [
            vec![ACCEPTANCE_FLAG.into()],
            vec![ACCEPTANCE_FLAG.into(), "x".into(), "extra".into()],
            vec!["wrong".into(), "x".into()],
        ] {
            assert_eq!(
                OwnedAcceptanceProfile::from_args(&args, &fixture.temporary_root),
                Err(AcceptanceProfileError::InvalidArguments)
            );
        }
        assert_eq!(
            AcceptanceProfileError::InvalidArguments.code(),
            "LOCAL_ACCEPTANCE_ARGUMENT_INVALID"
        );
        assert_eq!(
            AcceptanceProfileError::InvalidProfile.code(),
            "LOCAL_ACCEPTANCE_PROFILE_INVALID"
        );
    }

    #[test]
    fn local_acceptance_unowned_external_missing_and_relative_roots_are_rejected() {
        let fixture = Fixture::new();
        let other_temp = fixture.temporary_root.join("other-temporary-root");
        fs::create_dir(&other_temp).unwrap();
        assert_eq!(
            OwnedAcceptanceProfile::open(&fixture.profile, &other_temp),
            Err(AcceptanceProfileError::InvalidProfile)
        );
        assert_eq!(
            OwnedAcceptanceProfile::open(&fixture.temporary_root, &fixture.temporary_root),
            Err(AcceptanceProfileError::InvalidProfile)
        );
        assert_eq!(
            OwnedAcceptanceProfile::open(
                &fixture.temporary_root.join("missing"),
                &fixture.temporary_root
            ),
            Err(AcceptanceProfileError::InvalidProfile)
        );
        assert_eq!(
            OwnedAcceptanceProfile::open(Path::new("relative"), &fixture.temporary_root),
            Err(AcceptanceProfileError::InvalidProfile)
        );
        assert_eq!(
            fs::read(fixture.profile.join(OWNER_MARKER)).unwrap(),
            OWNER_CONTENT
        );
    }

    #[test]
    fn local_acceptance_missing_wrong_and_oversize_markers_are_rejected_without_write() {
        let fixture = Fixture::new();
        let marker = fixture.profile.join(OWNER_MARKER);
        fs::remove_file(&marker).unwrap();
        assert_eq!(
            OwnedAcceptanceProfile::open(&fixture.profile, &fixture.temporary_root),
            Err(AcceptanceProfileError::InvalidProfile)
        );
        for content in [b"not-owned".as_slice(), &[0u8; 1024][..]] {
            fs::write(&marker, content).unwrap();
            assert_eq!(
                OwnedAcceptanceProfile::open(&fixture.profile, &fixture.temporary_root),
                Err(AcceptanceProfileError::InvalidProfile)
            );
            assert_eq!(fs::read(&marker).unwrap(), content);
        }
    }

    #[cfg(unix)]
    #[test]
    fn local_acceptance_redirected_or_shared_markers_and_unsafe_modes_are_rejected() {
        let fixture = Fixture::new();
        let marker = fixture.profile.join(OWNER_MARKER);
        let redirect = fixture
            .temporary_root
            .join(format!("{PROFILE_PREFIX}redirect"));
        symlink(&fixture.profile, &redirect).unwrap();
        assert_eq!(
            OwnedAcceptanceProfile::open(&redirect, &fixture.temporary_root),
            Err(AcceptanceProfileError::InvalidProfile)
        );
        let outside = fixture.temporary_root.join("outside-marker");
        fs::rename(&marker, &outside).unwrap();
        symlink(&outside, &marker).unwrap();
        assert_eq!(
            OwnedAcceptanceProfile::open(&fixture.profile, &fixture.temporary_root),
            Err(AcceptanceProfileError::InvalidProfile)
        );
        fs::remove_file(&marker).unwrap();
        fs::hard_link(&outside, &marker).unwrap();
        assert_eq!(
            OwnedAcceptanceProfile::open(&fixture.profile, &fixture.temporary_root),
            Err(AcceptanceProfileError::InvalidProfile)
        );
        fs::remove_file(&outside).unwrap();
        fs::set_permissions(&fixture.profile, fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(
            OwnedAcceptanceProfile::open(&fixture.profile, &fixture.temporary_root),
            Err(AcceptanceProfileError::InvalidProfile)
        );
        fs::set_permissions(&fixture.profile, fs::Permissions::from_mode(0o700)).unwrap();
        fs::set_permissions(&marker, fs::Permissions::from_mode(0o666)).unwrap();
        assert_eq!(
            OwnedAcceptanceProfile::open(&fixture.profile, &fixture.temporary_root),
            Err(AcceptanceProfileError::InvalidProfile)
        );
        assert_eq!(fs::read(&marker).unwrap(), OWNER_CONTENT);
    }
}
