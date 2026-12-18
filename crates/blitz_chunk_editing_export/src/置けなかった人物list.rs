//! @proof 置けなかった人物List: 実行時の名簿へ変換できなかった人物の全部。

use std::fmt;

use crate::置けなかった人物;

/// @proof @contract @explain 置けなかった人物Listとは、実行時の名簿へ変換できなかった人物の全部を、フォルダーの人物の識別子の昇順に並べたもののことである。1人以上を持つ。
/// 表示の1行目は、お知らせ欄に出せる、最初の1人の理由を含む短い文であり、2行目から残りの人物を1人ずつ並べる。
#[derive(Debug)]
pub struct 置けなかった人物List {
    人物list: Vec<置けなかった人物>,
}

impl 置けなかった人物List {
    /// @contract 1人もいなければ作らない。
    pub(crate) fn from人物list(人物list: Vec<置けなかった人物>) -> Option<Self> {
        (!人物list.is_empty()).then_some(Self { 人物list })
    }

    pub fn 人物list(&self) -> &[置けなかった人物] {
        &self.人物list
    }
}

impl fmt::Display for 置けなかった人物List {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut 残り = self.人物list.iter();
        let Some(最初) = 残り.next() else {
            return Ok(());
        };
        write!(書き先, "人物を置けなかった: {最初}")?;
        if self.人物list.len() > 1 {
            write!(書き先, "(ほか{}人)", self.人物list.len() - 1)?;
        }
        for 人物 in 残り {
            write!(書き先, "\n{人物}")?;
        }
        Ok(())
    }
}
