/// The project on GitHub. `scripts/move-repository.sh` changes it when the repository moves.
pub const REPOSITORY: &str = "matteolomba/rusty-teams";
/// GitHub keeps this number when the repository moves to another owner or gets another name.
pub const REPOSITORY_ID: u64 = 1468774232;

/// The address of `path` in the repository, such as `releases`.
pub fn repository_url(path: &str) -> String {
    format!("https://github.com/{REPOSITORY}/{path}")
}
