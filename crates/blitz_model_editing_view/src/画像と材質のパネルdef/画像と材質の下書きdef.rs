//! 画像と材質の下書き: 画像と材質のパネルの「空の画像を作る」と「材質を足す」の欄が持つ、まだコマンドにしていない値。
//! 値はファイルでなくパネルが持つ。ボタンを押したときに、コアの値(`画像の名前`・`画像の寸法`・`画素の色`・`材質の名前`)へ直してコマンドにする。空の画像の寸法と色はコアの型で持ち、範囲の外の値を欄で受けたら、その場で断る。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断12。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{画像の寸法, 画像の寸法の生成Error, 画素の色};

use super::色の成分def::色の成分;

/// 空の画像の初めの一辺の画素数。
const 空の画像の初めの一辺: u32 = 256;

/// 画像と材質の下書きとは、空の画像の名前と寸法と色と、新しい材質の名前のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 画像と材質の下書き {
    空の画像の名前: String,
    空の画像の寸法: 画像の寸法,
    空の画像の色: 画素の色,
    新しい材質の名前: String,
}

impl M不変Data for 画像と材質の下書き {}
impl MValueObject for 画像と材質の下書き {}

impl Default for 画像と材質の下書き {
    /// 256 画素四方の不透明の白い画像を「新しい画像」の名前で作り、材質は「新しい材質」の名前で足す下書き。
    fn default() -> Self {
        let 寸法 = 画像の寸法::default()
            .try_with幅(空の画像の初めの一辺)
            .and_then(|寸法| 寸法.try_with高さ(空の画像の初めの一辺))
            .unwrap_or_else(|エラー| panic!("空の画像の初めの一辺は1以上4096以下であり、寸法を作れる不変条件が破れている: {エラー}"));
        Self {
            空の画像の名前: "新しい画像".to_owned(),
            空の画像の寸法: 寸法,
            空の画像の色: 画素の色::default().with赤(u8::MAX).with緑(u8::MAX).with青(u8::MAX),
            新しい材質の名前: "新しい材質".to_owned(),
        }
    }
}

impl 画像と材質の下書き {
    /// 空の画像の名前の下書き。
    pub(crate) fn 空の画像の名前(&self) -> &str {
        &self.空の画像の名前
    }

    /// 空の画像の寸法の下書き。
    pub(crate) fn 空の画像の寸法(&self) -> 画像の寸法 {
        self.空の画像の寸法
    }

    /// 空の画像の色の下書き。
    pub(crate) fn 空の画像の色(&self) -> 画素の色 {
        self.空の画像の色
    }

    /// 新しい材質の名前の下書き。
    pub(crate) fn 新しい材質の名前(&self) -> &str {
        &self.新しい材質の名前
    }

    /// 空の画像の名前を置き換えた値。
    #[must_use]
    pub(crate) fn with空の画像の名前(&self, 名前: String) -> Self {
        Self { 空の画像の名前: 名前, ..self.clone() }
    }

    /// 空の画像の幅を置き換えた値。1以上4096以下でなければ断る。
    pub(crate) fn try_with空の画像の幅(&self, 幅: u32) -> Result<Self, 画像の寸法の生成Error> {
        Ok(Self {
            空の画像の寸法: self.空の画像の寸法.try_with幅(幅)?,
            ..self.clone()
        })
    }

    /// 空の画像の高さを置き換えた値。1以上4096以下でなければ断る。
    pub(crate) fn try_with空の画像の高さ(&self, 高さ: u32) -> Result<Self, 画像の寸法の生成Error> {
        Ok(Self {
            空の画像の寸法: self.空の画像の寸法.try_with高さ(高さ)?,
            ..self.clone()
        })
    }

    /// 空の画像の色の、1つの成分を置き換えた値。
    #[must_use]
    pub(crate) fn with空の画像の色の成分(&self, 成分: 色の成分, 値: u8) -> Self {
        let 色 = match 成分 {
            色の成分::赤 => self.空の画像の色.with赤(値),
            色の成分::緑 => self.空の画像の色.with緑(値),
            色の成分::青 => self.空の画像の色.with青(値),
        };
        Self { 空の画像の色: 色, ..self.clone() }
    }

    /// 新しい材質の名前を置き換えた値。
    #[must_use]
    pub(crate) fn with新しい材質の名前(&self, 名前: String) -> Self {
        Self {
            新しい材質の名前: 名前, ..self.clone()
        }
    }
}
