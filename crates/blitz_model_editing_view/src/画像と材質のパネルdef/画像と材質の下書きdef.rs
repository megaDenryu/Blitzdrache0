//! 画像と材質の下書き: 画像と材質のパネルの「空の画像を作る」と「材質を足す」の欄が持つ、まだコマンドにしていない値。
//! 値はファイルでなくパネルが持つ。ボタンを押したときに、コアの値(`画像の名前`・`画像の寸法`・`画素の色`・`材質の名前`)へ直してコマンドにする。空の画像の寸法と色はコアの型で持ち、範囲の外の値を欄で受けたら、その場で断る。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断12。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::欄の値;
use blitz_model_editing_core::{画像の寸法, 画像の寸法の生成Error, 画素の色};

use super::画像と材質の欄の値の変換::{try_to文字列, try_to番号};
use super::画像と材質の欄def::画像と材質の欄;
use super::画像と材質の欄の確定errordef::画像と材質の欄の確定Error;
use super::色の成分def::色の成分;

/// 空の画像の初期の一辺の画素数。
const 空の画像の初期の一辺: u32 = 256;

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
    /// 256 画素四方の不透明な白い画像を「新しい画像」の名前で作り、材質は「新しい材質」の名前で足す下書き。
    fn default() -> Self {
        let 寸法 = 画像の寸法::default()
            .try_with幅(空の画像の初期の一辺)
            .and_then(|寸法| 寸法.try_with高さ(空の画像の初期の一辺))
            .unwrap_or_else(|エラー| panic!("空の画像の初期の一辺は1以上4096以下であり、寸法を作れる不変条件が破れている: {エラー}"));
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

    /// 下書きの欄で確定した値を反映した下書き。下書きの欄でない欄は、そのまま返す。幅と高さと色の成分は、数の欄の値を整数へ変換してから置き、範囲はコアの値が検査する。
    pub(super) fn try_with確定した値(&self, 欄: 画像と材質の欄, 新しい値: &欄の値) -> Result<Self, 画像と材質の欄の確定Error> {
        match 欄 {
            画像と材質の欄::空の画像の名前 => Ok(self.with空の画像の名前(try_to文字列(新しい値)?.to_owned())),
            画像と材質の欄::新しい材質の名前 => Ok(self.with新しい材質の名前(try_to文字列(新しい値)?.to_owned())),
            画像と材質の欄::空の画像の幅 => Ok(self.try_with空の画像の幅(try_to画素の数(新しい値)?)?),
            画像と材質の欄::空の画像の高さ => Ok(self.try_with空の画像の高さ(try_to画素の数(新しい値)?)?),
            画像と材質の欄::空の画像の色(成分) => {
                let 値 = u8::try_from(try_to番号(新しい値)?.添字()).map_err(|_| 画像と材質の欄の確定Error::色の成分が範囲の外())?;
                Ok(self.with空の画像の色の成分(成分, 値))
            }
            画像と材質の欄::材質の名前(_) | 画像と材質の欄::材質の基本色 { .. } | 画像と材質の欄::材質の粗さ(_) | 画像と材質の欄::材質の金属度(_) => Ok(self.clone()),
        }
    }
}

// 欄の値を画素の数(u32)へ変換する。範囲の確認は、コアの画像の寸法が行う。
fn try_to画素の数(値: &欄の値) -> Result<u32, 画像と材質の欄の確定Error> {
    u32::try_from(try_to番号(値)?.添字()).map_err(|_| 画像と材質の欄の確定Error::寸法が整数でない())
}
