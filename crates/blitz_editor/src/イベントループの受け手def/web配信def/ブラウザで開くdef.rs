//! ブラウザで開く: 動いているゲートウェイの配信の URL を、OS の既定のブラウザで開く境界。Web の画面のパネルの「ブラウザで開く」が求める。
//! 新しい依存は足さず、OS が URL の既定の開き方を持つ命令(Windows は explorer.exe、macOS は open、それ以外は xdg-open)へ URL を1つの引数として渡す。シェルを通さないため、URL の文字が命令の一部として解釈されることはない。
//! 命令は起動できたかだけを見て、終了を待たない(explorer.exe は成功しても終了の番号が0にならず、ブラウザの起動は待たないため)。
//! 切り出した根拠は、呼び出し連鎖の中の独立した工程であること(`.claude/規約/コード/分割.md`「切り出しの根拠義務」の5)である。受け取るものは配信の URL であり、返すものは命令を起動できたかである。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`「単位の分け方」の U4。

use std::process::Command;

use blitz_editor_gateway::配信のURL;

#[cfg(windows)]
const ブラウザを開く命令: &str = "explorer.exe";
#[cfg(target_os = "macos")]
const ブラウザを開く命令: &str = "open";
#[cfg(all(not(windows), not(target_os = "macos")))]
const ブラウザを開く命令: &str = "xdg-open";

/// 配信の URL を OS の既定のブラウザで開く命令を起動する。命令を起動できなければ理由を返す。
pub(super) fn try_既定のブラウザで開く(配信のurl: &配信のURL) -> std::io::Result<()> {
    Command::new(ブラウザを開く命令).arg(配信のurl.to_string()).spawn().map(|_| ())
}
