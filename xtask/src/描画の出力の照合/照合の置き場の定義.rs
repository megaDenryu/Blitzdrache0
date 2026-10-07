// 照合の置き場は、基準の表と入口のログの配置を所有する。
use std::path::{Path, PathBuf};

use super::入口の実行係の定義::実行の回;
use super::基準のラベルの定義::基準のラベル;
use super::検収の入口の定義::検収の入口;

const ログのファイルの拡張子: &str = "log";

pub(super) struct 照合の置き場(PathBuf);

impl 照合の置き場 {
    pub(super) fn パスから作る(パス: PathBuf) -> Self {
        Self(パス)
    }

    pub(super) fn パス(&self) -> &Path {
        &self.0
    }

    pub(super) fn 基準の表のパス(&self, ラベル: &基準のラベル) -> PathBuf {
        self.0.join(ラベル.表のファイル名())
    }

    pub(super) fn ログのパス(&self, 入口: 検収の入口, 回: 実行の回) -> PathBuf {
        self.0.join(format!("{}_{}", 入口.コマンド名(), 回.ログの名前の接尾辞())).with_extension(ログのファイルの拡張子)
    }
}
