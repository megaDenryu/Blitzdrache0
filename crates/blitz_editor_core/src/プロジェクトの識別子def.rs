//! プロジェクトの識別子。プロジェクトを名前でもフォルダーの場所でもなく1つずつ見分ける、128ビットの乱数の値。
//!
//! 名前は重なり、フォルダーは移すと変わるため、識別子は名前とフォルダーの場所から作らない。
//! 新しい依存を足さずに、時刻とプロセスの番号を、プロセスごとに乱数で種を決める標準ライブラリのハッシュに通して作る。独立した2つのハッシュで128ビットにする。1人の利用者が持つプロジェクトの数で重なる見込みは無視できる。
//! 時刻と乱数を読むのは `new` の1か所だけであり、呼ぶのはコンポジションルート(層6)が起動のときとプロジェクトを作るときである。通信と保存では32桁の16進数の小文字で書く(`to表記`・`try_from表記`)。層3は serde を持たないため、保存と通信の形は使う側が持つ。
//! 参照: `_doc/設計/起動と複数プロジェクトの実装の設計.md`「判断1」。

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash, Hasher};
use std::num::NonZeroU16;
use std::time::SystemTime;

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// 表記の桁数。128ビットを16進で書くと32桁になる。
const 表記の桁数: usize = 32;

/// プロジェクトの識別子とは、プロジェクトを1つずつ見分ける、128ビットの乱数の値のことである。等しいかだけを比べ、中身の数に意味は無い。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct プロジェクトの識別子(u128);

impl M不変Data for プロジェクトの識別子 {}
impl MValueObject for プロジェクトの識別子 {}
impl MEntityIdentifier for プロジェクトの識別子 {}

/// プロジェクトの識別子の生成Errorとは、表記から識別子を作れなかった理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum プロジェクトの識別子の生成Error {
    /// 表記が32桁でない。
    #[error("プロジェクトの識別子の表記が32桁でない")]
    桁数が違う,
    /// 表記が16進数の小文字(0から9とaからf)以外の文字を含む。
    #[error("プロジェクトの識別子の表記が16進数の小文字(0から9とaからf)以外の文字を含む")]
    使えない文字を含む,
}

impl M不変Data for プロジェクトの識別子の生成Error {}
impl MValueObject for プロジェクトの識別子の生成Error {}

impl Default for プロジェクトの識別子 {
    /// `new` と同じく、新しい識別子を作る(clippy の `new_without_default` を満たすために置く)。
    fn default() -> Self {
        Self::new()
    }
}

impl プロジェクトの識別子 {
    /// 今の時刻とプロセスの番号を、乱数で種を決めた2つのハッシュに通して、新しい識別子を作る。同じプロセスの中で何回呼んでも、ハッシュの種が変わるため別の識別子になる。
    pub fn new() -> Self {
        let 上位 = Self::calc乱数の64ビット値();
        let 下位 = Self::calc乱数の64ビット値();
        Self((u128::from(上位) << 64) | u128::from(下位))
    }

    /// 32桁の16進数の小文字の表記から識別子を作る。大文字・桁数の違い・16進数でない文字は断る。
    pub fn try_from表記(表記: &str) -> Result<Self, プロジェクトの識別子の生成Error> {
        if 表記.chars().count() != 表記の桁数 {
            return Err(プロジェクトの識別子の生成Error::桁数が違う);
        }
        表記
            .chars()
            .try_fold(0_u128, |値, 文字| calc小文字の16進数1桁の値(文字).map(|桁| (値 << 4) | u128::from(桁)).ok_or(プロジェクトの識別子の生成Error::使えない文字を含む))
            .map(Self)
    }

    /// 32桁の16進数の小文字の表記。通信と保存で書く形である。
    pub fn to表記(&self) -> String {
        format!("{:032x}", self.0)
    }

    /// 識別子を大きさで割った余りを返す。0以上で大きさ未満であり、識別子から範囲の中の1つを決めるために使う。
    pub fn 範囲の中の位置(&self, 大きさ: NonZeroU16) -> u16 {
        let 余り = self.0 % u128::from(大きさ.get());
        // 余りは大きさ(u16の範囲)未満なので、下位2バイトが余りの全部である。
        let [下位の1バイト目, 下位の2バイト目, ..] = 余り.to_le_bytes();
        u16::from_le_bytes([下位の1バイト目, 下位の2バイト目])
    }

    // 時刻とプロセスの番号を、呼ぶたびに別の種のハッシュへ通した64ビット。
    fn calc乱数の64ビット値() -> u64 {
        let mut ハッシュ = RandomState::new().build_hasher();
        SystemTime::now().hash(&mut ハッシュ);
        std::process::id().hash(&mut ハッシュ);
        ハッシュ.finish()
    }
}

// 0から9とaからfの文字が表す値。大文字と16進数でない文字は None を返す。
fn calc小文字の16進数1桁の値(文字: char) -> Option<u32> {
    if 文字.is_ascii_uppercase() {
        return None;
    }
    文字.to_digit(16)
}
