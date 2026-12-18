//! @purpose @explain @contract @see 乱数の128ビット値。プロジェクトの識別子と人物の識別子のように、名前や場所から作らずに1つずつ見分ける値を新しく作るときの、乱数の元である。
//!
//! 新しい依存を足さずに、時刻とプロセスの番号を、プロセスごとに乱数で種を決める標準ライブラリのハッシュに通して作る。独立した2つのハッシュで128ビットにする。
//! 時刻と乱数を読むのは `new` の1か所だけである。識別子の型は、この値から作る関連関数を持ち、自分では時刻も乱数も読まない。編集のコマンドの適用は乱数を読まない約束なので、この値を作るのは適用の外(ファイルの種類が名前を付けて保存の書き換えを答えるときや、画面がコマンドを作るとき)である。
//! 参照: `_doc/設計/起動と複数プロジェクトの実装の設計.md`「判断1」、`_doc/設計/人物定義の編集の道具の実装の設計.md` の判断 P4。

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash, Hasher};
use std::time::SystemTime;

use blitz_design::{MValueObject, M不変Data};

/// @proof 乱数の128ビット値とは、新しい識別子を作るために1回だけ読む、128ビットの乱数のことである。中身の数に意味は無く、識別子の型がバイト列として読む。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 乱数の128ビット値(u128);

impl M不変Data for 乱数の128ビット値 {}
impl MValueObject for 乱数の128ビット値 {}

impl Default for 乱数の128ビット値 {
    /// @purpose `new` と同じく、新しい乱数を読む(clippy の `new_without_default` を満たすために置く)。
    fn default() -> Self {
        Self::new()
    }
}

impl 乱数の128ビット値 {
    /// @explain 今の時刻とプロセスの番号を、乱数で種を決めた2つのハッシュに通して、新しい値を作る。同じプロセスの中で何回呼んでも、ハッシュの種が変わるため別の値になる。
    pub fn new() -> Self {
        let 上位 = calc乱数の64ビット値();
        let 下位 = calc乱数の64ビット値();
        Self((u128::from(上位) << 64) | u128::from(下位))
    }

    /// @explain 上位のバイトから並べた16バイト。
    pub fn toバイト列(&self) -> [u8; 16] {
        self.0.to_be_bytes()
    }
}

// @explain 時刻とプロセスの番号を、呼ぶたびに別の種のハッシュへ通した64ビット。
fn calc乱数の64ビット値() -> u64 {
    let mut ハッシュ = RandomState::new().build_hasher();
    SystemTime::now().hash(&mut ハッシュ);
    std::process::id().hash(&mut ハッシュ);
    ハッシュ.finish()
}
