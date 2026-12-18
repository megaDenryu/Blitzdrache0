//! @explain @purpose 出力世界名: `POST /api/書き出し/ソースアセット`が受け取る、書き出し先ディレクトリの名前を表す値オブジェクト。
//!
//! 利用者が決めた名前をディスクの名前にする入口である。名前の検査(区切り・場所を指す文字列・使えない記号・制御文字・末尾の点や空白・予約された装置の名前)は
//! `blitz_file::ディレクトリ名` が作る時点で行い、この型は検査をコピーで持たない。

use blitz_file::ディレクトリ名;

use super::error::書き出しError;

/// @explain 出力世界名とは、`assets/<この名前>/`へ書き出す先のディレクトリ名のことである。
pub struct 出力世界名(String, ディレクトリ名);

impl 出力世界名 {
    /// @contract `要求本文の世界名`が`None`または空文字なら既定の"editor_world"を使う。
    pub fn try_new(要求本文の世界名: Option<String>) -> Result<Self, 書き出しError> {
        let 候補 = 要求本文の世界名.filter(|名前| !名前.is_empty()).unwrap_or_else(|| blitz_asset_compiler::対象世界::エディターの世界名().to_string());
        let ディレクトリ名 = ディレクトリ名::try_new(候補.clone()).map_err(|理由| 書き出しError::世界名が不正(format!("{候補}: {理由}")))?;
        Ok(Self(候補, ディレクトリ名))
    }

    /// @explain 書き出し先として選んだ世界名。
    pub fn 文字列(&self) -> &str {
        &self.0
    }

    pub fn ディレクトリ名(&self) -> &ディレクトリ名 {
        &self.1
    }

    pub fn エディターの世界か(&self) -> bool {
        self.0 == blitz_asset_compiler::対象世界::エディターの世界名()
    }
}
