//! @coupled @explain 保存の形のブロックの中身。serde の既定の外部タグ付けで書き、RON の列挙の書き方(`台詞(話者識別子: Some("…"), 文: "…")`・`場面区切り`)を移植元と同じにする。

use serde::{Deserialize, Serialize};

use crate::{ブロックの中身, ブロック識別子, 文, 物語帳の確認Error, 登場人物識別子};

// @coupled 選択肢と欄の名前は移植元の保存の形と同じである。変えると移植元のデータを読めなくなる。
#[derive(Serialize, Deserialize)]
pub(super) enum ブロック内容素データ {
    地の文 { 文: String },
    台詞 { 話者識別子: Option<String>, 文: String },
    場面区切り,
}

impl ブロック内容素データ {
    pub(super) fn fromブロックの中身(中身: &ブロックの中身) -> Self {
        match 中身 {
            ブロックの中身::地の文 { 文: 地の文の文 } => Self::地の文 { 文: 地の文の文.文字列().to_string() },
            ブロックの中身::台詞 { 話者, 文: 台詞の文 } => Self::台詞 {
                話者識別子: 話者.as_ref().map(|話者| 話者.文字列().to_string()),
                文: 台詞の文.文字列().to_string(),
            },
            ブロックの中身::場面区切り => Self::場面区切り,
        }
    }

    // @contract 話者の識別子が空なら、そのブロックの識別子を添えて断る。登録されているかは物語帳が確認する。
    pub(super) fn try_intoブロックの中身(self, ブロック識別子: &ブロック識別子) -> Result<ブロックの中身, 物語帳の確認Error> {
        match self {
            Self::地の文 { 文: 地の文の文 } => Ok(ブロックの中身::地の文 { 文: 文::new(地の文の文) }),
            Self::台詞 { 話者識別子, 文: 台詞の文 } => {
                let 話者 = 話者識別子
                    .map(|文字列| {
                        登場人物識別子::try_new(文字列).map_err(|_| 物語帳の確認Error::台詞の話者の識別子が空 {
                            ブロック識別子: ブロック識別子.clone()
                        })
                    })
                    .transpose()?;
                Ok(ブロックの中身::台詞 { 話者, 文: 文::new(台詞の文) })
            }
            Self::場面区切り => Ok(ブロックの中身::場面区切り),
        }
    }
}
