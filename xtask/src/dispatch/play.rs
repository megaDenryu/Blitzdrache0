//! ゲーム実行系コマンドの割り当て。キツネの場所巡りの決定性確認と起動、およびエディター世界の起動を担当する。

#[path = "play/エディターの世界.rs"]
mod エディターの世界;

use std::process::ExitCode;

use crate::{場所巡りのゲーム, 場所巡りを遊ぶ};

pub(super) fn ゲーム実行コマンドを割り当てる(名前: &str, _引数一覧: &[String]) -> Option<ExitCode> {
    match 名前 {
        "game-fox-tour" => Some(場所巡りのゲーム::決定的実行を確認する()),
        "play-fox-tour" => Some(場所巡りを遊ぶ::クソゲー1本目を起動する()),
        "play-editor-world" => Some(エディターの世界::エディター世界を起動する()),
        _ => None,
    }
}
