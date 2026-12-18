//! @explain @contract @purpose @see アセットの識別子: アセットの識別子を持つファイルの種類(プレハブ・骨格・シーン・タイムラインのファイル)のファイルを作ったときに作り、ファイルの名前を変えても移動しても変わらない、128ビットの乱数の値。層3が持つのは、開いているファイルの管理の表がアセットの識別子からファイルの場所を調べるためである。
//! 作り方は `プロジェクトの識別子` と同じく、乱数の元を `乱数の128ビット値` にし、この型は自分では時刻も乱数も読まない(`from乱数の128ビット値`)。乱数の128ビット値を読んで渡すのは、新しいファイルを作るとき、名前を付けて保存でコピーに新しい識別子を振るとき、重なった識別子を作り直すとき、識別子の無い古い保存のファイルを開く直前に識別子を書くときだけである。コマンドの確認と適用とやり直しは乱数を読まない。
//! 保存では32桁の小文字の16進表記で書く。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断2・判断4、`_doc/設計/骨格のファイルの実装の設計.md` の判断A3。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

use crate::乱数の128ビット値;

// @explain 表記の桁数。128ビットを16進で書くと32桁になる。
const 表記の桁数: usize = 32;

/// @explain アセットの識別子とは、アセットの識別子を持つファイルを1つずつ見分ける、128ビットの乱数の値のことである。大小は表などでの並び順に使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct アセットの識別子(u128);

impl M不変Data for アセットの識別子 {}
impl MValueObject for アセットの識別子 {}
impl MEntityIdentifier for アセットの識別子 {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum アセットの識別子の生成Error {
    /// @explain 表記が32桁でない。
    #[error("アセットの識別子の表記が32桁でない")]
    桁数が違う,
    /// @contract 表記が16進数の小文字(0から9とaからf)以外の文字を含む。
    #[error("アセットの識別子の表記が16進数の小文字(0から9とaからf)以外の文字を含む")]
    使えない文字を含む,
}

impl M不変Data for アセットの識別子の生成Error {}
impl MValueObject for アセットの識別子の生成Error {}

impl アセットの識別子 {
    /// @explain @contract @purpose 乱数の128ビット値から、新しいアセットの識別子を作る。新しいファイルを作るときと、重なった識別子を作り直すときだけに呼ぶ。`Default` を実装しないのは、既定値を使う箇所(`#[derive(Default)]` など)へ乱数を黙って入れないためである(契約4)。
    pub fn from乱数の128ビット値(乱数: 乱数の128ビット値) -> Self {
        Self(u128::from_be_bytes(乱数.toバイト列()))
    }

    /// @explain 32桁の小文字の16進表記からアセットの識別子を作る。大文字・桁数の違い・16進数でない文字は断る。
    pub const fn try_from表記(表記: &str) -> Result<Self, アセットの識別子の生成Error> {
        // @coupled @explain 表の定数とファイルの読み込みで同じ検査を使う。桁数の誤りを先に返すので UTF-8 の先頭バイトを数える。
        let 列 = 表記.as_bytes();
        let mut 桁数 = 0;
        let mut 添字 = 0;
        let mut 文字が不正 = false;
        while 添字 < 列.len() {
            let 文字 = 列[添字];
            if 文字 & 0xc0 != 0x80 {
                桁数 += 1;
            }
            if !matches!(文字, b'0'..=b'9' | b'a'..=b'f') {
                文字が不正 = true;
            }
            添字 += 1;
        }
        if 桁数 != 表記の桁数 {
            return Err(アセットの識別子の生成Error::桁数が違う);
        }
        if 文字が不正 {
            return Err(アセットの識別子の生成Error::使えない文字を含む);
        }
        match u128::from_str_radix(表記, 16) {
            Ok(値) => Ok(Self(値)),
            Err(_) => Err(アセットの識別子の生成Error::使えない文字を含む),
        }
    }

    /// @contract 先頭を零で埋めた32桁の小文字の16進表記。
    pub fn to表記(&self) -> String {
        format!("{:032x}", self.0)
    }
}
