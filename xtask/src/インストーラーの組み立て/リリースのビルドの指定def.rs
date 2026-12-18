//! @external @purpose インストーラーへ入れる release のビルドに渡す rustc の指定。
//! (1) C の実行時ライブラリを実行ファイルへ静的に取り込む。Visual C++ の再頒布パッケージ(vcruntime140.dll)が入っていない PC でも起動できるようにするためである。
//! (2) 実行ファイルに埋まるソースのパス(panic の位置情報)から、置き換えるフォルダーを消す。置き換えの並びは置き換えるフォルダーの型が決める。
//! 参照: megaDenryu/ClipViewer の xtask/src/installer/release_flags.rs(同じ形の写しである)。

use std::ffi::OsString;
use std::process::Command;

use super::置き換えるフォルダーdef::置き換えるフォルダー;

/// @external rustc の指定を渡す環境変数。区切りに 0x1f を使うため、空白を含むパスもそのまま渡せる(RUSTFLAGS は空白で区切る)。
const 指定を渡す環境変数: &str = "CARGO_ENCODED_RUSTFLAGS";
/// @external CARGO_ENCODED_RUSTFLAGS が指定どうしの区切りに使う文字。
const 指定の区切り: &str = "\u{1f}";

/// @proof リリースのビルドの指定とは、release のビルドで rustc へ渡す指定の並びのことである。
pub(crate) struct リリースのビルドの指定(Vec<String>);

impl リリースのビルドの指定 {
    pub(crate) fn new(フォルダ: 置き換えるフォルダー) -> Self {
        let 静的な実行時ライブラリ = ["-C".to_string(), "target-feature=+crt-static".to_string()];
        let 置き換え = フォルダ.置き換えの並び().into_iter().map(|置き換え| 置き換え.rustcへ渡す指定());
        Self(静的な実行時ライブラリ.into_iter().chain(置き換え).collect())
    }

    /// @contract 組む cargo の起動へ、この指定を環境変数 CARGO_ENCODED_RUSTFLAGS として渡す。本番のビルドを組む操作が、rustc の指定の環境変数を外した後に呼ぶ。
    pub(crate) fn apply環境変数(&self, 命令: &mut Command) {
        命令.env(指定を渡す環境変数, self.環境変数へ渡す値());
    }

    /// @explain 環境変数 CARGO_ENCODED_RUSTFLAGS へ渡す値。
    pub(crate) fn 環境変数へ渡す値(&self) -> OsString {
        OsString::from(self.0.join(指定の区切り))
    }
}
