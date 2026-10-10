//! パッケージ名: Cargo のパッケージの宣言(Cargo.toml の [package] name)が名乗る名前。
//!
//! エディターの実行ファイルのクレートの名前・ワークスペースのクレート名Set・cargo-about の警告が挙げるクレートの名前・エラーの文言は、どれもこの型で運ぶ。
//! 裸の文字列で運ぶと、パッケージ名でない文字列(パスや警告の行の残り)を取り違えて渡しても型が通るためである。
//! 生の文字列へ戻すのは、cargo の引数(`AsRef<OsStr>`)と文言(`Display`)の2つの境界だけである。

use std::borrow::Cow;
use std::ffi::OsStr;

use super::インストーラーの組み立てerrordef::インストーラーの組み立てError;

/// パッケージ名とは、英数字と `-` と `_` だけから成り、数字で始まらない、空でない名前のことである(Cargo が受ける名前の形)。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct パッケージ名(Cow<'static, str>);

impl パッケージ名 {
    /// 読んだ文字列を検証して作る。受けられない形なら、その文字列を持つエラーを返す。
    pub(super) fn try_new(名前: String) -> Result<Self, インストーラーの組み立てError> {
        if Self::受けられる形か(&名前) {
            Ok(Self(Cow::Owned(名前)))
        } else {
            Err(インストーラーの組み立てError::パッケージ名として受けられない { 名前 })
        }
    }

    /// ソースに書いた定数から作る。定数の評価の中で検証するため、受けられない形の定数はコンパイルが通らない。
    pub(super) const fn from定数(名前: &'static str) -> Self {
        assert!(Self::受けられる形か(名前), "パッケージ名の定数が、英数字と - と _ だけから成り数字で始まらない形になっていない");
        Self(Cow::Borrowed(名前))
    }

    const fn 受けられる形か(名前: &str) -> bool {
        let 文字の並び = 名前.as_bytes();
        if 文字の並び.is_empty() || 文字の並び[0].is_ascii_digit() {
            return false;
        }
        let mut 位置 = 0;
        while 位置 < 文字の並び.len() {
            let 文字 = 文字の並び[位置];
            if !(文字.is_ascii_alphanumeric() || 文字 == b'-' || 文字 == b'_') {
                return false;
            }
            位置 += 1;
        }
        true
    }
}

impl AsRef<OsStr> for パッケージ名 {
    fn as_ref(&self) -> &OsStr {
        OsStr::new(self.0.as_ref())
    }
}

impl std::fmt::Display for パッケージ名 {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        書き手.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::パッケージ名;

    fn 受けるか(名前: &str) -> bool {
        パッケージ名::try_new(名前.to_string()).is_ok()
    }

    #[test]
    fn 英数字とハイフンと下線だけの名前を受ける() {
        assert!(受けるか("blitz_editor"));
        assert!(受けるか("cargo-about"));
        assert!(受けるか("a1"));
    }

    #[test]
    fn 空の名前と数字で始まる名前と記号や空白を含む名前は受けない() {
        assert!(!受けるか(""));
        assert!(!受けるか("1abc"));
        assert!(!受けるか("foo 1.2.3"));
        assert!(!受けるか("foo'"));
        assert!(!受けるか("crates/foo"));
    }

    #[test]
    fn 定数から作った名前と読んだ名前は同じ文字列なら等しい() {
        assert_eq!(Ok(パッケージ名::from定数("blitz_math")), パッケージ名::try_new("blitz_math".to_string()).map_err(|誤り| 誤り.to_string()));
    }
}
