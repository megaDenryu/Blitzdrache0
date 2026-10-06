//! インストーラーへ入れる release のビルドに渡す rustc の指定。
//! (1) C の実行時ライブラリを実行ファイルへ静的に取り込む。Visual C++ の再頒布パッケージ(vcruntime140.dll)が入っていない PC でも起動できるようにするためである。
//! (2) 実行ファイルに埋まるソースのパス(panic の位置情報)から、ビルドした計算機の利用者のフォルダとリポジトリの置き場所を消す。
//! 利用者の名前などの開発機の情報と、リポジトリの置き場所を、配る実行ファイルへ書き込まないためである(判断9)。
//! 参照: megaDenryu/ClipViewer の xtask/src/installer/release_flags.rs(同じ形の写しである)。

use std::ffi::OsString;
use std::path::PathBuf;

use super::パスの置き換えの定義::{パスの置き換え, 置き換え後の表記};
use super::リポジトリルートの定義::リポジトリルート;

/// rustc の指定を渡す環境変数。区切りに 0x1f を使うため、空白を含むパスもそのまま渡せる(RUSTFLAGS は空白で区切る)。
pub(super) const 指定を渡す環境変数: &str = "CARGO_ENCODED_RUSTFLAGS";
/// CARGO_ENCODED_RUSTFLAGS が指定どうしの区切りに使う文字。
const 指定の区切り: &str = "\u{1f}";

/// 置き換えるフォルダとは、ビルドした計算機の上で、実行ファイルへ埋めたくないフォルダの組のことである。
pub(super) struct 置き換えるフォルダ {
    利用者のフォルダ: Option<パスの置き換え>,
    cargoのフォルダ: Option<パスの置き換え>,
    リポジトリルート: リポジトリルート,
}

impl 置き換えるフォルダ {
    /// 環境変数 USERPROFILE と CARGO_HOME から読む。
    pub(super) fn 環境から読む(ルート: &リポジトリルート) -> Self {
        let 環境のフォルダ = |変数: &str, 置き換え後| std::env::var_os(変数).map(|フォルダ| パスの置き換え::生成する(PathBuf::from(フォルダ), 置き換え後));
        Self {
            利用者のフォルダ: 環境のフォルダ("USERPROFILE", 置き換え後の表記::利用者のフォルダ),
            cargoのフォルダ: 環境のフォルダ("CARGO_HOME", 置き換え後の表記::Cargoのフォルダ),
            リポジトリルート: ルート.clone(),
        }
    }

    /// 置き換えの並び。rustc は最後に一致した置き換えを使うため、広い範囲(利用者のフォルダ)を先に、狭い範囲(リポジトリのルート)を後に並べる。
    /// リポジトリの1つ上のフォルダを置き換えるのは、隣のフォルダに置いた依存(手元の SengenEgui など)でビルドしたときにも開発機のパスを残さないためである。
    /// ただしそのフォルダが利用者のフォルダか cargo のフォルダを含む(同じか上位の)ときは置き換えない。含むときに置き換えると、
    /// 後に書いた置き換えが勝ち、`C:\Users\<名前>\.cargo` が `..\Users\<名前>\.cargo` になって利用者の名前が残るためである。
    fn 置き換えの並び(self) -> Vec<パスの置き換え> {
        let 私的なフォルダ: Vec<パスの置き換え> = [self.利用者のフォルダ, self.cargoのフォルダ].into_iter().flatten().collect();
        let 一つ上 = self
            .リポジトリルート
            .一つ上のフォルダの置き換え()
            .filter(|上| !私的なフォルダ.iter().any(|私的| 私的.元のフォルダが外側の元のフォルダの中にあるか(上)));
        私的なフォルダ.into_iter().chain(一つ上).chain([self.リポジトリルート.根の置き換え()]).collect()
    }
}

/// リリースのビルドの指定とは、release のビルドで rustc へ渡す指定の並びのことである。
pub(super) struct リリースのビルドの指定(Vec<String>);

impl リリースのビルドの指定 {
    pub(super) fn 生成する(フォルダ: 置き換えるフォルダ) -> Self {
        let 静的な実行時ライブラリ = ["-C".to_string(), "target-feature=+crt-static".to_string()];
        let 置き換え = フォルダ.置き換えの並び().into_iter().map(|置き換え| 置き換え.rustcへ渡す指定());
        Self(静的な実行時ライブラリ.into_iter().chain(置き換え).collect())
    }

    /// 環境変数 CARGO_ENCODED_RUSTFLAGS へ渡す値。
    pub(super) fn 環境変数へ渡す値(&self) -> OsString {
        OsString::from(self.0.join(指定の区切り))
    }
}

#[cfg(test)]
#[path = "リリースのビルドの指定の定義/リリースのビルドの指定の試験.rs"]
mod リリースのビルドの指定の試験;
