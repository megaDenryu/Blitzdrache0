//! システムの探索パス: 子のプロセスへ渡す PATH の値を、Windows のシステムのディレクトリ(`%SystemRoot%\System32` と `%SystemRoot%`)だけにしたもの。
//!
//! `cargo run` で起動した xtask の PATH には、toolchain の標準ライブラリ置き場が足されている。そのまま子へ渡すと、置き場に標準ライブラリのDLLが欠けても、PATH の側から見つかって通ってしまう。
//! 子へ渡す PATH をこの値だけにして、置き場のエディターが、置き場の中のDLLとシステムのDLLだけで動くことを判定する。

use std::ffi::{OsStr, OsString};

use blitz_file::{ディレクトリ名, 相対ディレクトリパス, 絶対ディレクトリパス};

use super::試遊の確認errordef::試遊の確認Error;

/// Windows のシステムのルートを指す環境変数の名前。
const システムのルートの環境変数: &str = "SystemRoot";

pub(super) struct システムの探索パス(OsString);

impl システムの探索パス {
    /// いまのプロセスの環境変数からシステムのルートを読み、システムのディレクトリだけを並べた探索パスを作る。
    pub(super) fn try_fromいまのプロセス() -> Result<Self, 試遊の確認Error> {
        let ルートの値 = std::env::var_os(システムのルートの環境変数).ok_or(試遊の確認Error::システムのルートが分からない {
            環境変数: システムのルートの環境変数
        })?;
        let システムのルート = 絶対ディレクトリパス::try_from起動引数(ルートの値).map_err(試遊の確認Error::システムのディレクトリを決められなかった)?;
        let システム32 = システムのルート.相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(const { ディレクトリ名::new("System32") }));
        std::env::join_paths([システム32.外部の道具へ渡すパス(), システムのルート.外部の道具へ渡すパス()])
            .map(Self)
            .map_err(試遊の確認Error::探索パスを繋げなかった)
    }

    /// 子の環境変数 PATH へ渡す値。
    pub(super) fn 子へ渡す値(&self) -> &OsStr {
        &self.0
    }
}
