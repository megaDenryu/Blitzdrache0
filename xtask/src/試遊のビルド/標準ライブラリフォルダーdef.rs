//! @explain @external @purpose @contract 標準ライブラリフォルダー: 開発中のビルドを組んだ toolchain の、ターゲットの標準ライブラリが並ぶディレクトリ。
//!
//! `rustc --print target-libdir --target <ターゲット名>` が答える。開発中のビルドの実行ファイルとDLLは、このフォルダーの標準ライブラリのDLLを取り込む。
//! フォルダーから取り出すのは、取り込みの表に出た名前のDLLである。名前で選ぶのは、古いDLLや別の版のDLLを取り違えないためである。

use std::process::Command;

use blitz_file::{ファイル名, 相対ディレクトリパス, 絶対ディレクトリパス, 絶対ファイルパス};

use super::フォルダーへの配置error::フォルダーへの配置Error;
use super::ホストのターゲット名def::ホストのターゲット名;
use super::外部の道具の呼び出しdef::外部の道具の呼び出し;
use super::外部の道具の呼び出しerror::外部の道具の呼び出しError;
use crate::peの表の読み取り::DLLの名前;

const 道具の名前: &str = "rustc --print target-libdir";

pub(super) struct 標準ライブラリフォルダー(絶対ディレクトリパス);

impl 標準ライブラリフォルダー {
    /// @explain @external ホストのターゲット名のターゲットの標準ライブラリフォルダーを rustc に尋ねる。
    pub(super) fn try_fromホスト(ホスト: &ホストのターゲット名) -> Result<Self, 外部の道具の呼び出しError> {
        let mut 命令 = Command::new("rustc");
        命令.args(["--print", "target-libdir", "--target"]).arg(ホスト);
        let 出力 = 外部の道具の呼び出し::new(道具の名前, 命令).try_read標準出力()?;
        let フォルダー = 絶対ディレクトリパス::try_from起動引数(出力.trim()).map_err(|理由| 外部の道具の呼び出しError::出力のパスを決められなかった { 道具: 道具の名前, 理由 })?;
        Ok(Self(フォルダー))
    }

    /// @explain @contract 取り込みの表に出た名前の標準ライブラリのDLL。フォルダーに無ければ断る。
    pub(super) fn try_find名前のdll(&self, 名前: &DLLの名前) -> Result<絶対ファイルパス, フォルダーへの配置Error> {
        let ファイルの名前 = ファイル名::try_new(名前.to_string()).map_err(|理由| フォルダーへの配置Error::DLLの名前をファイル名にできない { 名前: 名前.clone(), 理由 })?;
        let dll = self.0.相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(ファイルの名前));
        if dll.在るか() {
            Ok(dll)
        } else {
            Err(フォルダーへの配置Error::標準ライブラリのDLLが無い { パス: dll })
        }
    }
}
