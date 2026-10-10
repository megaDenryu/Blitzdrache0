//! 出力世界名: `POST /api/書き出し/ソースアセット`が受け取る、書き出し先ディレクトリの名前を表す値オブジェクト。
//!
//! 利用者が決めた名前をディスクの名前にする入口である。名前の検査(区切り・場所を指す文字列・使えない記号・制御文字・末尾の点や空白・予約された装置の名前)は
//! `blitz_file::ディレクトリ名` が作る時点で行い、この型は検査を写しで持たない。

use blitz_file::ディレクトリ名;

use super::error::書き出しError;

/// 出力世界名とは、`assets/<この名前>/`へ書き出す先のディレクトリ名のことである。
pub struct 出力世界名(String, ディレクトリ名);

impl 出力世界名 {
    /// `要求本文の世界名`が`None`または空文字なら既定の"editor_world"を使う。
    pub fn try_new(要求本文の世界名: Option<String>) -> Result<Self, 書き出しError> {
        let 候補 = 要求本文の世界名.filter(|名前| !名前.is_empty()).unwrap_or_else(|| blitz_asset_compiler::対象世界::エディターの世界名().to_string());
        let ディレクトリ名 = ディレクトリ名::try_new(候補.clone()).map_err(|理由| 書き出しError::世界名が不正(format!("{候補}: {理由}")))?;
        Ok(Self(候補, ディレクトリ名))
    }

    /// 建物1棟だけを焼いて確かめる検証の世界を指す名前。エディターの世界と別の名前にするのは、
    /// 1棟の確認のたびに書き直される使い捨てのソースが、エディターが保存した世界のソースを上書きしないためである。
    pub fn try_from建物一棟の検証世界() -> Result<Self, 書き出しError> {
        Self::try_new(Some(blitz_asset_compiler::対象世界::建物一棟の検証世界名().to_string()))
    }

    pub fn 文字列(&self) -> &str {
        &self.0
    }

    /// 書き出し先のディレクトリの名前。
    pub fn ディレクトリ名(&self) -> &ディレクトリ名 {
        &self.1
    }

    pub fn エディターの世界か(&self) -> bool {
        self.0 == blitz_asset_compiler::対象世界::エディターの世界名()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn 無指定なら既定の世界名になる() {
        assert_eq!(出力世界名::try_new(None).unwrap().文字列(), "editor_world");
    }

    #[test]
    fn 空文字も既定の世界名になる() {
        assert_eq!(出力世界名::try_new(Some(String::new())).unwrap().文字列(), "editor_world");
    }

    #[test]
    fn 通常の文字列はそのまま受理する() {
        assert_eq!(出力世界名::try_new(Some("my_world".to_string())).unwrap().文字列(), "my_world");
    }

    #[test]
    fn 区切り文字を含む文字列は拒む() {
        assert!(出力世界名::try_new(Some("a/b".to_string())).is_err());
    }

    #[test]
    fn 上の場所を指す文字列は拒む() {
        assert!(出力世界名::try_new(Some("..".to_string())).is_err());
    }

    #[test]
    fn ファイルシステムが作れない名前は拒む() {
        for 名前 in ["a:b", "a*b", "a?b", "a\"b", "a<b", "a>b", "a|b", "a\u{7}b", "world.", "world ", "CON", "nul", "COM1", "lpt9.json"] {
            assert!(出力世界名::try_new(Some(名前.to_string())).is_err(), "{名前:?}を受け取った");
        }
    }
}
