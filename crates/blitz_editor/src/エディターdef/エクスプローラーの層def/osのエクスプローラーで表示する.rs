//! OS のエクスプローラーで表示する: プロジェクトフォルダーの下のファイルかフォルダーを、OS のファイル管理の画面で見せる。起動するコマンドは OS ごとに違い、Windows はファイルを選択した状態で、ほかの OS はフォルダー(ファイルなら親のフォルダー)を開く。起動した後の結果は見ない(Windows のエクスプローラーは、開けても終了コードが 0 にならない)。
//! 前提: パスは、`外部の道具へ渡すパス` で取り出した別のプロセスの引数だけである。

use std::io;
use std::path::Path;
use std::process::Command;

use blitz_editor_core::{絶対ディレクトリパス, 絶対ファイルパス};

/// OS のエクスプローラーで、ファイルを選んだ形で見せる。起動できなければ理由を返す。
pub(super) fn try_ファイルを表示する(ファイル: &絶対ファイルパス) -> io::Result<()> {
    コマンドを組む(ファイル.外部の道具へ渡すパス(), true).spawn().map(|_| ())
}

/// OS のエクスプローラーで、フォルダーを開く。起動できなければ理由を返す。
pub(super) fn try_フォルダーを表示する(フォルダー: &絶対ディレクトリパス) -> io::Result<()> {
    コマンドを組む(フォルダー.外部の道具へ渡すパス(), false).spawn().map(|_| ())
}

// Windows のエクスプローラーは、斜線の混じったパスと、空白を含む引数を Rust が自動で付ける引用符の形で渡されると、選ぶ対象を読めない。そのため、逆斜線にそろえ、引用符を自分で付けた引数をそのまま渡す。
#[cfg(windows)]
fn コマンドを組む(対象: &Path, ファイルか: bool) -> Command {
    use std::os::windows::process::CommandExt;
    let 表記 = 対象.to_string_lossy().replace('/', "\\");
    let mut コマンド = Command::new("explorer");
    if ファイルか {
        コマンド.raw_arg(format!("/select,\"{表記}\""));
    } else {
        コマンド.raw_arg(format!("\"{表記}\""));
    }
    コマンド
}

#[cfg(not(windows))]
fn コマンドを組む(対象: &Path, ファイルか: bool) -> Command {
    let フォルダー = if ファイルか { 対象.parent().unwrap_or(対象) } else { 対象 };
    let mut コマンド = Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" });
    コマンド.arg(フォルダー);
    コマンド
}
