//! @explain @contract @see プロジェクトの識別子。プロジェクトを名前でもフォルダーの場所でもなく1つずつ見分ける、128ビットの乱数の値。
//!
//! 名前は重なり、フォルダーは移すと変わるため、識別子は名前とフォルダーの場所から作らない。
//! 乱数の元は `乱数の128ビット値` である。1人の利用者が持つプロジェクトの数で重なる見込みは無視できる。
//! この型で乱数の128ビット値を読むのは `new` の1か所だけであり、呼ぶのはコンポジションルート(層6)が起動のときとプロジェクトを作るときである。通信と保存では32桁の16進数の小文字で書く(`to表記`・`try_from表記`)。層3は serde を持たないため、保存と通信の形は使う側が持つ。
//! 参照: `_doc/設計/起動と複数プロジェクトの実装の設計.md`「判断1」。

use std::num::NonZeroU16;

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

use crate::乱数の128ビット値;

/// @explain 表記の桁数。128ビットを16進で書くと32桁になる。
const 表記の桁数: usize = 32;

/// @explain プロジェクトの識別子とは、プロジェクトを1つずつ見分ける、128ビットの乱数の値のことである。等しいかだけを比べ、中身の数に意味は無い。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct プロジェクトの識別子(u128);

impl M不変Data for プロジェクトの識別子 {}
impl MValueObject for プロジェクトの識別子 {}
impl MEntityIdentifier for プロジェクトの識別子 {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum プロジェクトの識別子の生成Error {
    #[error("プロジェクトの識別子の表記が32桁でない")]
    桁数が違う,
    /// @explain 表記が16進数の小文字(0から9とaからf)以外の文字を含む。
    #[error("プロジェクトの識別子の表記が16進数の小文字(0から9とaからf)以外の文字を含む")]
    使えない文字を含む,
}

impl M不変Data for プロジェクトの識別子の生成Error {}
impl MValueObject for プロジェクトの識別子の生成Error {}

impl Default for プロジェクトの識別子 {
    /// @purpose `new` と同じく、新しい識別子を作る(clippy の `new_without_default` を満たすために置く)。
    fn default() -> Self {
        Self::new()
    }
}

impl プロジェクトの識別子 {
    /// @explain @contract 新しい乱数の128ビット値を読んで、新しい識別子を作る。同じプロセスの中で何回呼んでも別の識別子になる。
    pub fn new() -> Self {
        Self(u128::from_be_bytes(乱数の128ビット値::new().toバイト列()))
    }

    /// @explain 32桁の16進数の小文字の表記から識別子を作る。大文字・桁数の違い・16進数でない文字は断る。
    pub fn try_from表記(表記: &str) -> Result<Self, プロジェクトの識別子の生成Error> {
        if 表記.chars().count() != 表記の桁数 {
            return Err(プロジェクトの識別子の生成Error::桁数が違う);
        }
        表記
            .chars()
            .try_fold(0_u128, |値, 文字| calc小文字の16進数1桁の値(文字).map(|桁| (値 << 4) | u128::from(桁)).ok_or(プロジェクトの識別子の生成Error::使えない文字を含む))
            .map(Self)
    }

    /// @explain 32桁の16進数の小文字の表記。通信と保存で書く形である。
    pub fn to表記(&self) -> String {
        format!("{:032x}", self.0)
    }

    /// @explain 識別子を大きさで割った余りを返す。0以上で大きさ未満であり、識別子から範囲の中の1つを決めるために使う。
    pub fn 範囲の中の位置(&self, 大きさ: NonZeroU16) -> u16 {
        let 余り = self.0 % u128::from(大きさ.get());
        // @proof 余りは大きさ(u16の範囲)未満なので、下位2バイトが余りの全部である。
        let [下位の1バイト目, 下位の2バイト目, ..] = 余り.to_le_bytes();
        u16::from_le_bytes([下位の1バイト目, 下位の2バイト目])
    }
}

// @explain 0から9とaからfの文字が表す値。大文字と16進数でない文字は None を返す。
fn calc小文字の16進数1桁の値(文字: char) -> Option<u32> {
    if 文字.is_ascii_uppercase() {
        return None;
    }
    文字.to_digit(16)
}
