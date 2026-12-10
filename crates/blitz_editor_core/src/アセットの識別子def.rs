//! アセットの識別子: アセットの識別子を持つファイルの種類(プレハブと骨格のファイル)のファイルを作ったときに1回だけ作り、ファイルの名前を変えても移動しても変わらない、128ビットの乱数の値。層3が持つのは、開いているファイルの管理の表がアセットの識別子からファイルの場所を引くためである。
//! 作り方は `blitz_editor_core::プロジェクトの識別子` と同じく、新しい依存を足さず、時刻とプロセスの番号を、プロセスごとに乱数で種を決める標準ライブラリのハッシュに通して作る。時刻と乱数を読むのは `from乱数` の1か所だけであり、呼ぶのは新しいファイルを作るときと、重なった識別子を作り直すときだけである。コマンドの確認と適用とやり直しは乱数を読まない。
//! 保存では32桁の小文字の16進表記で書く。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断2・判断4、`_doc/設計/骨格のファイルの実装の設計.md` の判断A3。

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash, Hasher};
use std::time::SystemTime;

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

// 表記の桁数。128ビットを16進で書くと32桁になる。
const 表記の桁数: usize = 32;

/// アセットの識別子とは、アセットの識別子を持つファイルを1つずつ見分ける、128ビットの乱数の値のことである。等しいかだけを比べ、中身の数に意味は無い。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct アセットの識別子(u128);

impl M不変Data for アセットの識別子 {}
impl MValueObject for アセットの識別子 {}
impl MEntityIdentifier for アセットの識別子 {}

/// アセットの識別子の生成Errorとは、表記からアセットの識別子を作れなかった理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum アセットの識別子の生成Error {
    /// 表記が32桁でない。
    #[error("アセットの識別子の表記が32桁でない")]
    桁数が違う,
    /// 表記が16進数の小文字(0から9とaからf)以外の文字を含む。
    #[error("アセットの識別子の表記が16進数の小文字(0から9とaからf)以外の文字を含む")]
    使えない文字を含む,
}

impl M不変Data for アセットの識別子の生成Error {}
impl MValueObject for アセットの識別子の生成Error {}

impl アセットの識別子 {
    /// 今の時刻とプロセスの番号を、乱数で種を決めた2つのハッシュに通して、新しいアセットの識別子を作る。新しいファイルを作るときと、重なった識別子を作り直すときだけに呼ぶ。`Default` を実装しないのは、既定値を使う箇所(`#[derive(Default)]` など)へ乱数を黙って入れないためである(契約4)。
    pub fn from乱数() -> Self {
        let 上位 = Self::calc乱数の64ビット値();
        let 下位 = Self::calc乱数の64ビット値();
        Self((u128::from(上位) << 64) | u128::from(下位))
    }

    /// 32桁の小文字の16進表記からアセットの識別子を作る。大文字・桁数の違い・16進数でない文字は断る。
    pub fn try_from表記(表記: &str) -> Result<Self, アセットの識別子の生成Error> {
        if 表記.chars().count() != 表記の桁数 {
            return Err(アセットの識別子の生成Error::桁数が違う);
        }
        表記
            .chars()
            .try_fold(0_u128, |値, 文字| calc小文字の16進数1桁の値(文字).map(|桁| (値 << 4) | u128::from(桁)).ok_or(アセットの識別子の生成Error::使えない文字を含む))
            .map(Self)
    }

    /// 32桁の小文字の16進表記。保存の形に書く形である。
    pub fn to表記(&self) -> String {
        format!("{:032x}", self.0)
    }

    // 時刻とプロセスの番号を、呼ぶたびに別の種のハッシュへ通した64ビット値。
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
