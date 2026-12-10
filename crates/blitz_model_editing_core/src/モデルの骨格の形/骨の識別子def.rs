//! 骨の識別子: 骨1本を指す32ビットの整数。骨を足すコマンドを組むときに乱数で作る。今ある骨と消した骨に重ならない値を選ぶ規則は骨格の読み方が持ち、この型は値と順序と乱数の値の作り方だけを持つ。
//! 乱数は、アセットの識別子と同じく、新しい依存を足さず、時刻とプロセスの番号を、プロセスごとに乱数で種を決める標準ライブラリのハッシュに通して作る。時刻と乱数を読むのは `from乱数` の1か所だけであり、コマンドの確認と適用とやり直しは乱数を読まない。
//! 参照: `_doc/設計/アニメーションの実装の設計.md` の判断8、`_doc/設計/骨格のファイルの実装の設計.md` の判断A4。

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hash, Hasher};
use std::time::SystemTime;

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// 骨の識別子とは、骨1本を指す32ビットの整数のことである。骨を足すコマンドを組むときに乱数で作り、今ある骨と消した骨の重みの移し先Mapのキーに重ならない値にするので、骨格のファイルの保存の内容が巻き戻っても、消した骨と同じ識別子がまず発行されない。骨の列の添字ではないので、骨を消しても並べ替えても、ほかの骨の識別子は変わらない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 骨の識別子(u32);

impl M不変Data for 骨の識別子 {}
impl MValueObject for 骨の識別子 {}
impl MEntityIdentifier for 骨の識別子 {}

impl 骨の識別子 {
    /// 番号から骨の識別子を作る。
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    /// 骨の識別子の番号。
    pub const fn 番号(&self) -> u32 {
        self.0
    }

    // 今の時刻とプロセスの番号を、乱数で種を決めたハッシュに通して作った骨の識別子。今ある骨と重ならないかは見ないので、呼ぶのは骨格の読み方の、重ならない識別子を選ぶ1か所だけである。
    pub(crate) fn from乱数() -> Self {
        let mut ハッシュ = RandomState::new().build_hasher();
        SystemTime::now().hash(&mut ハッシュ);
        std::process::id().hash(&mut ハッシュ);
        let 下位の32ビット = ハッシュ.finish() & u64::from(u32::MAX);
        match u32::try_from(下位の32ビット) {
            Ok(番号) => Self(番号),
            Err(_) => panic!("u32 の上限で切り詰めた値は u32 に収まる(破れたのはバグである)"),
        }
    }
}
