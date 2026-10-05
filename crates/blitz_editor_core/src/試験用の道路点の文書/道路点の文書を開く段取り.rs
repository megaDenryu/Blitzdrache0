//! 試験用の利用者の試験が共有する段取り。試験ごとに別の保存先を、プロセスの番号を名前に入れてOSの一時ディレクトリの下に置く。
#![cfg(test)]
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use super::道路点の文書の定義::道路点の文書;
use crate::{保存先, 履歴の上限の件数, 開いた編集文書};

fn 試験の置き場(試験の名前: &str) -> PathBuf {
    std::env::temp_dir().join(format!("blitz_editor_core_{}_{試験の名前}", std::process::id()))
}

pub(super) fn 試験の保存先(試験の名前: &str) -> 保存先 {
    保存先::生成する(試験の置き場(試験の名前).join("道路点の文書.bin"))
}

// 前の実行が残した置き場を消してから、点の無い文書をその試験の保存先で開く。
pub(super) fn 点の無い文書を開く(試験の名前: &str, 上限の件数: usize) -> 開いた編集文書<道路点の文書> {
    let 置き場 = 試験の置き場(試験の名前);
    if 置き場.exists() {
        std::fs::remove_dir_all(&置き場).unwrap();
    }
    開いた編集文書::新しい文書を開く(道路点の文書::点の無い文書(), 試験の保存先(試験の名前), 履歴の上限の件数::生成する(上限の件数).unwrap())
}
