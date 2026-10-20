//! 依頼の要約: Gemini への依頼を終えたときに表示する文。結果の JSON のパス・Gemini を呼んだ回数とやり直した理由・指摘の件数を並べる。
//!
//! 結果の中身は要約せず、良し悪しも書かない。照らし合わせの結果の要約は `照らし合わせの要約def.rs` にある。

use std::fmt;

use super::geminiの呼び出しdef::依頼の経過;
use super::判定結果def::Geminiの判定結果;

/// 表示する要約の行一覧。
pub(crate) struct 依頼の要約(Vec<String>);

impl 依頼の要約 {
    /// 結果のファイルと、読めた判定結果と、呼び出しの経過から作る。
    pub(crate) fn from依頼の結末(結果のファイル: &impl fmt::Display, 判定結果: &Geminiの判定結果, 経過: &依頼の経過) -> Self {
        Self(vec![format!("結果のファイル: {結果のファイル}"), 経過.to_string(), format!("指摘の件数: {} 件", 判定結果.指摘一覧().len())])
    }
}

impl fmt::Display for 依頼の要約 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        for 行 in &self.0 {
            writeln!(書き先, "[xtask] gemini-japanese-check: {行}")?;
        }
        Ok(())
    }
}
