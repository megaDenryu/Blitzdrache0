// @explain @contract URLとフォルダーを同じOSの命令へ渡す境界。シェルを通さず、起動したプロセスの終了を待たない。
use std::ffi::OsStr;
use std::process::Command;

#[cfg(windows)]
const 既定の画面を開く命令: &str = "explorer.exe";
#[cfg(target_os = "macos")]
const 既定の画面を開く命令: &str = "open";
#[cfg(all(not(windows), not(target_os = "macos")))]
const 既定の画面を開く命令: &str = "xdg-open";

pub(crate) fn try_開く(対象: impl AsRef<OsStr>) -> std::io::Result<()> {
    Command::new(既定の画面を開く命令).arg(対象).spawn().map(|_| ())
}
