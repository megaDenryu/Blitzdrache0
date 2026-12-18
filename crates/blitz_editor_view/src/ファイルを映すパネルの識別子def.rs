//! @explain @purpose @contract @see ファイルを映すパネルの識別子: ファイルを映すパネル(シーンのファイル以外のファイルを映すパネル)の種類を1つ見分ける、保存してよいキー。
//!
//! 識別子を閉じた列挙にしないのは、ファイルを映すパネルを足すたびに層4の列挙と、それを網羅する全部の `match` を書き換えることになるためである(判断T1-1)。道具の画面が自分のパネルの識別子を定数として持ち、層6が登録する。
//! キーは英小文字・数字・下線だけの32バイト以下の文字列である。並べ方とツールバーの構成へ保存するため、いったん出したキーは変えない。
//! 文字列をバイト列として自分で持つのは、`Copy` のまま、保存した文字列から読み戻せるためである(`&'static str` を持つと、読み戻した文字列の寿命が足りない)。
//! 参照: `_doc/設計/モデル編集の道具の第1段の実装の設計.md` の判断T1-1。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

const 最大の長さ: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ファイルを映すパネルの識別子の生成Error {
    #[error("ファイルを映すパネルの識別子が空である")]
    空である,
    /// @explain 32バイトより長い。値は文字列のバイト数。
    #[error("ファイルを映すパネルの識別子が{0}バイトあり、32バイトを超えている")]
    長すぎる(usize),
    /// @explain 英小文字・数字・下線以外の文字がある。値は最初に見つけたバイトの位置。
    #[error("ファイルを映すパネルの識別子の{0}バイト目に、英小文字・数字・下線以外の文字がある")]
    使えない文字がある(usize),
}

impl M不変Data for ファイルを映すパネルの識別子の生成Error {}
impl MValueObject for ファイルを映すパネルの識別子の生成Error {}

/// @proof ファイルを映すパネルの識別子とは、ファイルを映すパネルの種類を1つ見分ける、英小文字・数字・下線だけの32バイト以下のキーのことである。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ファイルを映すパネルの識別子 {
    文字: [u8; 最大の長さ], // 先頭から `長さ` バイトがキーであり、残りは 0 で埋める
    長さ: usize,
}

impl M不変Data for ファイルを映すパネルの識別子 {}
impl MValueObject for ファイルを映すパネルの識別子 {}

impl ファイルを映すパネルの識別子 {
    /// @explain @contract 定数のキーから作る。形に合わなければ、定数の評価でコンパイルが止まる。
    pub const fn fromキー(キー: &'static str) -> Self {
        match Self::try_from表記(キー) {
            Ok(識別子) => 識別子,
            Err(ファイルを映すパネルの識別子の生成Error::空である) => panic!("ファイルを映すパネルの識別子が空である"),
            Err(ファイルを映すパネルの識別子の生成Error::長すぎる(_)) => panic!("ファイルを映すパネルの識別子が32バイトを超えている"),
            Err(ファイルを映すパネルの識別子の生成Error::使えない文字がある(_)) => panic!("ファイルを映すパネルの識別子に、英小文字・数字・下線以外の文字がある"),
        }
    }

    /// @explain 保存した文字列などから作る。英小文字・数字・下線だけの1〜32バイトでなければ拒む。
    pub const fn try_from表記(表記: &str) -> Result<Self, ファイルを映すパネルの識別子の生成Error> {
        let バイト = 表記.as_bytes();
        if バイト.is_empty() {
            return Err(ファイルを映すパネルの識別子の生成Error::空である);
        }
        if バイト.len() > 最大の長さ {
            return Err(ファイルを映すパネルの識別子の生成Error::長すぎる(バイト.len()));
        }
        let mut 文字 = [0u8; 最大の長さ];
        let mut 位置 = 0;
        while 位置 < バイト.len() {
            let 一文字 = バイト[位置];
            if !(一文字.is_ascii_lowercase() || 一文字.is_ascii_digit() || 一文字 == b'_') {
                return Err(ファイルを映すパネルの識別子の生成Error::使えない文字がある(位置));
            }
            文字[位置] = 一文字;
            位置 += 1;
        }
        Ok(Self { 文字, 長さ: バイト.len() })
    }

    /// @explain @coupled 保存するファイルへ書く文字列。egui の部品の名前の材料にも使う。
    pub fn 表記(&self) -> &str {
        match std::str::from_utf8(&self.文字[..self.長さ]) {
            Ok(表記) => 表記,
            Err(_) => unreachable!("識別子は英小文字・数字・下線だけから作るため、UTF-8 として読める"),
        }
    }
}

impl std::fmt::Debug for ファイルを映すパネルの識別子 {
    fn fmt(&self, 書き先: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        書き先.debug_tuple("ファイルを映すパネルの識別子").field(&self.表記()).finish()
    }
}

impl std::fmt::Display for ファイルを映すパネルの識別子 {
    fn fmt(&self, 書き先: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        書き先.write_str(self.表記())
    }
}

impl Serialize for ファイルを映すパネルの識別子 {
    fn serialize<S: Serializer>(&self, 書き手: S) -> Result<S::Ok, S::Error> {
        書き手.serialize_str(self.表記())
    }
}

impl<'de> Deserialize<'de> for ファイルを映すパネルの識別子 {
    fn deserialize<D: Deserializer<'de>>(読み手: D) -> Result<Self, D::Error> {
        let 表記 = String::deserialize(読み手)?;
        Self::try_from表記(&表記).map_err(serde::de::Error::custom)
    }
}
