//! 種類の名前の控え: ファイルの種類の名前(層3の `ファイルの種類の名前`)を、`Copy` のまま持つ固定長のバイト列の値。
//! 文字列をバイト列として自分で持つのは、ファイルの操作と画面から求めた操作が `Copy` であり、層3の `ファイルの種類の名前` が `Copy` でない(`Cow`)ため、操作の値へ名前を載せる形が要るからである。`ファイルを映すパネルの識別子` と同じ作りである。
//! 名前が最大のバイト数より長いときは、切り詰めずに作れなかったエラーを返す。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::ファイルの種類の名前;

const 最大のバイト数: usize = 64;

/// 種類の名前の控えの生成Errorとは、種類の名前から種類の名前の控えを作れなかった理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 種類の名前の控えの生成Error {
    /// 名前のバイト数が最大を超えている。値は名前のバイト数。
    #[error("ファイルの種類の名前が{0}バイトあり、64バイトを超えている")]
    長すぎる(usize),
}

impl M不変Data for 種類の名前の控えの生成Error {}
impl MValueObject for 種類の名前の控えの生成Error {}

/// 種類の名前の控えとは、ファイルの種類の名前の表記を、先頭から `長さ` バイトに入れて持つ値のことである。残りのバイトは 0 で埋めるため、同じ名前の控えは等しい。
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct 種類の名前の控え {
    バイト列: [u8; 最大のバイト数],
    長さ: usize,
}

impl M不変Data for 種類の名前の控え {}
impl MValueObject for 種類の名前の控え {}

impl 種類の名前の控え {
    /// 定数の表記から作る。最大のバイト数を超えれば、定数の評価でコンパイルが止まる。静的な表の行が使う。
    pub const fn from定数(表記: &'static str) -> Self {
        let 元 = 表記.as_bytes();
        assert!(元.len() <= 最大のバイト数, "ファイルの種類の名前が64バイトを超えている");
        let mut バイト列 = [0u8; 最大のバイト数];
        let mut 位置 = 0;
        while 位置 < 元.len() {
            バイト列[位置] = 元[位置];
            位置 += 1;
        }
        Self { バイト列, 長さ: 元.len() }
    }

    /// 層3のファイルの種類の名前から作る。最大のバイト数を超えれば、切り詰めずに断る。
    pub fn try_from種類の名前(名前: &ファイルの種類の名前) -> Result<Self, 種類の名前の控えの生成Error> {
        let 表記 = 名前.to_string();
        let 元 = 表記.as_bytes();
        if 元.len() > 最大のバイト数 {
            return Err(種類の名前の控えの生成Error::長すぎる(元.len()));
        }
        let mut バイト列 = [0u8; 最大のバイト数];
        バイト列[..元.len()].copy_from_slice(元);
        Ok(Self { バイト列, 長さ: 元.len() })
    }

    /// 層3のファイルの種類の名前へ戻す。
    pub fn to種類の名前(&self) -> ファイルの種類の名前 {
        ファイルの種類の名前::from文字列(&String::from_utf8_lossy(&self.バイト列[..self.長さ]))
    }
}

impl fmt::Debug for 種類の名前の控え {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.debug_tuple("種類の名前の控え").field(&String::from_utf8_lossy(&self.バイト列[..self.長さ])).finish()
    }
}
