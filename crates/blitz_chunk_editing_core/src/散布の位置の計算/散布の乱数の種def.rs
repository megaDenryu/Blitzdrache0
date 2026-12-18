//! @explain @coupled @see 散布の乱数の種: 散布の個体の配置を決める乱数の列の始まりを選ぶ、符号なし64ビットの数。チャンクごとに1つ持つ。
//! 初期値の導き方はブラウザ版の `乱数.ts` の `チャンク座標から乱数の種を作る`(塩は12345)と同じである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「散布の約束」の規則2。

use blitz_design::{MValueObject, M不変Data};

use crate::チャンク座標;

/// @explain 初期値を散布の用途の列に分ける塩であり、導いた種が0になったときの代わりの種でもある。
const 散布の塩: u64 = 12345;

/// @explain 散布の乱数の種とは、散布の個体の配置を決める乱数の列を選ぶ、符号なし64ビットの数のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 散布の乱数の種(u64);

impl M不変Data for 散布の乱数の種 {}
impl MValueObject for 散布の乱数の種 {}

impl 散布の乱数の種 {
    /// @explain 数をそのまま種にする。
    pub const fn new(数: u64) -> Self {
        Self(数)
    }

    /// @explain チャンク座標から初期の種を導く。東西の番号と南北の番号をそれぞれ `x ≥ 0 なら 2x、そうでなければ -2x - 1` へ写し、
    /// `(東西 × 73856093) XOR (南北 × 19349663) XOR 12345` の下位63ビットを取る。0なら12345とする。
    pub fn fromチャンク座標(座標: チャンク座標) -> Self {
        let 東西 = to符号の無い番号(座標.東西の番号());
        let 南北 = to符号の無い番号(座標.南北の番号());
        let 混ぜた数 = (東西.wrapping_mul(73_856_093) ^ 南北.wrapping_mul(19_349_663) ^ 散布の塩) & 0x7fff_ffff_ffff_ffff;
        Self(if 混ぜた数 == 0 { 散布の塩 } else { 混ぜた数 })
    }

    pub fn 数(&self) -> u64 {
        self.0
    }

    /// @explain 数へ1を足した種。u64 の最大の次は0へ戻る。
    #[must_use]
    pub fn 次の種(&self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

// @explain @contract 負の番号も含めて、重ならない0以上の数へ写す。2の31乗未満の番号を2倍しても、64ビットに収まり、掛け算も桁あふれしない。
fn to符号の無い番号(番号: i32) -> u64 {
    let 広げた番号 = i64::from(番号);
    let 折り返した番号 = if 広げた番号 >= 0 { 広げた番号 * 2 } else { -広げた番号 * 2 - 1 };
    u64::try_from(折り返した番号).unwrap_or_else(|_| panic!("番号{番号}を折り返した値{折り返した番号}は0以上のはずである"))
}
