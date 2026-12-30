//! Takes over an install from before the rename, when MoonLight was called
//! Sunrise: its plugins and settings are copied, its shortcuts pointed at
//! this launcher, and its files removed once no Discord runs them.

use std::{
   env,
   fs,
   io,
   path::{
      Path,
      PathBuf,
   },
};

/// Its folder's name in both `%LOCALAPPDATA%` and `%APPDATA%`.
pub const NAME: &str = "Sunrise";

/// `%APPDATA%`, which holds both names' plugins and settings.
fn roaming() -> Option<PathBuf> {
   env::var_os("APPDATA")
      .filter(|dir| !dir.is_empty())
      .map(PathBuf::from)
}

/// Copies its plugins and settings to MoonLight's home, unless that exists.
pub fn adopt() -> io::Result<()> {
   roaming().map_or(Ok(()), |dir| copy_home(&dir.join(NAME), &dir.join("MoonLight")))
}

fn copy_home(old: &Path, home: &Path) -> io::Result<()> {
   if home.exists() || !old.is_dir() {
      return Ok(());
   }
   // Renamed into place whole, so a copy cut short is started over.
   let fresh = home.with_extension("new");
   let _ = fs::remove_dir_all(&fresh);
   copy(old, &fresh)?;
   fs::rename(fresh, home)
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
   fs::create_dir_all(to)?;
   for entry in fs::read_dir(from)? {
      let entry = entry?;
      let to = to.join(entry.file_name());
      if entry.file_type()?.is_dir() {
         copy(&entry.path(), &to)?;
      } else {
         fs::copy(entry.path(), to)?;
      }
   }
   Ok(())
}

/// Points its shortcuts at `launcher`, then removes it. A Discord still
/// running with it holds its loader, so the files stay until a later start.
pub fn retire(local: &Path, launcher: &Path) {
   let old = local.join(NAME);
   let old_launcher = old.join("sunrise.exe");
   if !old_launcher.is_file() || crate::shortcuts::take_over(&old_launcher, launcher).is_err() {
      return;
   }
   let loader = old.join("sunrise.dll");
   if loader.exists() && fs::remove_file(&loader).is_err() {
      return;
   }
   if let Some(dir) = roaming()
      && dir.join("MoonLight").is_dir()
   {
      let _ = fs::remove_dir_all(dir.join(NAME));
   }
   crate::windows::forget_autostart(NAME);
   let _ = fs::remove_dir_all(old);
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn copies_the_old_home_once() {
      let dir = env::temp_dir().join(format!("moonlight-former-{}", std::process::id()));
      let _ = fs::remove_dir_all(&dir);
      let (old, home) = (dir.join(NAME), dir.join("MoonLight"));
      copy_home(&old, &home).unwrap();
      assert!(!home.exists());

      fs::create_dir_all(old.join("plugins")).unwrap();
      fs::write(old.join("plugins.json"), "choices").unwrap();
      fs::write(old.join("plugins/a.wasm"), "1").unwrap();
      // What a copy cut short left.
      fs::create_dir_all(dir.join("MoonLight.new/stale")).unwrap();
      copy_home(&old, &home).unwrap();
      assert_eq!(fs::read(home.join("plugins.json")).unwrap(), b"choices");
      assert_eq!(fs::read(home.join("plugins/a.wasm")).unwrap(), b"1");
      assert!(!home.join("stale").exists() && old.exists());

      fs::write(home.join("plugins.json"), "newer").unwrap();
      copy_home(&old, &home).unwrap();
      assert_eq!(fs::read(home.join("plugins.json")).unwrap(), b"newer");
      fs::remove_dir_all(&dir).unwrap();
   }
}
