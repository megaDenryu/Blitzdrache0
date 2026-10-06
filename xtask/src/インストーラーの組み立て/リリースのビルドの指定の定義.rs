//! インストーラーへ入れる release のビルドに渡す rustc の指定。
//! (1) C の実行時ライブラリを実行ファイルへ静的に取り込む。Visual C++ の再頒布パッケージ(vcruntime140.dll)が入っていない PC でも起動できるようにするためである。
//! (2) 実行ファイルに埋まるソースのパス(panic の位置情報)から、置き換えるフォルダを消す。置き換えの並びは置き換えるフォルダの型が決める。
//! 参照: megaDenryu/ClipViewer の xtask/src/installer/release_flags.rs(同じ形の写しである)。

use std::ffi::OsString;

use super::置き換えるフォルダの定義::置き換えるフォルダ;

/// rustc の指定を渡す環境変数。区切りに 0x1f を使うため、空白を含むパスもそのまま渡せる(RUSTFLAGS は空白で区切る)。
pub(super) const 指定を渡す環境変数: &str = "CARGO_ENCODED_RUSTFLAGS";
/// CARGO_ENCODED_RUSTFLAGS が指定どうしの区切りに使う文字。
const 指定の区切り: &str = "\u{1f}";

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
mod tests {
    use std::ffi::OsString;
    use std::path::PathBuf;

    use super::リリースのビルドの指定;
    use crate::インストーラーの組み立て::リポジトリルートの定義::リポジトリルート;
    use crate::インストーラーの組み立て::置き換えるフォルダの定義::置き換えるフォルダ;

    #[test]
    fn 指定は静的な実行時ライブラリを先頭に持ち空白を含むパスを0x1fで区切って渡す() {
        let 環境変数の値 = |名前: &str| (名前 == "USERPROFILE").then(|| OsString::from(r"C:\Users\a b"));
        let ルート = リポジトリルート::試験のために絶対パスから作る(PathBuf::from(r"C:\devs\Blitz drache"));
        let 指定 = リリースのビルドの指定::生成する(置き換えるフォルダ::環境変数の値から作る(環境変数の値, &ルート));
        let 期待 = [
            "-C",
            "target-feature=+crt-static",
            r"--remap-path-prefix=C:\Users\a b=~",
            r"--remap-path-prefix=C:\devs=..",
            r"--remap-path-prefix=C:\devs\Blitz drache=.",
        ];
        assert_eq!(指定.環境変数へ渡す値().into_string().ok(), Some(期待.join("\u{1f}")));
    }
}
